use std::process::Command;

fn main() -> std::io::Result<()> {
    let source = "src/bin/person.rs";
    let person = std::env::current_exe()?.with_file_name("person");
    println!("cargo::rerun-if-changed={source}");
    println!("cargo::rustc-env=PRAXIS_PERSON={}", person.display());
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
    let built = Command::new("rustc")
        .args(["--edition", "2024", "-O", "-C", "panic=abort", "-C"])
        .args(["strip=symbols", "-o"])
        .arg(&person)
        .arg(source)
        .status()?;
    built
        .success()
        .then_some(())
        .ok_or_else(|| std::io::Error::other(format!("rustc {source}: {built}")))
}
