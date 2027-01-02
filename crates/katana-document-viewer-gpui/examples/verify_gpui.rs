#[cfg(not(target_os = "macos"))]
fn main() {
    panic!("This direct Metal-texture contract runs on macOS");
}

#[cfg(target_os = "macos")]
fn main() {
    harness::run();
}

#[cfg(target_os = "macos")]
#[path = "verify_gpui/harness.rs"]
mod harness;
#[cfg(target_os = "macos")]
#[path = "verify_gpui/lifecycle.rs"]
mod lifecycle;
#[cfg(target_os = "macos")]
#[path = "verify_gpui/sheet_scroll.rs"]
mod sheet_scroll;
#[cfg(target_os = "macos")]
#[path = "verify_gpui/sheet_wrap.rs"]
mod sheet_wrap;
#[cfg(target_os = "macos")]
#[path = "../src/system.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "verify_gpui/verify.rs"]
mod verify;
#[cfg(target_os = "macos")]
#[path = "verify_gpui/constants.rs"]
mod verify_constants;
