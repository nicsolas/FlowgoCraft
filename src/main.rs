#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
fn main() {
    flowgocraft::desktop_main();
}

#[cfg(target_arch = "wasm32")]
fn main() {
    flowgocraft::web_main();
}

#[cfg(target_os = "android")]
fn main() {}
