use crate::draw::{Item, item, real};
use crate::views::{Applies, Context, Relations, Surface};
use std::collections::{BTreeMap, BTreeSet};

pub const VIEW: Surface = Surface {
    name: "grid",
    sheet: include_str!("grid.css"),
    applies,
    draw,
};

const NAMES: [&str; 3] = ["cell", "cell-1", "cell-2"];

const SIDE: f64 = 48.0;

fn applies(relations: &Relations) -> Applies {
    if NAMES.iter().all(|name| {
        relations
            .get(*name)
            .is_some_and(|pairs| !pairs.is_empty())
    }) {
        Applies::Yes
    } else {
        Applies::No
    }
}

fn axis<'a>(values: &BTreeMap<&'a String, &'a String>) -> Vec<&'a String> {
    values
        .values()
        .map(|value| (value.parse::<i64>().unwrap_or(i64::MAX), *value))
        .collect::<BTreeSet<(i64, &String)>>()
        .into_iter()
        .map(|(_, value)| value)
        .collect()
}

fn draw(context: &Context<'_>) -> Result<Item, String> {
    let end = &context.end.view;
    let of = |name: &str| -> BTreeMap<&String, &String> {
        end.relations
            .get(name)
            .into_iter()
            .flatten()
            .map(|(claim, value)| (claim, value))
            .collect()
    };
    let (digits, rows, columns) = (of("cell"), of("cell-1"), of("cell-2"));
    let (down, across) = (axis(&rows), axis(&columns));
    let digit = |id: &String| -> Item {
        let label = (context.label)(id);
        item(
            "button",
            &format!("digit {}", context.read.states(id).join(" ")),
        )
        .key(id)
        .text(digits.get(id).map_or("", |value| value.as_str()))
        .title(&format!("{label} {}", (context.reading)(id)))
        .to(&(context.to)(&format!("focus {label}")))
    };
    let cells: Vec<Item> = down
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            across
                .iter()
                .enumerate()
                .map(move |(x, column)| (x, y, *row, *column))
        })
        .map(|(x, y, row, column)| {
            item(
                "div",
                &format!(
                    "cell{}{}",
                    if x % 3 == 2 { " east" } else { "" },
                    if y % 3 == 2 { " south" } else { "" }
                ),
            )
            .key(&format!("cell {row} {column}"))
            .place([real(x) * SIDE, real(y) * SIDE, SIDE, SIDE])
            .with(
                end.order
                    .iter()
                    .filter(|id| {
                        digits.contains_key(id)
                            && rows.get(id) == Some(&row)
                            && columns.get(id) == Some(&column)
                    })
                    .map(&digit),
            )
        })
        .collect();
    Ok(item("div", "sudoku").with([
        item("div", "board")
            .place([
                0.0,
                0.0,
                real(across.len()) * SIDE,
                real(down.len()) * SIDE,
            ])
            .with(cells),
        item("p", "legend").text(
            "Each digit is one statement of a cell. A heavy digit is accepted on a sign action, \
             a light digit is derived, a hollow digit is not accepted, a struck digit is set \
             aside, a half-filled digit in a dashed box is contested, and a boxed digit is in a \
             contradiction.",
        ),
    ]))
}
