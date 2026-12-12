use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

fn ran(command: &mut Command, stdin: &[u8]) -> Vec<u8> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    let ended = child.wait_with_output().unwrap();
    assert!(ended.status.success(), "{command:?}: {ended:?}");
    ended.stdout
}

fn key(file: &Path) -> String {
    ran(
        Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
            .arg(file),
        b"",
    );
    ssh_key::PublicKey::from_openssh(&std::fs::read_to_string(file.with_extension("pub")).unwrap())
        .unwrap()
        .fingerprint(ssh_key::HashAlg::Sha256)
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn the_hook_writes_the_commit_at_a_branchs_new_tip_as_a_revision_of_the_earlier_tips() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let hooks = std::fs::canonicalize("../machines/git").expect("the hook's folder");
    let dir = target.join("tmp").join("praxis-hook");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let (home, repository, store) = (dir.join("home"), dir.join("repository"), dir.join("store"));
    let bin = dir.join("bin");
    [&home.join(".ssh"), &repository, &store, &bin]
        .iter()
        .for_each(|made| std::fs::create_dir_all(made).unwrap());
    std::os::unix::fs::symlink(target.join("release").join("praxis"), bin.join("praxis")).unwrap();
    key(&home.join(".ssh").join("id_ed25519"));
    let factory = dir.join("factory");
    let signed_by = key(&factory);
    let path = std::env::join_paths(
        std::iter::once(bin).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let praxis = |args: &[&str], stdin: &[u8]| -> String {
        String::from_utf8(ran(
            Command::new(target.join("release").join("praxis"))
                .arg(args.first().unwrap())
                .arg("--store")
                .arg(&store)
                .args(args.get(1..).unwrap())
                .env("HOME", &home)
                .env("PATH", &path),
            stdin,
        ))
        .unwrap()
    };
    let git = |args: &[&str]| -> String {
        String::from_utf8(ran(
            Command::new("git")
                .arg("-C")
                .arg(&repository)
                .args(["-c", "user.name=praxis"])
                .args(["-c", "user.email=praxis@example.com"])
                .args(["-c", "gpg.format=ssh", "-c"])
                .arg(format!("user.signingkey={}", factory.display()))
                .args(args)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("HOME", &home)
                .env("PATH", &path),
            b"",
        ))
        .unwrap()
        .trim()
        .to_owned()
    };
    let committed = |message: &str| {
        git(&["commit", "-q", "-S", "--allow-empty", "-m", message]);
        git(&["rev-parse", "HEAD"])
    };
    git(&["init", "-q", "-b", "master", "--object-format=sha256"]);
    let first = committed("Run.");
    let commit = git(&["cat-file", "commit", &first]) + "\n";
    assert_eq!(
        praxis(
            &["claim"],
            format!("commit {}\0{commit}", commit.len()).as_bytes()
        )
        .trim(),
        first,
        "the claim's id is the commit's hash"
    );
    let machine = dir.join("factorys");
    std::fs::write(
        &machine,
        [
            std::fs::read(target.join("release").join("git-commit")).unwrap(),
            signed_by.into_bytes(),
        ]
        .concat(),
    )
    .unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o700)).unwrap();
    praxis(&["assign", &first, machine.to_str().unwrap()], b"");
    ran(
        Command::new(target.join("release").join("praxis"))
            .arg("trust")
            .arg(&machine)
            .env("HOME", &home),
        b"",
    );
    praxis(&["work"], b"");
    git(&["config", "praxis.store", store.to_str().unwrap()]);
    git(&["config", "praxis.branch", "master"]);
    git(&["config", "core.hooksPath", hooks.to_str().unwrap()]);
    let second = committed("Go.");
    let read = |query: &str| praxis(&["query", query], b"");
    assert!(
        read("current").starts_with("px-1 [accepted] commit ")
            && read(&format!("\"{second}\"")).starts_with("px-2 [not accepted, unsigned] commit "),
        "the hook wrote the new tip's commit, which waits for its machine: {}",
        read("*")
    );
    praxis(&["work"], b"");
    assert!(
        read("revised").starts_with("px-1 ") && read("accepted").starts_with("px-2 [accepted] "),
        "once its machine proves the new tip's commit, the earlier tip's is revised: {}",
        read("*")
    );
    git(&["checkout", "-q", "-b", "side"]);
    committed("Stray.");
    assert_eq!(
        read("*").lines().count(),
        2,
        "a commit on a branch the hook does not track writes nothing"
    );
    let gap = dir.join("gap");
    std::fs::create_dir_all(&gap).unwrap();
    git(&["checkout", "-q", "master"]);
    git(&["config", "praxis.store", gap.to_str().unwrap()]);
    let third = committed("Halt.");
    let within = |query: &str| -> String {
        String::from_utf8(ran(
            Command::new(target.join("release").join("praxis"))
                .args(["query", "--store"])
                .arg(&gap)
                .arg(query)
                .env("HOME", &home)
                .env("PATH", &path),
            b"",
        ))
        .unwrap()
    };
    assert_eq!(
        within("*").lines().count(),
        2,
        "in a store without the earlier tip's claim, the hook writes both tips' claims"
    );
    assert!(
        within(&format!("(image revises \"{third}\")")).starts_with("px-1 ")
            && within(&format!("\"{second}\"")).starts_with("px-1 "),
        "and the new tip's claim revises the earlier tip's: {}",
        within("*")
    );
}
