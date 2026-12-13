use std::process::Command;

fn block<'a>(text: &'a str, fence: &str) -> &'a str {
    text.split_once(&format!("```{fence}\n"))
        .and_then(|(_, rest)| rest.split_once("```"))
        .map(|(block, _)| block)
        .unwrap_or_else(|| panic!("the README's example has no {fence} block"))
}

#[test]
fn the_readmes_try_it_prints_what_the_readme_shows() {
    let readme = std::fs::read_to_string("../README.md").unwrap();
    let (_, tried) = readme.split_once("## An example\n").unwrap();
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
    let ran = Command::new("sh")
        .args(["-e", "-c", block(tried, "sh")])
        .current_dir(&store)
        .env("HOME", &home)
        .env(
            "PATH",
            std::env::join_paths(
                std::iter::once(bin)
                    .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
            )
            .unwrap(),
        )
        .output()
        .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    let printed = String::from_utf8(ran.stdout).unwrap();
    assert!(
        printed.ends_with(block(tried, "text")),
        "the commands print {printed:?}, and the README shows {:?}",
        block(tried, "text")
    );
}
