use std::io::Write;
use std::os::unix::fs::PermissionsExt;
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

#[test]
fn the_hook_writes_the_commit_at_a_branchs_new_tip_as_a_claim() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let hooks = std::fs::canonicalize("../machines/git").expect("the hook's folder");
    let dir = target.join("tmp").join("praxis-hook");
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let (gap, repository, store) = (dir.join("gap"), dir.join("repository"), dir.join("store"));
    let bin = dir.join("bin");
    [&gap, &repository, &store, &bin]
        .iter()
        .for_each(|made| std::fs::create_dir_all(made).unwrap());
    std::os::unix::fs::symlink(target.join("release").join("praxis"), bin.join("praxis")).unwrap();
    let made: Vec<Vec<u8>> = [&gap, &store]
        .iter()
        .flat_map(|folder| [(*folder, &["init"][..]), (*folder, &["key", "me"][..])])
        .map(|(folder, args)| {
            ran(
                Command::new(target.join("release").join("praxis"))
                    .args(args)
                    .current_dir(folder),
                b"",
            )
        })
        .collect();
    let factory = dir.join("factory");
    let keyed = ran(
        Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
            .arg(&factory),
        b"",
    );
    let signed_by: String = ssh_key::PublicKey::from_openssh(
        &std::fs::read_to_string(factory.with_extension("pub")).unwrap(),
    )
    .unwrap()
    .fingerprint(ssh_key::HashAlg::Sha256)
    .as_bytes()
    .iter()
    .map(|byte| format!("{byte:02x}"))
    .collect();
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
                .env("PATH", &path),
            stdin,
        ))
        .unwrap()
    };
    let view = |folder: &std::path::Path, args: &[&str]| -> String {
        String::from_utf8(ran(
            Command::new(target.join("release").join("praxis"))
                .arg("view")
                .arg(args.first().unwrap())
                .arg("--store")
                .arg(folder)
                .args(args.get(1..).unwrap()),
            b"",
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
            &["claim", "--key", "me"],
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
    let assigned = [&store, &gap].map(|folder| {
        let added = view(folder, &["machine", machine.to_str().unwrap()]);
        let mine = std::fs::read(folder.join(".praxis/keys/me")).unwrap();
        let signer: String = std::fs::read_dir(folder.join(".praxis/keys"))
            .unwrap()
            .map(|entry| std::fs::read(entry.unwrap().path()).unwrap())
            .filter(|private| *private != mine)
            .flat_map(|private| private.into_iter().skip(32))
            .map(|byte| format!("{byte:02x}"))
            .collect();
        [
            added,
            view(folder, &["trust", &signer]),
            view(folder, &["assign", &signer, "*"]),
        ]
    });
    praxis(&["work", &first], b"");
    git(&["config", "praxis.store", store.to_str().unwrap()]);
    git(&["config", "praxis.branch", "master"]);
    git(&["config", "core.hooksPath", hooks.to_str().unwrap()]);
    let second = committed("Go.");
    let read = |query: &str| praxis(&["query", query], b"");
    assert!(
        Vec::from(read("accepted")) == Vec::from(read("*"))
            && Vec::from(read(&format!("\"{second}\""))) == Vec::from(read("px-2")),
        "the hook ran the commit's machine on the new tip's commit, and the machine's key \
         signed the run's exit, which wrote the commit's claim: {} {made:?} {keyed:?} \
         {assigned:?}",
        read("*")
    );
    assert_eq!(
        read("accepted").lines().count(),
        2,
        "the commits at both tips are accepted, and the store records no order between them: {}",
        read("*")
    );
    git(&["checkout", "-q", "-b", "side"]);
    committed("Stray.");
    assert_eq!(
        read("*").lines().count(),
        2,
        "a commit on a branch the hook does not track writes nothing"
    );
    git(&["checkout", "-q", "master"]);
    git(&["config", "praxis.store", gap.to_str().unwrap()]);
    let third = committed("Halt.");
    let within = |query: &str| -> String {
        String::from_utf8(ran(
            Command::new(target.join("release").join("praxis"))
                .args(["query", "--store"])
                .arg(&gap)
                .arg(query)
                .env("PATH", &path),
            b"",
        ))
        .unwrap()
    };
    assert!(
        within("*").lines().count() == 1 && within(&format!("\"{third}\"")).starts_with("px-1 "),
        "in a store without the earlier tip's claim, the hook writes the new tip's claim alone: {}",
        within("*")
    );
}
