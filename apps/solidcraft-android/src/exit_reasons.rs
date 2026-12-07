//! Why the app's last run ended, from Android's own records (#11).
//!
//! Upstream's crash journal is closed when the app quits, and a run that leaves it behind is
//! reported at the next start as an unclean exit. Android rarely lets an app quit: it is swiped
//! away, or killed in the background for memory, and none of that is a crash. Android 11+ keeps
//! how each run ended (`ApplicationExitInfo`), by process, as the journal does, so before the
//! crash journal is read: a run Android ended on purpose leaves no report, and a run that crashed
//! gets its cause, written where upstream's report reads a native crash handler's record.

use std::path::{Path, PathBuf};

// ApplicationExitInfo's reasons.
const EXIT_SELF: i32 = 1;
const SIGNALED: i32 = 2;
const LOW_MEMORY: i32 = 3;
const CRASH: i32 = 4;
const CRASH_NATIVE: i32 = 5;
const ANR: i32 = 6;
const INITIALIZATION_FAILURE: i32 = 7;
const PERMISSION_CHANGE: i32 = 8;
const EXCESSIVE_RESOURCE_USAGE: i32 = 9;
const USER_REQUESTED: i32 = 10;
const USER_STOPPED: i32 = 11;
const DEPENDENCY_DIED: i32 = 12;
const OTHER: i32 = 13;
const FREEZER: i32 = 14;
const PACKAGE_STATE_CHANGE: i32 = 15;
const PACKAGE_UPDATED: i32 = 16;
const SIGKILL: i32 = 9;

/// One of Android's records of how a run of the app ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exit {
    pub pid: u32,
    pub reason: i32,
    /// The signal for a native crash or a kill, the exit code otherwise.
    pub status: i32,
    pub description: String,
}

impl Exit {
    /// One record as the activity's `exitReasons` gives it: "pid\treason\tstatus\tdescription".
    pub fn parse(line: &str) -> Option<Exit> {
        let mut f = line.splitn(4, '\t');
        let pid = f.next()?.trim().parse().ok()?;
        let reason = f.next()?.trim().parse().ok()?;
        let status = f.next()?.trim().parse().ok()?;
        let description = f.next().unwrap_or_default().trim().chars().take(300).collect();
        Some(Exit { pid, reason, status, description })
    }
}

/// What a run's end means for its crash journal.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Android ended it on purpose: swiped away, killed for memory or in the background, stopped,
    /// updated. No report; the words say why, for the log.
    NotACrash(&'static str),
    /// It crashed: the record upstream's report reads beside the journal (`code`, `name`,
    /// `module`, `offset`, `detail`).
    Crashed(serde_json::Value),
    /// Nothing to add: upstream's report stays as it is.
    Unknown,
}

/// What `e` says about the run.
pub fn verdict(e: &Exit) -> Verdict {
    let crashed = |code: String, name: String| {
        Verdict::Crashed(serde_json::json!({
            "code": code,
            "name": name,
            // The report names the place as "{module}+{offset}": "android+exit-record".
            "module": "android",
            "offset": "exit-record",
            "detail": e.description,
        }))
    };
    match e.reason {
        LOW_MEMORY => Verdict::NotACrash("Android closed it to free memory"),
        USER_REQUESTED => Verdict::NotACrash("closed by the user (swiped away or from Settings)"),
        USER_STOPPED => Verdict::NotACrash("force-stopped"),
        OTHER => Verdict::NotACrash("closed by Android (its task was removed, or another reason)"),
        FREEZER => Verdict::NotACrash("closed by Android while frozen in the background"),
        PACKAGE_UPDATED | PACKAGE_STATE_CHANGE => Verdict::NotACrash("closed for an update or a change to the app"),
        PERMISSION_CHANGE => Verdict::NotACrash("closed when a permission changed"),
        DEPENDENCY_DIED => Verdict::NotACrash("closed because a process it depends on ended"),
        EXIT_SELF => Verdict::NotACrash("it exited by itself"),
        SIGNALED if e.status == SIGKILL => Verdict::NotACrash("killed by Android"),
        CRASH_NATIVE => crashed(format!("signal {}", e.status), signal_name(e.status).to_string()),
        CRASH => crashed("java".into(), "Java exception".into()),
        ANR => crashed("ANR".into(), "not responding (Android stopped it)".into()),
        INITIALIZATION_FAILURE => crashed("init".into(), "failed to start".into()),
        EXCESSIVE_RESOURCE_USAGE => crashed("resources".into(), "stopped by Android for using too much".into()),
        _ => Verdict::Unknown,
    }
}

fn signal_name(signal: i32) -> &'static str {
    match signal {
        4 => "SIGILL",
        5 => "SIGTRAP",
        6 => "SIGABRT",
        7 => "SIGBUS",
        8 => "SIGFPE",
        11 => "SIGSEGV",
        _ => "native crash",
    }
}

/// The process a crash journal belongs to: its first line's `pid`.
fn journal_pid(journal: &Path) -> Option<u32> {
    use std::io::{BufRead, Read};
    let file = std::fs::File::open(journal).ok()?;
    let mut first = String::new();
    std::io::BufReader::new(file.take(64 << 10)).read_line(&mut first).ok()?;
    let header: serde_json::Value = serde_json::from_str(first.trim()).ok()?;
    header.get("pid")?.as_u64().and_then(|p| u32::try_from(p).ok())
}

/// Before upstream reads the crash journals in `crash_dir` (`crash::install`): each journal left by
/// a run that Android ended on purpose goes, and each left by a run that crashed gets Android's
/// cause beside it, unless a crash handler already left one. Returns what it did, for the log.
pub fn apply(crash_dir: &Path, exits: &[Exit]) -> Vec<String> {
    let mut done = Vec::new();
    let journals: Vec<PathBuf> = std::fs::read_dir(crash_dir.join("sessions"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("jsonl"))
        .take(100)
        .collect();
    for journal in journals {
        let Some(pid) = journal_pid(&journal) else { continue };
        let Some(exit) = exits.iter().find(|e| e.pid == pid) else { continue };
        match verdict(exit) {
            Verdict::NotACrash(why) => {
                if std::fs::remove_file(&journal).is_ok() {
                    done.push(format!("run {pid}: {why}; not a crash"));
                }
            }
            Verdict::Crashed(record) => {
                let native = journal.with_extension("native.json");
                if !native.exists() && std::fs::write(&native, record.to_string()).is_ok() {
                    done.push(format!("run {pid}: {}", record.get("name").and_then(|n| n.as_str()).unwrap_or("crashed")));
                }
            }
            Verdict::Unknown => {}
        }
    }
    done
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("solidcraft-exit-reasons-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sessions")).unwrap();
        d
    }

    fn journal(d: &Path, pid: u32) -> PathBuf {
        let p = d.join("sessions").join(format!("20261207-124333-{pid}-0.jsonl"));
        std::fs::write(&p, format!("{{\"start\":\"2026-12-07T12:43:33Z\",\"pid\":{pid},\"version\":\"0.53.0a\"}}\n{{\"cmd\":\"select.clear\"}}\n"))
            .unwrap();
        p
    }

    #[test]
    fn a_record_reads_from_its_line() {
        assert_eq!(
            Exit::parse("4242\t5\t11\tcrash in libvulkan"),
            Some(Exit { pid: 4242, reason: 5, status: 11, description: "crash in libvulkan".into() })
        );
        assert_eq!(Exit::parse("4242\t10\t0\t"), Some(Exit { pid: 4242, reason: 10, status: 0, description: String::new() }));
        for bad in ["", "x\t1\t2\td", "1\t2", "1\tx\t2\td"] {
            assert_eq!(Exit::parse(bad), None, "{bad:?}");
        }
    }

    /// A swipe, a memory kill, a force-stop or an update: the journal goes, so the next start
    /// reports nothing (#11: "ended without a clean exit between commands").
    #[test]
    fn a_run_android_ended_on_purpose_leaves_no_report() {
        for reason in [LOW_MEMORY, USER_REQUESTED, USER_STOPPED, OTHER, PACKAGE_UPDATED] {
            let d = dir(&format!("purpose{reason}"));
            let j = journal(&d, 4242);
            let other = journal(&d, 777);
            let done = apply(&d, &[Exit { pid: 4242, reason, status: 0, description: String::new() }]);
            assert!(!j.exists(), "reason {reason}");
            assert!(other.exists(), "a run Android has no record of stays as it is");
            assert_eq!(done.len(), 1);
        }
        let d = dir("sigkill");
        let j = journal(&d, 4242);
        apply(&d, &[Exit { pid: 4242, reason: SIGNALED, status: SIGKILL, description: String::new() }]);
        assert!(!j.exists());
    }

    /// A native crash: its signal goes beside the journal, where upstream's report reads a crash
    /// handler's record, so the report names it instead of "between commands".
    #[test]
    fn a_crash_is_reported_with_its_cause() {
        let d = dir("native");
        let j = journal(&d, 4242);
        apply(&d, &[Exit { pid: 4242, reason: CRASH_NATIVE, status: 11, description: "crash".into() }]);
        assert!(j.exists(), "the report is still upstream's to make");
        let record: serde_json::Value = serde_json::from_slice(&std::fs::read(j.with_extension("native.json")).unwrap()).unwrap();
        assert_eq!(record["name"], "SIGSEGV");
        assert_eq!(record["code"], "signal 11");
        assert_eq!((record["module"].as_str(), record["offset"].as_str()), (Some("android"), Some("exit-record")));
        // A record already there (a crash handler's) is kept.
        std::fs::write(j.with_extension("native.json"), "{\"name\":\"handler\"}").unwrap();
        apply(&d, &[Exit { pid: 4242, reason: ANR, status: 0, description: String::new() }]);
        assert_eq!(std::fs::read_to_string(j.with_extension("native.json")).unwrap(), "{\"name\":\"handler\"}");
    }

    #[test]
    fn an_unknown_end_or_a_hostile_journal_changes_nothing() {
        let d = dir("unknown");
        let j = journal(&d, 4242);
        apply(&d, &[Exit { pid: 4242, reason: 0, status: 0, description: String::new() }]);
        apply(&d, &[Exit { pid: 4242, reason: SIGNALED, status: 6, description: String::new() }]);
        assert!(j.exists() && !j.with_extension("native.json").exists());
        for text in ["", "not json\n", "{\"pid\":-1}\n", "{\"pid\":\"4242\"}\n"] {
            let p = d.join("sessions").join("x.jsonl");
            std::fs::write(&p, text).unwrap();
            apply(&d, &[Exit { pid: 4242, reason: LOW_MEMORY, status: 0, description: String::new() }]);
            assert!(p.exists(), "{text:?}");
        }
        assert!(apply(&dir("empty"), &[]).is_empty());
        assert!(apply(Path::new("/nonexistent/solidcraft"), &[]).is_empty());
    }
}
