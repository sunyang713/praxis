use std::path::PathBuf;
use std::process::Command;

struct Scratch {
    home: PathBuf,
    release: PathBuf,
}

fn scratch(name: &str) -> Scratch {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let home = target.join("tmp").join(name);
    home.exists()
        .then(|| std::fs::remove_dir_all(&home).unwrap());
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    Scratch {
        home,
        release: target.join("release"),
    }
}

#[test]
fn site_draws_a_vega_chart_and_refuses_what_it_cannot_draw() {
    let made = scratch("praxis-site-chart");
    let rows: Vec<String> = [1, 2, 3]
        .iter()
        .flat_map(|level| {
            [10, 100, 1000].iter().map(move |claims| {
                format!(
                    "{{\"n\": {claims}, \"k\": {level}, \"written\": {}}}",
                    claims * level
                )
            })
        })
        .collect();
    let chart = format!(
        "{{\"width\": 360, \"height\": 200, \"title\": \"Claims a level writes\",\
         \"data\": [{{\"name\": \"levels\", \"values\": [{}]}}],\
         \"scales\": [\
         {{\"name\": \"x\", \"type\": \"log\", \"domain\": {{\"data\": \"levels\", \"field\": \"n\"}}, \"range\": \"width\"}},\
         {{\"name\": \"y\", \"type\": \"log\", \"domain\": {{\"data\": \"levels\", \"field\": \"written\"}}, \"range\": \"height\"}},\
         {{\"name\": \"level\", \"type\": \"ordinal\", \"domain\": {{\"data\": \"levels\", \"field\": \"k\"}}, \"range\": \"category\"}}],\
         \"axes\": [{{\"orient\": \"bottom\", \"scale\": \"x\", \"title\": \"claims in the store\"}},\
         {{\"orient\": \"left\", \"scale\": \"y\", \"title\": \"claims written\"}}],\
         \"legends\": [{{\"stroke\": \"level\", \"title\": \"level\"}}],\
         \"marks\": [{{\"type\": \"group\", \"from\": {{\"facet\": {{\"name\": \"one\", \"data\": \"levels\", \"groupby\": \"k\"}}}},\
         \"marks\": [{{\"type\": \"line\", \"from\": {{\"data\": \"one\"}}, \"encode\": {{\"enter\": {{\
         \"x\": {{\"scale\": \"x\", \"field\": \"n\"}}, \"y\": {{\"scale\": \"y\", \"field\": \"written\"}},\
         \"stroke\": {{\"scale\": \"level\", \"field\": \"k\"}}}}}}}}]}}]}}",
        rows.join(",")
    );
    let wrote = |name: &str, spec: &str| {
        std::fs::write(
            made.home.join(format!("{name}.md")),
            format!("# A chart\n\n```vega\n{spec}\n```\n"),
        )
        .unwrap();
        Command::new(made.release.join("site"))
            .args(["out", "https://example.invalid/source"])
            .arg(format!("{name}.md"))
            .current_dir(&made.home)
            .output()
            .unwrap()
    };
    let drew = wrote("chart", &chart);
    assert!(drew.status.success(), "site: {drew:?}");
    let page = std::fs::read_to_string(made.home.join("out/chart/index.html")).unwrap();
    assert_eq!(
        page.matches("<path d=\"M").count(),
        3,
        "the page draws one line for each level"
    );
    assert!(
        page.contains("claims in the store") && page.contains("claims written"),
        "the page titles both axes"
    );
    let refused = wrote(
        "signal",
        &chart.replacen("\"width\": 360", "\"signals\": [], \"width\": 360", 1),
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("signal.md: a vega block: signals is outside the subset"),
        "the error names the file and the key that the renderer does not draw"
    );
}

#[test]
fn site_draws_every_diagram_of_the_documents() {
    let made = scratch("praxis-site-diagrams");
    let names: std::collections::BTreeSet<String> = std::fs::read_dir("../docs")
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".md"))
        .collect();
    let files: Vec<String> = names
        .iter()
        .map(|name| format!("docs/{name}"))
        .chain(std::iter::once("SPEC.md".to_owned()))
        .collect();
    let out = made.home.join("out");
    let wrote = Command::new(made.release.join("site"))
        .arg(&out)
        .arg("https://example.invalid/source")
        .args(&files)
        .current_dir("..")
        .output()
        .unwrap();
    assert!(wrote.status.success(), "site: {wrote:?}");
    files.iter().for_each(|file| {
        let source = std::fs::read_to_string(PathBuf::from("..").join(file)).unwrap();
        let folders = file
            .trim_end_matches(".md")
            .split('/')
            .filter(|folder| *folder != "README")
            .fold(out.clone(), |into, folder| into.join(folder));
        let page = std::fs::read_to_string(folders.join("index.html")).unwrap();
        assert_eq!(
            page.matches("<svg class=\"flow").count(),
            source.matches("```mermaid").count() + source.matches("```vega").count(),
            "{file}: the page draws each mermaid block and each vega block of the document"
        );
        assert!(
            !page.contains("language-vega"),
            "{file}: the page shows no vega block as code"
        );
        assert!(
            !page.contains("language-mermaid"),
            "{file}: the page shows no mermaid block as code"
        );
    });
}
