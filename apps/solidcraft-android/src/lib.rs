//! SolidCraft on Android.
//!
//! Runs the same [`solidcraft_ui_egui::SolveApp`] as the desktop app through eframe on a
//! `NativeActivity` (wgpu: Vulkan where the device has it, GLES otherwise). Build the APK from
//! `android/` (see `android/README.md`); `cargo ndk` builds this crate into its `jniLibs`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

// The desktop app's loopback control server, unchanged: the MCP server's sessions reach the app
// through it, as `solidcraft-cli mcp` reaches the desktop app.
#[cfg(any(target_os = "android", test))]
mod back;
#[cfg(target_os = "android")]
#[allow(dead_code)]
#[path = "../../solidcraft/src/control_server.rs"]
mod control_server;
#[cfg(target_os = "android")]
mod documents;
#[cfg(target_os = "android")]
mod mcp_host;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod mcp_http;
// Plain functions, built (and tested) on every system.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod exit_reasons;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod insets;
#[cfg(any(target_os = "android", test))]
mod keyboard;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod names;
#[cfg(any(target_os = "android", test))]
mod pointers;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod startup;
// Thread-local keys past Android's limit (build.rs wraps std's key calls into it).
#[cfg(unix)]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
mod tls_keys;

#[cfg(target_os = "android")]
mod android {
    use std::cell::RefCell;
    use std::rc::Rc;

    use solidcraft_engine::Session;
    use solidcraft_ui_egui::{Services, SolveApp};
    use winit::platform::android::activity::AndroidApp;

    use crate::documents::Documents;
    use crate::mcp_host::McpHost;
    use crate::startup::Backend;

    /// The viewport scene's depth and stencil buffers and anti-aliasing, as on the desktop: a
    /// 24-bit depth buffer is the one every Android GPU has. The scene draws offscreen with them;
    /// the window's pass (egui's) has no depth and one sample.
    const DEPTH_BITS: u8 = 24;
    const STENCIL_BITS: u8 = 8;
    const MSAA: u16 = 4;
    /// The version the APK's build gives (0.30.1a), else SolidCraft's.
    const PORT_VERSION: &str = match option_env!("SOLIDCRAFT_PORT_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => solidcraft_ui_egui::help::VERSION,
    };

    struct Shell {
        app: SolveApp,
        /// Frames drawn, up to two: the second means the first was presented.
        frames: u32,
        /// The document pickers and the local copies of documents.
        documents: Option<Rc<RefCell<Documents>>>,
        /// Back closes what is open: Escape goes into the next frame's input.
        escape: bool,
        /// The caption-bar inset egui was last given, in points (a DeX window's title bar).
        caption: Option<f32>,
        /// The display's density in dpi as the activity last read it; 0 before the first frame.
        density: u32,
        /// Settings › MCP server.
        mcp: McpHost,
        /// The on-screen keyboard comes up for a tapped field, not for a window opening.
        keyboard: crate::keyboard::KeyboardGate,
        /// The window's pointer events with their source (a pen as a pen), for the next frame.
        pointers: crate::pointers::AndroidPointers,
        /// The scale egui last drew at, for the pointer events between frames.
        pixels_per_point: f32,
        /// The app's folder, the graphics this launch started on, and whether that was a fallback:
        /// told once a frame is on screen (`startup::drew`).
        started: Option<(std::path::PathBuf, Backend, bool)>,
        /// The 3D view's shaders compiling beside the window, until they are in use.
        gpu: Option<GpuJob>,
    }

    /// The 3D view's shader compile on a thread of its own, as the desktop app's (#1210): in the
    /// app's creator the window stayed black until it was done, about 10 s at a cold start on the
    /// emulator. Meanwhile the start page works and the view says it is being prepared.
    struct GpuJob {
        job: solidcraft_ui_egui::starting::Worker<solidcraft_ui_egui::WgpuBuilt>,
        rs: eframe::egui_wgpu::RenderState,
        /// What a crash report says of the graphics once the view is ready.
        environment: String,
    }

    fn build_view(rs: &eframe::egui_wgpu::RenderState, samples: u32, gpu_meshing: bool) -> solidcraft_ui_egui::WgpuBuilt {
        let built = SolveApp::build_wgpu_split(rs, DEPTH_BITS, STENCIL_BITS, samples, gpu_meshing);
        solidcraft_ui_egui::gpu::install_picture_renderer(rs);
        built
    }

    fn view_ready(app: &mut SolveApp, rs: &eframe::egui_wgpu::RenderState, built: solidcraft_ui_egui::WgpuBuilt, environment: &str) {
        app.adopt_wgpu(rs, built);
        solidcraft_ui_egui::prefs::check_msaa(app, u32::from(MSAA));
        solidcraft_engine::crash::set_environment(environment);
    }

    /// Whether Escape has something to close: the File page or a question on it, Preferences, a
    /// dialog, a tool, a sketch being edited, a menu or popup, or a field with the keyboard.
    fn escape_closes(app: &SolveApp, ctx: &egui::Context) -> bool {
        // #11: Back on the File page left the app instead of closing the page.
        app.home.open
            || app.crashes.open
            || app.help.menu
            || app.issue_report.draft.is_some()
            || app.mesh_units.is_some()
            || app.import_options.is_some()
            || app.recovery_discard_all
            || app.prefs_window.shell.open
            || app.dialog.is_some()
            || app.tool.is_some()
            || app.session.active_sketch.is_some()
            || app.ui.palette_open
            || app.viewport.context_menu.is_some()
            // A held finger's Select Other list (Escape closes it in the toolbar's Escape chain).
            || solidcraft_ui_egui::select_other::is_open(app)
            || egui::Popup::is_any_open(ctx)
            || solidcraft_ui_egui::ui_kit::Menu::any_open(ctx)
            || ctx.memory(|m| m.focused().is_some())
            // Any other of the kit's windows (About, Connect AI assistants…): each publishes its
            // rect while drawn, and the registry still holds last frame's here, before the app's
            // frame clears it. Messages has no Escape (only its ×), so Back closes it itself.
            || solidcraft_ui_egui::scenario::rects("dialog:window").len() > usize::from(app.messages.open)
    }

    impl eframe::App for Shell {
        fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            if let Some(gpu) = self.gpu.take() {
                use solidcraft_ui_egui::starting::Poll;
                match gpu.job.poll() {
                    Poll::Running => self.gpu = Some(gpu),
                    Poll::Done(built) => view_ready(&mut self.app, &gpu.rs, built, &gpu.environment),
                    // The compile panicked: the view says it can't draw, rather than staying empty.
                    Poll::Failed => {
                        self.app.gpu_unavailable();
                        solidcraft_engine::capture::coming(false);
                    }
                }
            }
            // The launch counts as started (the start-up guard) once the view's pipelines are in
            // use and a frame is on screen: a driver that dies compiling them still moves the next
            // launch to OpenGL ES.
            if self.frames < 2 && self.gpu.is_none() {
                self.frames += 1;
                ctx.request_repaint();
                if self.frames == 2 {
                    solidcraft_engine::crash::phase(solidcraft_engine::crash::RUNNING);
                    if let Some((dir, backend, fallback)) = self.started.take() {
                        crate::startup::drew(&dir, backend, fallback);
                    }
                }
            }
            // The design on screen is the one whose commands a crash report replays.
            self.app.session.crash_journal = solidcraft_engine::crash::enabled();
            // Before the app's logic, which takes a picker's answer this frame.
            if let Some(d) = &self.documents {
                d.borrow_mut().tick(&mut self.app, ctx);
                // Back: close what is open, as Escape (Messages last, as it has no Escape); with
                // nothing open, leave as Home does.
                if d.borrow_mut().take_back() {
                    if d.borrow_mut().back_closes() {
                        ctx.request_repaint();
                    } else if escape_closes(&self.app, ctx) {
                        self.escape = true;
                        ctx.request_repaint();
                    } else if self.app.messages.open {
                        self.app.messages.open = false;
                        ctx.request_repaint();
                    } else {
                        d.borrow().to_background();
                    }
                }
            }
            self.mcp.tick(&mut self.app);
            self.app.logic(ctx);
        }
        fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
            if let Some(d) = &self.documents
                && let Some(top) = crate::insets::caption_inset(d.borrow().caption_top(), ctx.pixels_per_point(), &mut self.caption)
            {
                raw.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 { top, ..Default::default() }));
            }
            // A changed display size: the next frame draws at the new scale.
            if let Some(d) = &self.documents {
                let dpi = d.borrow().density();
                if dpi > 0 && dpi != self.density {
                    self.density = dpi;
                    winit::platform::android::set_density(dpi);
                    ctx.request_repaint();
                }
            }
            // #27: a pen's button learned from the key it sends.
            let heard = winit::platform::android::take_heard_key().map(|(key, scan)| solidcraft_ui_egui::pen_key::PenKey { key, scan });
            solidcraft_ui_egui::pen_key::tick(&mut self.app, heard, ctx.input(|i| i.time));
            winit::platform::android::set_pen_key(self.app.preferences.pen_key.map(|k| (k.key, k.scan)));
            winit::platform::android::learn_pen_key(self.app.pen_key.learning());
            // #11: before Android 16 (or without predictive back) Back is a key, and the window's
            // input queue takes it before the activity's onBackPressed or back callback sees it.
            let back = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::BrowserBack, .. });
            if raw.events.iter().any(|e| back(e) && matches!(e, egui::Event::Key { pressed: true, repeat: false, .. })) {
                if let Some(d) = &self.documents {
                    d.borrow_mut().press_back();
                }
                ctx.request_repaint();
            }
            raw.events.retain(|e| !back(e));
            if std::mem::take(&mut self.escape) {
                for pressed in [true, false] {
                    raw.events.push(egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            self.pixels_per_point = ctx.pixels_per_point();
            // The desktop's hook, not the web's: the web's takes a pen's touches out of egui's
            // input (a browser also sends the pen as a mouse), and here the touches are all egui
            // has of the pen; kept, a pen still turns the view as a finger does.
            // Two fingers tapped together right-click, three undo (#13, #14).
            if self.pointers.finger_taps(&mut raw.events) {
                ctx.request_repaint();
            }
            self.pointers.steady_hover(&mut raw.events);
            self.app.raw_input_hook_with_pointers(ctx, raw, self.pointers.take());
        }
        /// Every pointer event goes to the raw input stream, with what Android said about its
        /// pointer (the patched winit, while it delivers the event); painting stays eframe's call.
        fn repaint_on_window_event(&mut self, event: &winit::event::WindowEvent) -> Option<bool> {
            let details = winit::platform::android::pointer_details().map(crate::pointers::Details::from);
            self.pointers.note(event, details, self.pixels_per_point);
            None
        }
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            // Below a desktop window's caption bar (the safe-area inset set in raw_input_hook):
            // egui's root Ui covers the whole window.
            let content = ui.ctx().content_rect();
            if content == ui.max_rect() {
                self.app.ui(ui);
            } else {
                self.app.ui(&mut ui.new_child(egui::UiBuilder::new().max_rect(content)));
            }
            if let Some(d) = &self.documents {
                d.borrow_mut().show(&self.app, ui.ctx());
            }
            self.keyboard.frame(ui.ctx());
            // egui's Copy has no clipboard on Android: hand what it copied to the system's.
            if let Some(d) = &self.documents {
                let copied: Vec<String> = ui.ctx().output(|o| {
                    o.commands
                        .iter()
                        .filter_map(|c| match c {
                            egui::OutputCommand::CopyText(text) => Some(text.clone()),
                            _ => None,
                        })
                        .collect()
                });
                for text in copied {
                    d.borrow().copy_text(&text);
                }
            }
        }
        fn save(&mut self, storage: &mut dyn eframe::Storage) {
            storage.set_string(solidcraft_ui_egui::prefs::STORAGE_KEY, self.app.prefs());
            if let Some(mcp) = McpHost::stored(&self.app) {
                storage.set_string(crate::mcp_host::STORAGE_KEY, mcp);
            }
        }
        fn on_exit(&mut self) {
            // A save still being written ends before the app does.
            solidcraft_ui_egui::save_job::tick(&mut self.app, true);
            solidcraft_ui_egui::recovery_ui::close(&mut self.app);
            if let Some(d) = &self.documents {
                d.borrow_mut().flush();
            }
            solidcraft_engine::crash::end_session();
        }
    }

    /// Open, save and attach through the system's document pickers.
    fn services(documents: Option<&Rc<RefCell<Documents>>>) -> Services {
        let Some(documents) = documents else { return Services::default() };
        let (open, save, file) = (documents.clone(), documents.clone(), documents.clone());
        Services {
            pick_open: Some(Box::new(move |_: &[solidcraft_ui_egui::OpenFilter]| open.borrow_mut().pick_open())),
            pick_save: Some(Box::new(move |name: &str, _: &[&str]| save.borrow_mut().pick_save(name))),
            pick_file: Some(Box::new(move |_: &str, _: &[&str]| file.borrow_mut().pick_open())),
            ..Default::default()
        }
    }

    pub fn run(app: AndroidApp) {
        android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("SolidCraft"));
        // The command families that live in crates of their own, before the first command lookup:
        // without them the first lookup stops the app (upstream 0.60).
        solidcraft_engine_app::install();
        // The app's own folder: crash reports and eframe's settings live there.
        let data = app.internal_data_path();
        // The MCP agent's files: where a file manager or USB can reach them, when there is such a place.
        let agent_folder = app.external_data_path().or_else(|| data.clone()).map(|d| d.join("Agent")).unwrap_or_default();
        let activity = app.activity_as_ptr();
        // A launch before this one that never drew a frame: this one starts on OpenGL ES.
        let (backend, fallback) = data.as_deref().map_or((Backend::Default, false), crate::startup::begin);
        // A launch that died in the driver compiling the GPU evaluation: bodies on the CPU.
        if let Some(dir) = data.as_deref() {
            solidcraft_viewport_gpu::tess_guard::remember_in(dir);
        }
        // Plugins install into the app's own folder: Android has no per-user data folder for upstream's.
        if let Some(dir) = data.as_ref() {
            let _ = solidcraft_engine::plugin::configure_process_plugins_dir(dir.join("plugins"));
        }
        // Where a launch that can't start says why: a computer reaches it over USB.
        let error_file = app.external_data_path().or_else(|| data.clone()).map(|d| d.join(crate::startup::ERROR_FILE));
        let mut crashed = Vec::new();
        if let Some(dir) = data.as_ref().map(|d| d.join("crashes")) {
            // How Android ended the runs before this one: one it closed on purpose (swiped away,
            // freed for memory) is no crash, and one that crashed gets its cause (#11).
            let exits: Vec<_> = crate::documents::exit_reasons(activity).iter().filter_map(|l| crate::exit_reasons::Exit::parse(l)).collect();
            for done in crate::exit_reasons::apply(&dir, &exits) {
                log::info!("crash reports: {done}");
            }
            let build = solidcraft_engine::crash::Build {
                // The port's own version (0.30.1a), as the title bar shows it.
                version: PORT_VERSION,
                commit: env!("SOLIDCRAFT_SHORT_COMMIT"),
                built: env!("SOLIDCRAFT_BUILD_DATE"),
            };
            crashed = solidcraft_engine::crash::install(dir, build);
        }
        // Help › About and bug reports name the build, as the desktop app's do.
        solidcraft_ui_egui::help::set_build(env!("SOLIDCRAFT_SHORT_COMMIT"), env!("SOLIDCRAFT_BUILD_DATE"));
        solidcraft_engine::crash::phase("window");
        let mut options = eframe::NativeOptions {
            android_app: Some(app),
            depth_buffer: 0,
            stencil_buffer: 0,
            multisampling: 1,
            persistence_path: data.as_ref().map(|d| d.join("app.ron")),
            ..Default::default()
        };
        if backend == Backend::Gles
            && let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup
        {
            setup.instance_descriptor.backends = eframe::wgpu::Backends::GL;
        }
        let started = data.clone().map(|d| (d, backend, fallback));
        let result = eframe::run_native(
            "SolidCraft",
            options,
            Box::new(|cc| {
                solidcraft_engine::crash::phase("app setup");
                // The bundled faces at once; the system's CJK, Hangul and Thai fallbacks are found on
                // a thread, so the first frame doesn't wait for them.
                solidcraft_ui_egui::fonts::setup_bundled_fonts(&cc.egui_ctx);
                solidcraft_ui_egui::fonts::load_system_fonts_in_background(&cc.egui_ctx);
                // No updates or agent services: the host has none to offer.
                let documents = data.as_deref().and_then(|d| Documents::new(d, activity)).map(|d| Rc::new(RefCell::new(d)));
                if let Some(d) = &documents {
                    d.borrow().wake_on_results(cc.egui_ctx.clone());
                }
                // Requests from the MCP server's sessions, through the loopback control channel.
                let (control, requests) = std::sync::mpsc::channel();
                let mut app = SolveApp::new(Session::default(), services(documents.as_ref())).with_control(requests);
                let stored_mcp = cc.storage.and_then(|s| s.get_string(crate::mcp_host::STORAGE_KEY));
                app.pen_key.supported = true;
                // The patched winit reads pens: Preferences asks for one instead of saying it can't.
                app.desktop_pen_reader = true;
                app.mcp_server = Some(Box::new(McpHost::page(stored_mcp)));
                let checks = documents.clone();
                let on_screen = Box::new(move || -> crate::mcp_http::Ready {
                    match &checks {
                        Some(d) => std::sync::Arc::new(d.borrow().on_screen()),
                        None => std::sync::Arc::new(|| true),
                    }
                });
                let mcp = McpHost::new(control, cc.egui_ctx.clone(), agent_folder, on_screen);
                // OK evaluates off the window thread, as on the desktop: a feature that takes
                // longer than Android's input timeout (a gear, a helical thread, a large boolean)
                // would otherwise have the system offer to close the app as not responding.
                app.apply_off_thread = Some(solidcraft_ui_egui::dialogs::APPLY_AT_ONCE);
                if let Some(p) = cc.storage.and_then(|s| solidcraft_ui_egui::prefs::stored(|k| s.get_string(k))) {
                    app.load_prefs(&p);
                }
                // An agent's commands (the MCP server) compute off the window thread, always:
                // Android closes an app whose window thread answers no input for 10 seconds, and a
                // boolean on a gear can take minutes on a tablet. The window goes on drawing,
                // shows the command computing with a Stop button, and answers `pending` and
                // inspection meanwhile.
                app.preferences.agent_off_thread = true;
                let mut gpu = None;
                if let Some(rs) = &cc.wgpu_render_state {
                    let info = rs.adapter.get_info();
                    // The counts the device draws the scene's colour and depth with, and the rule
                    // the desktop and web apps share (GLES draws 1x).
                    let depth = eframe::egui_wgpu::depth_format_from_bits(DEPTH_BITS, STENCIL_BITS);
                    let supported = solidcraft_ui_egui::gpu::supported_msaa_samples(&rs.adapter, &rs.device, rs.target_format, depth);
                    solidcraft_ui_egui::gpu::expect_look(&app.preferences);
                    let samples = solidcraft_ui_egui::gpu::scene_samples(info.backend, u32::from(MSAA), &supported);
                    app.msaa_supported = supported;
                    log::info!("graphics: {:?} {} ({}), MSAA {samples}x", info.backend, info.name, info.driver);
                    solidcraft_engine::crash::phase("viewport pipelines (shader compile)");
                    let environment = format!("Renderer: {:?} {} ({}), MSAA {samples}x", info.backend, info.name, info.driver);
                    // Pictures drawn off the window thread wait for the renderer the compile installs.
                    solidcraft_engine::capture::coming(true);
                    app.viewport.gpu_preparing = true;
                    let (job_rs, gpu_meshing) = (rs.clone(), !app.cpu_meshing);
                    match solidcraft_ui_egui::starting::Worker::spawn("viewport pipelines", cc.egui_ctx.clone(), move || {
                        build_view(&job_rs, samples, gpu_meshing)
                    }) {
                        Ok(job) => gpu = Some(GpuJob { job, rs: rs.clone(), environment }),
                        Err(e) => {
                            log::warn!("viewport pipelines: no thread for them ({e}); compiling on the window's thread");
                            view_ready(&mut app, rs, build_view(rs, samples, gpu_meshing), &environment);
                        }
                    }
                }
                // Crashes since the last start, as on the desktop: Help › Crash Reports has them.
                solidcraft_ui_egui::crash_ui::announce(&mut app, &crashed);
                if fallback {
                    app.set_status("The last launch could not start its graphics, so this one uses OpenGL ES.", false);
                }
                let pixels_per_point = cc.egui_ctx.pixels_per_point();
                Ok(Box::new(Shell {
                    app,
                    frames: 0,
                    documents,
                    escape: false,
                    caption: None,
                    density: 0,
                    mcp,
                    keyboard: Default::default(),
                    pointers: Default::default(),
                    pixels_per_point,
                    started,
                    gpu,
                }))
            }),
        );
        if let Err(e) = result {
            log::error!("SolidCraft could not start: {e}");
            // The journal keeps it, so the next launch's crash report says why; the marker stays,
            // so the next launch tries the other graphics.
            solidcraft_engine::crash::phase(&format!("could not start: {e}"));
            if let Some(path) = &error_file
                && let Err(w) = std::fs::write(path, crate::startup::error_text(PORT_VERSION, backend, &e.to_string()))
            {
                log::warn!("could not write {}: {w}", path.display());
            }
        }
        // The system destroyed the activity, and the app has shut down (designs saved, document
        // copies flushed). winit's event loop can only be made once per process, so a new
        // activity in this process could never start: end the process, and the next launch
        // starts a fresh one.
        log::info!("the activity ended; exiting");
        exit_now();
    }

    /// End the process at once. `std::process::exit` runs the process's exit-time destructors
    /// while the system's own threads (InsetsAnimation, the renderer) still use what they free,
    /// and Android then aborts the app (`pthread_mutex_lock called on a destroyed mutex`, port
    /// issue #4). Everything worth keeping is written by now.
    #[allow(unsafe_code)]
    fn exit_now() -> ! {
        // SAFETY: `_exit` takes no pointers and never returns; it only ends the process.
        unsafe { libc::_exit(0) }
    }
}

/// The activity's entry point: android-activity's glue calls it by this name on its own thread.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android::run(app);
}
