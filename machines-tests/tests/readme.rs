use std::process::Command;

fn block<'a>(text: &'a str, fence: &str) -> (&'a str, &'a str) {
    text.split_once(&format!("```{fence}\n"))
        .and_then(|(_, rest)| rest.split_once("```"))
        .unwrap_or_else(|| panic!("the README's example has no further {fence} block"))
}

#[test]
fn the_readmes_example_prints_what_the_readme_shows() {
    let readme = std::fs::read_to_string("../README.md").unwrap();
    let (_, example) = readme.split_once("## An example\n").unwrap();
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let dir = target.join("tmp").join("praxis-readme");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let (home, bin, store) = (dir.join("home"), dir.join("bin"), dir.join("store"));
    [&home.join(".ssh"), &bin, &store]
        .iter()
        .for_each(|made| std::fs::create_dir_all(made).unwrap());
    std::os::unix::fs::symlink(target.join("release").join("praxis"), bin.join("praxis")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let path = std::env::join_paths(
        std::iter::once(bin).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let (first, rest) = block(example, "sh");
    let (first_shown, rest) = block(rest, "text");
    let (second, rest) = block(rest, "sh");
    let (second_shown, _) = block(rest, "text");
    [(first, first_shown), (second, second_shown)]
        .iter()
        .for_each(|(commands, shown)| {
            let ran = Command::new("sh")
                .args(["-e", "-c", commands])
                .current_dir(&store)
                .env("HOME", &home)
                .env("PATH", &path)
                .output()
                .unwrap();
            let printed = String::from_utf8_lossy(&ran.stdout);
            assert!(
                ran.status.success() && printed.ends_with(shown),
                "the commands print {printed:?}, and the README shows {shown:?}: {ran:?}"
            );
        });
}
