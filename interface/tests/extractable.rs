//! Nothing under `praxis/` names a path outside it (PD8), so the directory
//! splits out of djs as its own workspace.

use std::fs;
use std::path::Path;

#[test]
fn no_manifest_path_leaves_praxis() {
    let praxis = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap();
    let escapes: Vec<String> = fs::read_dir(&praxis)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|crate_dir| crate_dir.join("Cargo.toml").is_file())
        .flat_map(|crate_dir| {
            fs::read_to_string(crate_dir.join("Cargo.toml"))
                .unwrap()
                .split("path = \"")
                .skip(1)
                .filter_map(|rest| rest.split_once('"').map(|(path, _)| path.to_string()))
                .filter(|path| {
                    !crate_dir
                        .join(path)
                        .canonicalize()
                        .is_ok_and(|resolved| resolved.starts_with(&praxis))
                })
                .map(|path| format!("{}: {path}", crate_dir.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(escapes.is_empty(), "{escapes:#?}");
}
