use praxis_core::View;

pub const NAMES: [&str; 5] = ["day", "place", "row", "column", "sky"];

const FORM: [&str; 5] = [
    "The forecast of ",
    " for ",
    ", at row ",
    ", column ",
    " of the map, is ",
];

const NUMBERED: [&str; 2] = ["row", "column"];

const END: &str = ".";

pub fn relations(read: View) -> View {
    let [head, between @ ..] = FORM;
    let placed: Vec<(String, Vec<String>)> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            let body = std::str::from_utf8(&entry.statement)
                .ok()?
                .strip_prefix(head)?
                .strip_suffix(END)?;
            between
                .iter()
                .try_fold(
                    (Vec::new(), body),
                    |(found, rest): (Vec<String>, &str), next| {
                        rest.split_once(*next).map(|(part, after)| {
                            (found.into_iter().chain([part.to_owned()]).collect(), after)
                        })
                    },
                )
                .map(|(found, last)| {
                    NAMES
                        .iter()
                        .zip(found.into_iter().chain([last.to_owned()]))
                        .map(|(name, part)| match *name {
                            "day" => part.strip_suffix(',').unwrap_or(&part).to_owned(),
                            _ => part,
                        })
                        .collect::<Vec<String>>()
                })
                .filter(|parts| {
                    NAMES.iter().zip(parts).all(|(name, part)| {
                        !part.is_empty()
                            && (!NUMBERED.contains(name)
                                || part.bytes().all(|byte| byte.is_ascii_digit()))
                    })
                })
                .map(|parts| (id.clone(), parts))
        })
        .collect();
    crate::related(
        read,
        NAMES.iter().enumerate().map(|(at, name)| {
            (
                *name,
                placed
                    .iter()
                    .filter_map(|(id, parts)| {
                        parts.get(at).map(|part| (id.clone(), part.clone()))
                    })
                    .collect(),
            )
        }),
    )
}
