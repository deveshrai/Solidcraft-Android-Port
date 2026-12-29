//! Opening and saving through Android's document pickers (the Storage Access Framework).
//!
//! The engine reads and writes paths; Android hands out `content://` documents. Each document the
//! app opens or saves is kept as a local copy in the app's `documents` folder, linked to its
//! document: opening copies the document in, and every finished write to the copy (a save, an
//! export, the next Ctrl+S) is copied back out. The links are kept in `documents.json`, so a
//! design opened again from the recent list still saves to where it came from.
//!
//! The pickers and the copies are Java (`SolidCraftActivity`); this asks for them through JNI and
//! takes their results each frame.

use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime};

use jni::objects::{JObject, JObjectArray, JString};
use jni::refs::Global;
use jni::{Env, JValue, JavaVM, jni_sig, jni_str};
use solidcraft_ui_egui::save_name::{self, Answer as NameAnswer, SaveName};
use solidcraft_ui_egui::{FilePickerFuture, SolveApp};

use crate::names::{file_name, mime, save_name};

/// How often the local copies are checked for writes to copy out.
const CHECK_EVERY: Duration = Duration::from_millis(250);
/// How long the checks go on after the last input or document activity. A write follows the
/// input that asked for it (a save running longer keeps the app drawing frames, so checking).
const WATCH_FOR: Duration = Duration::from_secs(5);

/// A local copy and the document it stands for.
struct Link {
    path: PathBuf,
    uri: String,
    /// The copy's modified time and length when it last matched the document.
    synced: Option<(SystemTime, u64)>,
    /// A new state seen once: copied out when the next check finds it unchanged (a write done).
    settling: Option<(SystemTime, u64)>,
    /// A copy to or from the document is under way.
    copying: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Purpose {
    Open,
    Save,
}

/// The picker's answer, for the future the app waits on.
type Slot = Rc<RefCell<Option<Option<String>>>>;

struct Pick {
    purpose: Purpose,
    /// Saving: the name the app asked for. The copy keeps it (the engine knows formats by their
    /// extension), whatever name the provider gives the document ("part.stl (1)").
    name: Option<String>,
    slot: Slot,
    /// Opening: the local copy being filled.
    filling: Option<PathBuf>,
}

pub struct Documents {
    activity: Global<JObject<'static>>,
    dir: PathBuf,
    links: Vec<Link>,
    pick: Option<Pick>,
    checked: Instant,
    /// The last input or document activity: the checks go on for `WATCH_FOR` after it.
    active: Instant,
    /// Errors to show in the status bar.
    messages: Vec<String>,
    /// The name box, when there is no picker to ask for a name (#25).
    naming: Option<SaveName>,
    /// Something had no picker to choose a file with: to say so.
    no_picker: bool,
    /// Where a save went when there was no picker to ask (#24): its URI and the path to show once
    /// the document is written.
    notice: Option<(String, String)>,
    /// The path to show now.
    saved_to: Option<String>,
    /// Back presses not handled yet.
    backs: crate::back::Backs,
}

/// The activity, as a reference that lives as long as the app. The activity glue only hands it out
/// as a raw JNI pointer, and the JVM as a process-wide singleton.
#[allow(unsafe_code)]
fn activity(raw: *mut std::ffi::c_void) -> jni::errors::Result<Global<JObject<'static>>> {
    JavaVM::singleton()?.attach_current_thread(|env| -> jni::errors::Result<_> {
        let raw = raw as jni::sys::jobject;
        // SAFETY: the activity glue keeps a global reference to the activity for as long as the
        // app runs; the cast borrows it (it is never deleted through it) and we keep our own.
        let activity = unsafe { env.as_cast_raw::<JObject>(&raw)? };
        env.new_global_ref(&*activity)
    })
}

/// How the app's recent runs ended, as Android recorded them (`exit_reasons::Exit::parse` reads
/// each); empty before Android 11 or when they can't be read. `activity_ptr` is the activity's
/// raw JNI reference.
pub fn exit_reasons(activity_ptr: *mut std::ffi::c_void) -> Vec<String> {
    let read = || -> jni::errors::Result<Vec<String>> {
        let activity = activity(activity_ptr)?;
        JavaVM::singleton()?.attach_current_thread(|env| -> jni::errors::Result<Vec<String>> {
            let r = env.call_method(&activity, jni_str!("exitReasons"), jni_sig!("()[Ljava/lang/String;"), &[])?.l()?;
            if r.is_null() {
                return Ok(Vec::new());
            }
            let array = env.cast_local::<JObjectArray<JString>>(r)?;
            let mut out = Vec::new();
            for i in 0..array.len(env)? {
                let s = array.get_element(env, i)?;
                if !s.is_null() {
                    out.push(s.try_to_string(env)?);
                }
            }
            Ok(out)
        })
    };
    read().map_err(|e| log::warn!("exit reasons: {e}")).unwrap_or_default()
}

fn string<'local>(env: &mut Env<'local>, s: &str) -> jni::errors::Result<JString<'local>> {
    env.new_string(s)
}

impl Documents {
    /// `files` is the app's private folder (`internal_data_path`); `activity` the activity's raw
    /// JNI reference.
    pub fn new(files: &Path, activity_ptr: *mut std::ffi::c_void) -> Option<Documents> {
        let activity = activity(activity_ptr).map_err(|e| log::error!("documents: no activity: {e}")).ok()?;
        let dir = files.join("documents");
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::error!("documents: {}: {e}", dir.display());
        }
        let mut docs = Documents {
            activity,
            dir,
            links: Vec::new(),
            pick: None,
            checked: Instant::now(),
            active: Instant::now(),
            messages: Vec::new(),
            naming: None,
            no_picker: false,
            notice: None,
            saved_to: None,
            backs: crate::back::Backs::default(),
        };
        docs.load_links();
        Some(docs)
    }

    fn links_file(&self) -> PathBuf {
        self.dir.join("documents.json")
    }

    fn load_links(&mut self) {
        let Ok(text) = std::fs::read_to_string(self.links_file()) else { return };
        let Ok(serde_json::Value::Array(entries)) = serde_json::from_str::<serde_json::Value>(&text) else { return };
        for e in entries {
            if let (Some(path), Some(uri)) = (e.get("path").and_then(|p| p.as_str()), e.get("uri").and_then(|u| u.as_str())) {
                let path = PathBuf::from(path);
                // Only copies inside our folder: the file is ours to keep in step.
                if path.starts_with(&self.dir) {
                    // A copy written after its last copy out (the app was stopped first) differs
                    // from what was kept, so it is copied out now.
                    let synced = e.get("synced").and_then(state_from_json);
                    self.links.push(Link { path, uri: uri.to_string(), synced, settling: None, copying: false });
                }
            }
        }
    }

    fn save_links(&self) {
        let entries: Vec<_> = self
            .links
            .iter()
            .map(|l| serde_json::json!({"path": l.path.to_string_lossy(), "uri": l.uri, "synced": l.synced.map(state_to_json)}))
            .collect();
        let text = serde_json::Value::Array(entries).to_string();
        if let Err(e) = solidcraft_engine::io::safe_write::write_atomic(&self.links_file(), text.as_bytes(), false) {
            log::error!("documents: saving links: {e}");
        }
    }

    fn call(&self, name: &'static str, f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<()>) {
        let activity = &self.activity;
        let result = JavaVM::singleton().and_then(|vm| vm.attach_current_thread(|env| f(env, activity)));
        if let Err(e) = result {
            log::error!("documents: {name}: {e}");
        }
    }

    /// Ask for a document to open; the future answers with its local copy.
    pub fn pick_open(&mut self) -> FilePickerFuture {
        self.start(Purpose::Open, None, |env, activity| {
            env.call_method(activity, jni_str!("pickOpen"), jni_sig!("()V"), &[])?;
            Ok(())
        })
    }

    /// Ask where to save `name`; the future answers with the local copy to write.
    pub fn pick_save(&mut self, name: &str) -> FilePickerFuture {
        let name = name.to_string();
        let mime = mime(&name);
        let asked = name.clone();
        self.start(Purpose::Save, Some(asked), move |env, activity| {
            let name = string(env, &name)?;
            let mime = string(env, mime)?;
            env.call_method(
                activity,
                jni_str!("pickSave"),
                jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
                &[JValue::Object(&name), JValue::Object(&mime)],
            )?;
            Ok(())
        })
    }

    fn start(&mut self, purpose: Purpose, name: Option<String>, f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<()>) -> FilePickerFuture {
        let slot: Slot = Rc::new(RefCell::new(None));
        if self.pick.is_some() {
            // One picker at a time (the app asks for one at a time too).
            *slot.borrow_mut() = Some(None);
        } else {
            self.pick = Some(Pick { purpose, name, slot: slot.clone(), filling: None });
            self.call("picker", f);
        }
        Box::pin(Answer(slot))
    }

    fn answer(&mut self, path: Option<String>) {
        if let Some(pick) = self.pick.take() {
            *pick.slot.borrow_mut() = Some(path);
        }
    }

    /// Results from Java, then the local copies' writes to copy out. Called every frame.
    pub fn tick(&mut self, app: &mut SolveApp, ctx: &egui::Context) {
        while let Some(result) = self.take_result() {
            self.on_result(&result);
            self.active = Instant::now();
        }
        if ctx.input(|i| !i.events.is_empty()) || self.pick.is_some() || self.links.iter().any(|l| l.copying || l.settling.is_some()) {
            self.active = Instant::now();
        }
        // The app draws nothing while idle, so it is woken to see a write finish.
        if !self.links.is_empty() && self.active.elapsed() < WATCH_FOR {
            ctx.request_repaint_after(CHECK_EVERY);
        }
        if self.checked.elapsed() >= CHECK_EVERY {
            self.checked = Instant::now();
            self.copy_out_writes();
        }
        for m in self.messages.drain(..) {
            app.set_status(m, true);
        }
        if std::mem::take(&mut self.no_picker) {
            save_name::no_picker(app);
        }
        if let Some(path) = self.saved_to.take() {
            save_name::saved(app, &path);
        }
    }

    /// The name box of a save without a picker. Drawn after the app's UI, whose input waits for
    /// the picker's answer.
    pub fn show(&mut self, app: &SolveApp, ctx: &egui::Context) {
        match self.naming.as_mut().and_then(|n| n.show(app, ctx)) {
            Some(NameAnswer::Save(name)) => {
                self.naming = None;
                self.call("save", move |env, activity| {
                    let mime = string(env, mime(&name))?;
                    let name = string(env, &name)?;
                    env.call_method(
                        activity,
                        jni_str!("saveToDownloads"),
                        jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
                        &[JValue::Object(&name), JValue::Object(&mime)],
                    )?;
                    Ok(())
                });
            }
            Some(NameAnswer::Cancel) => self.cancel_name(),
            None => return,
        }
        // The app takes the answer in its next frame.
        ctx.request_repaint();
    }

    fn cancel_name(&mut self) {
        self.naming = None;
        self.answer(None);
    }

    /// Back with the name box open: whether it closed it.
    pub fn back_closes(&mut self) -> bool {
        let open = self.naming.is_some();
        if open {
            self.cancel_name();
        }
        open
    }

    fn take_result(&self) -> Option<Vec<String>> {
        let activity = &self.activity;
        let result = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| -> jni::errors::Result<Option<Vec<String>>> {
                let r = env.call_method(activity, jni_str!("takeResult"), jni_sig!("()[Ljava/lang/String;"), &[])?.l()?;
                if r.is_null() {
                    return Ok(None);
                }
                let array = env.cast_local::<JObjectArray<JString>>(r)?;
                let mut out = Vec::new();
                for i in 0..array.len(env)? {
                    let s = array.get_element(env, i)?;
                    out.push(if s.is_null() { String::new() } else { s.try_to_string(env)? });
                }
                Ok(Some(out))
            })
        });
        result.map_err(|e| log::error!("documents: takeResult: {e}")).ok().flatten()
    }

    fn on_result(&mut self, r: &[String]) {
        let field = |i: usize| r.get(i).map(String::as_str).unwrap_or_default();
        match field(0) {
            "picked" => self.picked(field(1), field(2)),
            "cancelled" => self.answer(None),
            "name" => {
                if let Some(asked) = self.pick.as_ref().and_then(|p| p.name.as_deref()) {
                    self.naming = Some(SaveName::new(asked, field(1), |typed, asked| save_name(&file_name(typed), asked)));
                }
            }
            "no_picker" => {
                self.no_picker = true;
                self.answer(None);
            }
            "back" => self.backs.press(Instant::now()),
            "opened" => {
                let path = PathBuf::from(field(1));
                if let Some(l) = self.links.iter_mut().find(|l| l.path == path) {
                    l.copying = false;
                    l.synced = stat(&path);
                    l.settling = None;
                }
                self.save_links();
                if self.pick.as_ref().is_some_and(|p| p.filling.as_deref() == Some(path.as_path())) {
                    self.answer(Some(path.to_string_lossy().into_owned()));
                }
            }
            "copied" => {
                let path = PathBuf::from(field(1));
                if let Some(l) = self.links.iter_mut().find(|l| l.path == path) {
                    l.copying = false;
                    if let Some((_, m)) = self.notice.take_if(|(uri, _)| *uri == l.uri) {
                        self.saved_to = Some(m);
                    }
                }
            }
            "error" => {
                let path = PathBuf::from(field(2));
                if let Some(l) = self.links.iter_mut().find(|l| l.path == path) {
                    l.copying = false;
                }
                if self.pick.as_ref().is_some_and(|p| p.filling.as_deref() == Some(path.as_path())) {
                    self.answer(None);
                }
                self.messages.push(field(1).to_string());
            }
            "notice" => self.notice = Some((field(1).to_string(), field(2).to_string())),
            other => log::warn!("documents: unknown result {other}"),
        }
    }

    /// The picker chose `uri` (named `name`): open copies it in, save links a copy to write.
    fn picked(&mut self, uri: &str, name: &str) {
        let Some((purpose, asked)) = self.pick.as_ref().map(|p| (p.purpose, p.name.clone())) else { return };
        let name = match &asked {
            Some(asked) => save_name(name, asked),
            None => name.to_string(),
        };
        let path = self.copy_path(uri, &name);
        if let Some(dir) = path.parent()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            log::warn!("documents: {}: {e}", dir.display());
        }
        let existing = self.links.iter().position(|l| l.uri == uri || l.path == path);
        let link = Link {
            path: path.clone(),
            uri: uri.to_string(),
            // Saving: whatever is there now is not yet the document; the app's write will be.
            synced: if purpose == Purpose::Save { stat(&path) } else { None },
            settling: None,
            copying: purpose == Purpose::Open,
        };
        match existing {
            Some(i) => self.links[i] = link,
            None => self.links.push(link),
        }
        self.save_links();
        match purpose {
            Purpose::Open => {
                if let Some(p) = self.pick.as_mut() {
                    p.filling = Some(path.clone());
                }
                let (uri, local) = (uri.to_string(), path.to_string_lossy().into_owned());
                self.call("copy in", |env, activity| copy(env, activity, &uri, &local, false));
            }
            Purpose::Save => self.answer(Some(path.to_string_lossy().into_owned())),
        }
    }

    /// The local copy for the document `uri` named `name`: its existing copy, else the name in
    /// our folder, or in a numbered folder inside it when another document's copy has that name
    /// (the copy's name is the tab's, so it stays what the picker shows).
    fn copy_path(&self, uri: &str, name: &str) -> PathBuf {
        if let Some(l) = self.links.iter().find(|l| l.uri == uri) {
            return l.path.clone();
        }
        let name = file_name(name);
        let taken = |p: &Path| self.links.iter().any(|l| l.path == p && l.uri != uri);
        let first = self.dir.join(&name);
        if !taken(&first) {
            return first;
        }
        (2..1000).map(|n| self.dir.join(n.to_string()).join(&name)).find(|p| !taken(p)).unwrap_or(first)
    }

    /// Copy each local copy written since it last matched its document out to it, once the write
    /// is done (the same modified time and length on two checks in a row).
    fn copy_out_writes(&mut self) {
        let mut out = Vec::new();
        for l in self.links.iter_mut().filter(|l| !l.copying) {
            let now = stat(&l.path);
            if now.is_none() || now == l.synced {
                l.settling = None;
            } else if now == l.settling {
                l.synced = now;
                l.settling = None;
                l.copying = true;
                out.push((l.uri.clone(), l.path.to_string_lossy().into_owned()));
            } else {
                l.settling = now;
            }
        }
        if !out.is_empty() {
            self.save_links();
        }
        for (uri, path) in out {
            self.call("copy out", |env, activity| copy(env, activity, &uri, &path, true));
        }
    }

    /// Wake the window for each result Java posts: the app draws nothing while idle, so a Back
    /// through the activity's callback (Android 17 on a Pixel 9) waited for the next touch.
    pub fn wake_on_results(&self, ctx: egui::Context) {
        let activity = JavaVM::singleton()
            .and_then(|vm| vm.attach_current_thread(|env| -> jni::errors::Result<Global<JObject<'static>>> { env.new_global_ref(&self.activity) }));
        let activity = match activity {
            Ok(a) => a,
            Err(e) => return log::error!("documents: no waker: {e}"),
        };
        let wait = move || -> jni::errors::Result<bool> {
            JavaVM::singleton()?.attach_current_thread(|env| -> jni::errors::Result<bool> {
                env.call_method(&activity, jni_str!("waitForResult"), jni_sig!("()Z"), &[])?.z()
            })
        };
        let spawned = std::thread::Builder::new().name("results waker".into()).spawn(move || {
            while wait().map_err(|e| log::error!("documents: waitForResult: {e}")).unwrap_or(false) {
                ctx.request_repaint();
            }
        });
        if let Err(e) = spawned {
            log::error!("documents: no waker: {e}");
        }
    }

    /// Back reached the window as a key, not through the activity.
    pub fn press_back(&mut self) {
        self.backs.press(Instant::now());
    }

    /// Whether Back was pressed since the last call.
    pub fn take_back(&mut self) -> bool {
        self.backs.take()
    }

    /// Put the app in the background, as Home does.
    pub fn to_background(&self) {
        self.call("toBackground", |env, activity| {
            env.call_method(activity, jni_str!("toBackground"), jni_sig!("()V"), &[])?;
            Ok(())
        });
    }

    /// A check, for any thread, of whether the app is on screen (and so runs control requests).
    /// Without the activity it says yes, as before.
    pub fn on_screen(&self) -> impl Fn() -> bool + Send + Sync + 'static {
        let activity = JavaVM::singleton().and_then(|vm| vm.attach_current_thread(|env| env.new_global_ref(&*self.activity)));
        let activity = activity.map_err(|e| log::error!("documents: on_screen: {e}")).ok();
        move || {
            let Some(activity) = &activity else { return true };
            let shown = JavaVM::singleton()
                .and_then(|vm| vm.attach_current_thread(|env| env.call_method(activity, jni_str!("isOnScreen"), jni_sig!("()Z"), &[])?.z()));
            shown.unwrap_or(true)
        }
    }

    /// How far down the window a caption bar covers it, in pixels (0 without one).
    pub fn caption_top(&self) -> i32 {
        let activity = &self.activity;
        let top = JavaVM::singleton()
            .and_then(|vm| vm.attach_current_thread(|env| env.call_method(activity, jni_str!("captionTop"), jni_sig!("()I"), &[])?.i()));
        top.unwrap_or(0)
    }

    /// The display's density in dpi, which a new display size changes (0 when it can't be read).
    pub fn density(&self) -> u32 {
        let activity = &self.activity;
        let dpi = JavaVM::singleton()
            .and_then(|vm| vm.attach_current_thread(|env| env.call_method(activity, jni_str!("density"), jni_sig!("()I"), &[])?.i()));
        dpi.map_or(0, |dpi| u32::try_from(dpi).unwrap_or(0))
    }

    /// Put `text` on the system clipboard.
    pub fn copy_text(&self, text: &str) {
        let text = text.to_string();
        self.call("copyText", move |env, activity| {
            let text = string(env, &text)?;
            env.call_method(activity, jni_str!("copyText"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&text)])?;
            Ok(())
        });
    }

    /// Copy out what is still settling now (the app is closing).
    pub fn flush(&mut self) {
        for l in &mut self.links {
            l.settling = stat(&l.path).filter(|s| Some(*s) != l.synced);
        }
        self.copy_out_writes();
    }
}

fn copy(env: &mut Env, activity: &JObject, uri: &str, path: &str, to_document: bool) -> jni::errors::Result<()> {
    let uri = string(env, uri)?;
    let path = string(env, path)?;
    env.call_method(
        activity,
        jni_str!("copy"),
        jni_sig!("(Ljava/lang/String;Ljava/lang/String;Z)V"),
        &[JValue::Object(&uri), JValue::Object(&path), JValue::Bool(to_document)],
    )?;
    Ok(())
}

fn state_to_json((modified, len): (SystemTime, u64)) -> serde_json::Value {
    let d = modified.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    serde_json::json!([d.as_secs(), d.subsec_nanos(), len])
}

fn state_from_json(v: &serde_json::Value) -> Option<(SystemTime, u64)> {
    let a = v.as_array()?;
    let (secs, nanos, len) = (a.first()?.as_u64()?, a.get(1)?.as_u64()?, a.get(2)?.as_u64()?);
    let at = SystemTime::UNIX_EPOCH.checked_add(Duration::new(secs, u32::try_from(nanos).ok()?.min(999_999_999)))?;
    Some((at, len))
}

fn stat(path: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    Some((m.modified().ok()?, m.len()))
}

/// The picker's answer, once it comes.
struct Answer(Slot);

impl Future for Answer {
    type Output = Option<String>;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<String>> {
        // The host's tick fills the slot; the app polls again every frame while it waits.
        match self.0.borrow_mut().take() {
            Some(answer) => Poll::Ready(answer),
            None => Poll::Pending,
        }
    }
}
