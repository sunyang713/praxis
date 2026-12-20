use std::process::Command;

#[test]
fn examples_make_takes_each_program_that_praxis_installs_from_the_folder_that_praxis_help_names() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let release = target.join("release");
    let tree = target.join("tmp").join("praxis-examples-installed");
    tree.exists()
        .then(|| std::fs::remove_dir_all(&tree).unwrap());
    let object = tree.join("store").join("praxis");
    let libexec = object.join("libexec").join("praxis");
    [
        object.join("bin"),
        libexec.clone(),
        tree.join("opt"),
        tree.join("bin"),
    ]
    .iter()
    .for_each(|folder| std::fs::create_dir_all(folder).unwrap());
    let makefile = std::fs::read_to_string("../Makefile").unwrap();
    let programs: Vec<&str> = makefile
        .lines()
        .find_map(|line| line.strip_prefix("programs = "))
        .expect("the Makefile's line of the programs that it installs in libexec/praxis")
        .split_whitespace()
        .collect();
    std::fs::hard_link(release.join("praxis"), object.join("bin").join("praxis")).unwrap();
    programs.iter().for_each(|program| {
        std::fs::hard_link(release.join(program), libexec.join(program)).unwrap();
    });
    std::os::unix::fs::symlink("../store/praxis", tree.join("opt").join("praxis")).unwrap();
    std::os::unix::fs::symlink("../opt/praxis/bin/praxis", tree.join("bin").join("praxis"))
        .unwrap();
    let praxis = tree.join("bin").join("praxis");
    let named = Command::new(&praxis)
        .args(["help", "--machines"])
        .output()
        .unwrap();
    assert_eq!(
        (named.status.success(), String::from_utf8(named.stdout).unwrap()),
        (true, format!("{}\n", libexec.display())),
        "praxis help --machines names libexec/praxis beside the bin folder of the file that the \
         link on PATH resolves to"
    );
}
