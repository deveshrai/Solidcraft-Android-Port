package io.solidcraft.android;

import android.app.NativeActivity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Intent;
import android.content.res.Configuration;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.window.OnBackInvokedDispatcher;
import android.provider.DocumentsContract;
import android.provider.MediaStore;
import android.provider.OpenableColumns;
import android.system.ErrnoException;
import android.system.Os;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Semaphore;
import java.util.concurrent.Executors;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The app is Rust (libsolidcraft_android.so, run by NativeActivity); this adds only what needs
 * Java: the system's document pickers (Storage Access Framework) and copying between their
 * content:// documents and files the engine reads and writes (apps/solidcraft-android/src/documents.rs).
 *
 * Rust calls pickOpen/pickSave/copyTo and polls takeResult for what came of them (a thread of its
 * waits in waitForResult to wake the window, which draws nothing while idle); each result is
 * {kind, ...}: {"picked", uri, name}, {"cancelled"}, {"opened", path}, {"copied", path},
 * {"error", message}, {"name", folder} (no picker: ask for a name, then call saveToDownloads),
 * {"no_picker"}, {"notice", uri, path}, {"back"}.
 *
 * Back (the gesture or the key) never finishes the activity: it is handed to Rust as {"back"},
 * which closes what is open (as Escape) or asks for toBackground(). Finishing the activity would
 * end the app's one event loop, which can't start again in the same process.
 */
public class SolidCraftActivity extends NativeActivity {
    private static final int OPEN = 1;
    private static final int SAVE = 2;
    /** Where a save goes when there is no file picker. */
    private static final String DOWNLOADS = Environment.DIRECTORY_DOWNLOADS + "/SolidCraft";
    /**
     * The request the picker's answer is awaited for: OPEN or SAVE in the low two bits, a count
     * above them. A start nothing can handle throws and also answers "cancelled" later, which must
     * not end what replaced it (#24). UI thread only.
     */
    private int awaited;

    /** Copies run here, one at a time and in order, off the UI thread. */
    private final ExecutorService io = Executors.newSingleThreadExecutor();
    private final ConcurrentLinkedQueue<String[]> results = new ConcurrentLinkedQueue<>();
    /** A permit for each result posted: waitForResult takes them. */
    private final Semaphore posted = new Semaphore(0);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // Before the Rust library loads (in super.onCreate): its temporary files (the MCP server's
        // screenshots) go to the app's cache, and the control channel's token file to its private
        // folder, as on the desktop. Android gives an app neither by default.
        try {
            Os.setenv("TMPDIR", getCacheDir().getAbsolutePath(), true);
            File control = new File(getFilesDir(), "control");
            control.mkdirs();
            Os.setenv("SOLIDCRAFT_CONTROL_DIR", control.getAbsolutePath(), false);
        } catch (ErrnoException e) {
            // The MCP server then can't start; everything else works.
        }
        density = getResources().getConfiguration().densityDpi;
        super.onCreate(savedInstanceState);
        // Port issues #9 and #10: where the system leaves a desktop window's shadow to the app
        // (older Android), it makes the drawing surface larger than the window, by a margin that
        // grows with the root view's height above the screen. SolidCraft draws the whole surface,
        // so everything was drawn up and left of where the pointer finds it. The margin may be
        // there already, and never shrinks except at a height of exactly 0
        // (WindowManager.LayoutParams.setSurfaceInsets): so once to 0, then far below the screen,
        // where it stays 0. The window only loses its shadow.
        View root = getWindow().getDecorView();
        float height = root.getElevation();
        root.setTranslationZ(-height);
        getWindow().setElevation(height);
        root.setTranslationZ(-10000);
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, () -> post(new String[] {"back"}));
        }
        hideSystemBars();
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().getDecorView().setOnApplyWindowInsetsListener((v, insets) -> {
                captionTop = insets.getInsets(WindowInsets.Type.captionBar()).top;
                return v.onApplyWindowInsets(insets);
            });
        }
    }

    /**
     * How far down the window a caption bar covers it, in pixels: in a desktop window (Samsung
     * DeX, Android's desktop windowing) the system draws the window's title bar over the app,
     * which Android 15+ lays out edge to edge, so the app's own top bar was hidden under it.
     */
    private volatile int captionTop;

    public int captionTop() {
        return captionTop;
    }

    /**
     * The display's density in dpi. The native side's own configuration comes from the asset
     * manager the activity started with, and keeps the display size of that moment.
     */
    private volatile int density;

    public int density() {
        return density;
    }

    @Override
    public void onConfigurationChanged(Configuration c) {
        density = c.densityDpi;
        super.onConfigurationChanged(c);
    }

    /**
     * How the app's recent runs ended, as Android recorded them (Android 11+; empty before):
     * "pid\treason\tstatus\tdescription" each, newest first. The reason is an ApplicationExitInfo
     * REASON_*; the status is the signal for a native crash or a kill, the exit code otherwise.
     */
    public String[] exitReasons() {
        if (Build.VERSION.SDK_INT < 30) {
            return new String[0];
        }
        try {
            android.app.ActivityManager am = getSystemService(android.app.ActivityManager.class);
            java.util.List<android.app.ApplicationExitInfo> exits = am.getHistoricalProcessExitReasons(getPackageName(), 0, 16);
            String[] out = new String[exits.size()];
            for (int i = 0; i < out.length; i++) {
                android.app.ApplicationExitInfo e = exits.get(i);
                CharSequence d = e.getDescription();
                String text = d == null ? "" : d.toString().replaceAll("[\\t\\r\\n]+", " ");
                out[i] = e.getPid() + "\t" + e.getReason() + "\t" + e.getStatus() + "\t" + text;
            }
            return out;
        } catch (RuntimeException e) {
            return new String[0];
        }
    }

    /** Started: on screen, in split screen or a pop-up window too. */
    private volatile boolean onScreen;

    @Override
    protected void onStart() {
        super.onStart();
        onScreen = true;
    }

    @Override
    protected void onStop() {
        onScreen = false;
        super.onStop();
    }

    /**
     * Whether the app is on screen. The Rust app only runs while it is (Android stops drawing it in
     * the background), so the MCP server tells a client to bring it back rather than hang.
     */
    public boolean isOnScreen() {
        return onScreen;
    }

    /** Put text on the clipboard (egui's Copy: the MCP server's address and command). */
    public void copyText(String text) {
        runOnUiThread(() -> {
            ClipboardManager clipboard = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
            if (clipboard != null) {
                clipboard.setPrimaryClip(ClipData.newPlainText("SolidCraft", text));
            }
        });
    }

    /** The system bars come back after a swipe, a dialog of the system's or another app. */
    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /**
     * Fullscreen: the app draws over the whole screen (Android 15+ lays it out edge to edge), so
     * the navigation bar, or a tablet's taskbar, would cover the bottom of the window and take the
     * touches there (a tall dialog's OK). Hide them, immersively: a swipe in from the edge shows
     * them for a moment. Not the caption bar (systemBars() includes it, and so does the theme's
     * Fullscreen): hidden, a desktop window's title bar (Samsung DeX) still covers the app's top
     * bar and reports no height, so the app can't move below it (captionTop). Full screen has no
     * caption bar, so showing it changes nothing there.
     */
    @SuppressWarnings("deprecation")
    private void hideSystemBars() {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                c.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                c.show(WindowInsets.Type.captionBar());
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
        }
    }

    /** Back before Android 13 (from 13 on, the callback registered in onCreate takes it). */
    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        post(new String[] {"back"});
    }

    /** Leave the app as Home does, keeping it and its designs as they are. */
    public void toBackground() {
        runOnUiThread(() -> moveTaskToBack(true));
    }
    /** The name the last save asked for. */
    private volatile String saveName;

    /** Ask for a document to open (read and, where the provider allows it, write back). */
    public void pickOpen() {
        runOnUiThread(() -> {
            Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE);
            i.setType("*/*");
            i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                    | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
            try {
                ask(i, OPEN);
            } catch (RuntimeException e) {
                // Not ACTION_GET_CONTENT instead: without the system's file picker, Android's
                // photo picker takes it and starts itself until Android ends this task (#24).
                noPicker(e);
            }
        });
    }

    /** Ask where to save a new document, suggesting `name`. */
    public void pickSave(String name, String mime) {
        saveName = name;
        runOnUiThread(() -> {
            Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            i.addCategory(Intent.CATEGORY_OPENABLE);
            i.setType(mime);
            i.putExtra(Intent.EXTRA_TITLE, name);
            try {
                ask(i, SAVE);
            } catch (ActivityNotFoundException e) {
                // From Android 10 on, a new file in Download needs no permission.
                if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
                    noPicker(e);
                } else {
                    post(new String[] {"name", DOWNLOADS});
                }
            } catch (RuntimeException e) {
                noPicker(e);
            }
        });
    }

    private void ask(Intent i, int kind) {
        // Request codes are 16 bits.
        int request = ((awaited >> 2) + 1 & 0x3fff) << 2 | kind;
        awaited = request;
        try {
            startActivityForResult(i, request);
        } catch (RuntimeException e) {
            awaited = request & ~3;
            throw e;
        }
    }

    private void noPicker(RuntimeException e) {
        if (e instanceof ActivityNotFoundException) {
            post(new String[] {"no_picker"});
            return;
        }
        post(new String[] {"error", "No document picker: " + e.getMessage()});
        post(new String[] {"cancelled"});
    }

    /**
     * Save where no system file picker can ask (a work profile can lack it, #24): a new document
     * in Download/SolidCraft, under the name the app asked for. Android numbers a name already
     * there, so nothing is replaced.
     */
    public void saveToDownloads(String name, String mime) {
        io.execute(() -> {
            ContentValues v = new ContentValues();
            v.put(MediaStore.MediaColumns.DISPLAY_NAME, name);
            v.put(MediaStore.MediaColumns.MIME_TYPE, mime);
            v.put(MediaStore.MediaColumns.RELATIVE_PATH, DOWNLOADS);
            try {
                Uri uri = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, v);
                if (uri == null) {
                    throw new IllegalStateException("Android made no file");
                }
                String got = displayName(uri);
                post(new String[] {"picked", uri.toString(), got});
                post(new String[] {"notice", uri.toString(), DOWNLOADS + "/" + got});
            } catch (RuntimeException e) {
                post(new String[] {"error", "Can't save to " + DOWNLOADS + ": " + e.getMessage()});
                post(new String[] {"cancelled"});
            }
        });
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != awaited) {
            return;
        }
        Uri uri = data == null ? null : data.getData();
        if (result != RESULT_OK || uri == null) {
            post(new String[] {"cancelled"});
            return;
        }
        // Keep access across restarts, so a design opened again from the recent list still saves
        // back to where it came from.
        int flags = Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        try {
            getContentResolver().takePersistableUriPermission(uri, flags);
        } catch (SecurityException e) {
            try {
                getContentResolver().takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
            } catch (SecurityException ignored) {
                // Access lasts until the app ends.
            }
        }
        if ((request & 3) == SAVE) {
            uri = keepExtension(uri, saveName);
        }
        post(new String[] {"picked", uri.toString(), displayName(uri)});
    }

    /**
     * A provider resolving a name clash may number the name after its extension ("part.step (1)"),
     * which other apps no longer know as a STEP file: rename it "part (1).step" where the provider
     * can rename. Returns the document's URI (a rename may change it).
     */
    private Uri keepExtension(Uri uri, String asked) {
        String got = displayName(uri);
        int dot = asked == null ? -1 : asked.lastIndexOf('.');
        if (dot <= 0 || got.equals(asked) || !got.startsWith(asked)) {
            return uri;
        }
        Matcher m = Pattern.compile(" \\(\\d+\\)").matcher(got.substring(asked.length()));
        if (!m.matches()) {
            return uri;
        }
        String fixed = asked.substring(0, dot) + m.group() + asked.substring(dot);
        try {
            Uri renamed = DocumentsContract.renameDocument(getContentResolver(), uri, fixed);
            return renamed == null ? uri : renamed;
        } catch (Exception e) {
            // The provider can't rename: the document keeps the name it was given.
            return uri;
        }
    }

    private String displayName(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) {
                return c.getString(0);
            }
        } catch (RuntimeException ignored) {
            // Fall back to the URI's last segment.
        }
        String last = uri.getLastPathSegment();
        return last == null ? "document" : last;
    }

    /** Copy a document into `path` (opening it), or `path` into a document (saving it). */
    public void copy(String uri, String path, boolean toDocument) {
        io.execute(() -> {
            ContentResolver cr = getContentResolver();
            Uri u = Uri.parse(uri);
            try {
                if (toDocument) {
                    try (InputStream in = new FileInputStream(path); OutputStream out = cr.openOutputStream(u, "wt")) {
                        pipe(in, out);
                    }
                    post(new String[] {"copied", path});
                } else {
                    File f = new File(path);
                    File tmp = new File(f.getParentFile(), "." + f.getName() + ".part");
                    try (InputStream in = cr.openInputStream(u); OutputStream out = new FileOutputStream(tmp)) {
                        pipe(in, out);
                    }
                    if (!tmp.renameTo(f)) {
                        throw new IOException("could not place " + f.getName());
                    }
                    post(new String[] {"opened", path});
                }
            } catch (IOException | RuntimeException e) {
                post(new String[] {"error", (toDocument ? "Saving " : "Opening ") + new File(path).getName() + ": " + e.getMessage(), path});
            }
        });
    }

    private static void pipe(InputStream in, OutputStream out) throws IOException {
        if (in == null || out == null) {
            throw new IOException("the document could not be opened");
        }
        byte[] buf = new byte[1 << 16];
        for (int n; (n = in.read(buf)) > 0; ) {
            out.write(buf, 0, n);
        }
    }

    /** The oldest result not yet taken, or null. */
    public String[] takeResult() {
        return results.poll();
    }

    private void post(String[] result) {
        results.add(result);
        posted.release();
    }

    /**
     * Blocks until a result is posted, for a Rust thread that then wakes the window: a Back or a
     * finished copy would otherwise wait for the next touch. False when the thread is interrupted.
     */
    public boolean waitForResult() {
        try {
            posted.acquire();
            posted.drainPermits();
            return true;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }
}
