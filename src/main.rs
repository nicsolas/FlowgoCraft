#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn main() {
    flowgocraft_lib::desktop_main();
}

#[cfg(target_os = "ios")]
fn main() {
    flowgocraft_lib::ios_main();
}

#[cfg(target_arch = "wasm32")]
fn main() {
    flowgocraft_lib::web_main();
}

#[cfg(target_os = "android")]
fn main() {}
