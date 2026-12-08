//! The Android library's link: std's pthread key calls go to src/tls_keys.rs, whose keys do not
//! run out as Android's do. And the build's commit and date, as the CLI stamps them (since upstream
//! 0.58 each app hands them to `help::set_build`).
#[path = "../solidcraft-cli/build_stamp.rs"]
mod build_stamp;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../solidcraft-cli/build_stamp.rs");
    build_stamp::stamp();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        for call in ["pthread_getspecific", "pthread_key_create", "pthread_key_delete", "pthread_setspecific"] {
            println!("cargo:rustc-cdylib-link-arg=-Wl,--wrap={call}");
        }
    }
}
