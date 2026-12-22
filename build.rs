fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    #[cfg(target_vendor = "apple")]
    [
        ("__wui_js", "praxis_islands.js"),
        ("__wui_wasm", "praxis_islands_bg.wasm"),
    ]
    .iter()
    .for_each(|(section, file)| {
        println!(
            "cargo::rustc-link-arg-bin=praxis=-Wl,-sectcreate,__DATA,{section},{}/target/wui/{file}",
            env!("CARGO_MANIFEST_DIR")
        );
    });
}
