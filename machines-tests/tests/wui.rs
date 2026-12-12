use std::process::Command;

#[test]
fn the_manual_of_praxis_wui_names_the_levels_page_and_the_named_view_in_the_address() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let ran = Command::new(target.join("release").join("praxis"))
        .args(["help", "wui"])
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis help wui: {ran:?}");
    let text = String::from_utf8(ran.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    [
        "usage: praxis wui [--store DIR]... [--key FILE] [--port PORT]",
        "a menu at the top of each page leads to the same page of each other store",
        "the claims, the sources, the graph, the work, and the levels",
        "as ?view=NAME",
        "The levels' page offers levels 1, 2, and 3 and any level typed in",
        "the page itself writes nothing",
    ]
    .iter()
    .for_each(|words| assert!(text.contains(words), "{words:?} is not in: {text}"));
    assert!(!text.contains("tag"), "the manual says tag: {text}");
}
