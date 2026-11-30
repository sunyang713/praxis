use std::process::Command;

fn main() -> std::io::Result<()> {
    let source = "machines/src/bin/person.rs";
    let person = std::env::current_exe()?.with_file_name("person");
    println!("cargo::rerun-if-changed={source}");
    println!("cargo::rustc-env=PRAXIS_PERSON={}", person.display());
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
