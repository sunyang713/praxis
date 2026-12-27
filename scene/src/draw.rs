#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub tag: &'static str,
    pub key: String,
    pub class: String,
    pub text: String,
    pub title: String,
    pub to: Option<String>,
    pub probe: String,
    pub place: Option<[f64; 4]>,
    pub children: Vec<Item>,
}

pub fn item(tag: &'static str, class: &str) -> Item {
    Item {
        tag,
        class: class.to_owned(),
        ..Item::default()
    }
}

pub fn real(count: usize) -> f64 {
    u32::try_from(count).map_or(f64::MAX, f64::from)
}

pub(crate) fn staged(name: &str, field: Item, notes: impl IntoIterator<Item = Item>) -> Item {
    item("div", name).with([
        item("div", "notes").key("notes").with(notes),
        item("div", "stage").key("stage").with([Item {
            key: "plane".to_owned(),
            class: format!("{} plane", field.class),
            ..field
        }]),
    ])
}

impl Item {
    pub fn key(self, key: &str) -> Self {
        Self {
            key: key.to_owned(),
            ..self
        }
    }

    pub fn text(self, text: &str) -> Self {
        Self {
            text: text.to_owned(),
            ..self
        }
    }

    pub fn title(self, title: &str) -> Self {
        Self {
            title: title.to_owned(),
            ..self
        }
    }

    pub fn to(self, to: &str) -> Self {
        Self {
            to: Some(to.to_owned()),
            ..self
        }
    }

    pub fn probe(self, probe: &str) -> Self {
        Self {
            probe: probe.to_owned(),
            ..self
        }
    }

    pub fn place(self, place: [f64; 4]) -> Self {
        Self {
            place: Some(place),
            ..self
        }
    }

    pub fn with(self, children: impl IntoIterator<Item = Self>) -> Self {
        Self {
            children: children.into_iter().collect(),
            ..self
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub address: String,
    pub title: String,
    pub clock: u32,
    pub marks: Vec<(String, &'static str)>,
    pub root: Item,
}

fn lines(item: &Item, depth: usize, name: &dyn Fn(&str) -> String) -> Vec<String> {
    let quoted = |head: &str, value: &str| {
        if value.is_empty() {
            String::new()
        } else {
            format!(" {head}={value:?}")
        }
    };
    std::iter::once(format!(
        "{}{}{}{}{}{}{}{}{}",
        "  ".repeat(depth),
        item.tag,
        item.class
            .split_whitespace()
            .map(|class| format!(".{class}"))
            .collect::<String>(),
        if item.key.is_empty() {
            String::new()
        } else {
            format!(" key={}", name(&item.key))
        },
        quoted("text", &item.text),
        quoted("title", &item.title),
        item.to
            .as_ref()
            .map_or_else(String::new, |to| format!(" to=?{to}")),
        quoted("probe", &item.probe),
        item.place
            .map_or_else(String::new, |[x, y, w, h]| format!(" at={x},{y},{w},{h}")),
    ))
    .chain(
        item.children
            .iter()
            .flat_map(|child| lines(child, depth + 1, name)),
    )
    .collect()
}

pub fn printed(
    scene: &Scene,
    name: &dyn Fn(&str) -> String,
    said: &dyn Fn(&str) -> String,
) -> String {
    [
        format!("address ?{}", scene.address),
        format!("title {}", scene.title),
        format!("clock {}", scene.clock),
    ]
    .into_iter()
    .chain(
        scene
            .marks
            .iter()
            .map(|(key, mark)| format!("mark {mark} {} {}", name(key), said(key))),
    )
    .chain(lines(&scene.root, 0, name))
    .map(|line| format!("{line}\n"))
    .collect()
}
