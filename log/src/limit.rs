use std::collections::BTreeSet;

pub fn limited<R>(
    keys: &BTreeSet<String>,
    limits: &BTreeSet<(String, String)>,
    sound: impl FnOnce() -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    match limits.iter().find(|(key, _)| !keys.contains(key)) {
        Some((key, id)) => refuse(format!(
            "`to {key} {id}` names a key with no `trust` line. Trust the key to that action \
             with `praxis view trust --to {id} {key}`"
        )),
        None => sound(),
    }
}
