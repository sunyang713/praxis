use std::process::{Command, Stdio};

#[test]
fn the_syllogism_proves_one_correct_use_of_its_rule_and_no_other_claim() {
    let machine = std::fs::canonicalize("../examples/socrates/machines/syllogism").unwrap();
    let dir = std::fs::canonicalize("../target")
        .unwrap()
        .join("tmp")
        .join("praxis-syllogism");
    std::fs::create_dir_all(&dir).unwrap();
    let exit = |name: &str, context: &str| {
        let file = dir.join(name);
        std::fs::write(&file, context).unwrap();
        Command::new(&machine)
            .stdin(Stdio::from(std::fs::File::open(&file).unwrap()))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
            .unwrap()
    };
    assert_eq!(
        exit(
            "step",
            "premise 18\nSocrates is a man.premise 19\nAll men are mortal.conclusion 19\nSocrates \
             is mortal."
        ),
        0,
        "the syllogism proves the step from Plato's two statements to Aristotle's"
    );
    assert_ne!(
        exit(
            "another-kind",
            "premise 18\nSocrates is a man.premise 20\nAll dogs are mortal.conclusion \
             19\nSocrates is mortal."
        ),
        0,
        "the syllogism proves no step whose kind differs between the premises"
    );
    assert_ne!(
        exit("statement", "statement 19\nSocrates is mortal."),
        0,
        "the syllogism proves no statement without premises"
    );
}
