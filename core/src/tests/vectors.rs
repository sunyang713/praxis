use super::{claim, gives, now, stated, store, writer};
use crate::entry::Action;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[test]
fn the_published_vectors_hold_the_bytes_whose_hashes_are_a_claims_and_an_actions_ids() {
    let mut store = store("vectors", std::process::id());
    let [nodes, serves, capacity] = [
        "The fleet has 100 nodes",
        "Each node serves at most 1,000 requests a second",
        "The fleet serves at most 100,000 requests a second",
    ]
    .map(|text| (stated(text), claim(&mut store, &stated(text))));
    let premised = gives(&[&nodes.1, &serves.1], Some(&capacity.1));
    let not = gives(&[&capacity.1], None);
    let written: BTreeSet<String> = [claim(&mut store, &premised), claim(&mut store, &not)]
        .into_iter()
        .collect();
    let framed = |kind: &str, form: &[u8]| {
        [format!("{kind} {}\0", form.len()).as_bytes(), form].concat()
    };
    let read = now(&store, &[], &[&writer()]);
    let entries: BTreeMap<String, Vec<u8>> = [nodes.0, serves.0, capacity.0, premised, not]
        .iter()
        .map(|entry| (entry.id(), framed("claim", &entry.form())))
        .chain(read.actions.iter().map(|action| {
            (
                action.id.clone(),
                framed(
                    "action",
                    Action::form(&action.after, &action.r#type, &action.key, &action.signature)
                        .as_bytes(),
                ),
            )
        }))
        .collect();
    assert!(
        written.iter().all(|id| entries.contains_key(id)),
        "the claims written are the claims framed"
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../vectors");
    assert!(
        entries
            .iter()
            .all(|(id, bytes)| crate::hash(bytes) == *id),
        "an entry's id is the SHA-256 of its framed form"
    );
    assert_eq!(
        std::fs::read_dir(&dir)
            .unwrap()
            .map(|file| file.unwrap().file_name().into_string().unwrap())
            .filter(|name| name != "key.pub")
            .map(|name| {
                let bytes = std::fs::read(dir.join(&name)).unwrap();
                (name, bytes)
            })
            .collect::<BTreeMap<_, _>>(),
        entries,
        "each file of vectors/ is named by its id and holds the bytes hashed"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("key.pub")).unwrap(),
        format!(
            "{}\n",
            writer().private.public_key().to_openssh().unwrap()
        ),
        "vectors/key.pub is the public key whose signatures the actions carry"
    );
}
