use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary};
use leptos::prelude::AnyView;
use praxis_core::{Action, View};

pub const SETS: [(&str, &str); 6] = [
    ("items", "(minus * (image (converse premise) *))"),
    ("dropped", "(intersect items aside)"),
    ("conflicting", "(intersect items contradiction)"),
    (
        "verified",
        "(minus (intersect items accepted) (union conflicting dropped))",
    ),
    (
        "failing",
        "(minus (intersect items not-proved) (union verified conflicting))",
    ),
    (
        "pending",
        "(minus items (union verified (union conflicting (union failing dropped))))",
    ),
];

const LANES: [Lane; 5] = [
    Lane {
        set: "pending",
        tone: "",
        icon: "◌",
        title: "Pending",
        words: "An item that no check passed or failed, that no passing gate gives from verified inputs, and that is not dropped.",
    },
    Lane {
        set: "failing",
        tone: "not-proved",
        icon: "✗",
        title: "Failed",
        words: "A check failed the item, and none passed it.",
    },
    Lane {
        set: "verified",
        tone: "accepted",
        icon: "✓",
        title: "Verified",
        words: "A check passed the item, or a passing gate gives it from verified inputs.",
    },
    Lane {
        set: "conflicting",
        tone: "contradiction",
        icon: "!",
        title: "In a conflict",
        words: "The item is verified, and so are a conflict check that names it and every other item that the conflict check names.",
    },
    Lane {
        set: "dropped",
        tone: "aside",
        icon: "⊖",
        title: "Dropped",
        words: "The named view sets the item aside, so the item is not verified in this view.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("aside", ("aside", "⊖", "Dropped")),
        ("contradiction", ("contradiction", "!", "In a conflict")),
        ("accepted", ("accepted", "✓", "Passes")),
        ("not-proved", ("not-proved", "✗", "Failed")),
    ],
    otherwise: ("open", "◌", "Pending"),
    flags: &[("contested", "±", "contested")],
    stated: &[
        (
            "Built from",
            "(image premise (minus (image (converse conclusion) {}) aside))",
        ),
        (
            "Goes into",
            "(image conclusion (minus (image (converse premise) {}) aside))",
        ),
        (
            "Conflict checks that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
    ],
    ruled: &[
        ("Its inputs", "(image premise {})"),
        ("What it gives", "(image conclusion {})"),
    ],
    machines: "Checks",
    verbs: Verbs {
        stated: "{} was recorded",
        follows: "{} is built from {}",
        clash: "{} cannot all be verified",
        proved: "the check {} passed {}",
        refused: "the check {} failed {}",
    },
    words: Vocabulary {
        claim: "item",
        premise: "input",
        proposition: "item",
        rule: "gate",
        not: "conflict check",
        machine: "check",
        key: "key",
        action: "event",
        sign: "sign action",
        aside: "dropped",
        goals: "targets",
        needed: "in scope",
        work_left: "to check",
        order: "check order",
        accepted: "verified",
        contradiction: "conflict",
        proved: "passed",
        not_proved: "failed",
        listed: "The items that are not dropped",
        reading: "A check that reads the source passes only that the source states an item, not that the item is so. Each item below is given by a gate whose one input is the source.",
        level: "At level k, every k items have their k + 1 gates: one for each item, that it is verified when the others are, and one conflict check, that they cannot all be verified.",
    },
    glossary: "The changes' words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "dropped",
            "set aside",
            "the named view sets the item aside, so the item is not verified in this view",
        ),
        ("targets", "goals", "the items that the named view wants verified"),
        (
            "in scope",
            "needed",
            "a target, and each gate that gives an item in scope with the gate's inputs",
        ),
        ("to check", "work left", "in scope, and neither verified nor dropped"),
        (
            "check order",
            "machine order",
            "the checks that praxis work runs on an item to check, the most exact first",
        ),
        (
            "gate",
            "claim with premises",
            "its inputs imply the item it gives",
        ),
        (
            "conflict check",
            "NOT",
            "a gate that gives nothing: the items it names cannot all be verified",
        ),
        (
            "check",
            "machine",
            "a program that checks an item; a person's check asks that person",
        ),
        (
            "passed",
            "accept",
            "a check proved the item: a sign of exit 0 that counts",
        ),
        (
            "failed",
            "reject",
            "a check did not prove the item: a sign of exit 1 that counts",
        ),
        (
            "verified",
            "accepted",
            "passed, or given by a passing gate from verified inputs",
        ),
        (
            "conflict",
            "contradiction",
            "a conflict check passes, and every item it names is verified",
        ),
        (
            "event",
            "action",
            "one entry of the log: an item or a gate recorded, or a check result",
        ),
    ],
};

fn status(read: &View, id: &str, _: Option<&str>) -> super::Word {
    reading::status(&READING, read, id)
}

fn told(read: &View, action: &Action, claim: &dyn Fn(&str) -> AnyView) -> (&'static str, AnyView) {
    reading::told(&READING.verbs, read, action, claim)
}

pub const THEME: Theme = Theme {
    name: "changes",
    tiles: &[
        Tile {
            set: "pending",
            icon: "◌",
            words: "pending",
            term: "pending",
        },
        Tile {
            set: "failing",
            icon: "✗",
            words: "failed",
            term: "failing",
        },
        Tile {
            set: "verified",
            icon: "✓",
            words: "verified",
            term: "verified",
        },
        Tile {
            set: "conflicting",
            icon: "!",
            words: "in a conflict",
            term: "conflicting",
        },
        Tile {
            set: "dropped",
            icon: "⊖",
            words: "dropped",
            term: "dropped",
        },
    ],
    search: "Search the items  ·  press /",
    sheet: include_str!("tracker.css"),
    hint: "No item is in focus. Click an item to read it here in full.",
    lanes: &LANES,
    rules: Rules::Lines,
    key: Key {
        marks: &[(
            "k",
            "",
            "an item",
            "An item: a claim with no premises.",
        )],
        focused: "the item in focus",
        lines: &[
            (
                "line accepted",
                "from a verified item to the item it goes into",
            ),
            ("line contested", "from a disputed item"),
            ("line contradiction", "from an item in a conflict"),
            ("line", "from an item not verified"),
        ],
        how: "click an item to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer verified",
        "newly in a conflict",
        "newly verified",
        "no longer in a conflict",
    ],
    unchanged: "No item became verified or stopped being verified at this event, and no conflict began or ended.",
    told,
    words: READING.words,
    status,
    card: |read, id, _| reading::card(&READING, read, id),
    pane: |end, read, scene, asked| reading::pane(&READING, told, end, read, scene, asked),
    glossary: || reading::glossary(&READING),
    page: super::raw,
};
