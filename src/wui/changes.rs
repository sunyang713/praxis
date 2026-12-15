use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary};
use leptos::prelude::AnyView;
use praxis_core::{Action, View};

pub const SETS: [(&str, &str); 7] = [
    ("items", "(minus * (image (converse premise) *))"),
    ("latest", "(intersect items current)"),
    ("conflicting", "(intersect latest contradiction)"),
    (
        "verified",
        "(minus (intersect latest accepted) conflicting)",
    ),
    (
        "failing",
        "(minus (intersect latest not-proved) (union verified conflicting))",
    ),
    (
        "pending",
        "(minus latest (union verified (union conflicting failing)))",
    ),
    ("superseded", "(minus items current)"),
];

const LANES: [Lane; 5] = [
    Lane {
        set: "pending",
        tone: "",
        icon: "◌",
        title: "Pending",
        words: "The latest version of an item, not verified yet: a check has not run, or an input is not verified.",
    },
    Lane {
        set: "failing",
        tone: "not-proved",
        icon: "✗",
        title: "Failed",
        words: "Every check of the item has run, and none passed it.",
    },
    Lane {
        set: "verified",
        tone: "accepted",
        icon: "✓",
        title: "Verified",
        words: "A check passed the latest version of the item, or a passing gate gives it from verified inputs.",
    },
    Lane {
        set: "conflicting",
        tone: "contradiction",
        icon: "!",
        title: "In a conflict",
        words: "The item is verified, and so are a conflict check that names it and every other item that the conflict check names.",
    },
    Lane {
        set: "superseded",
        tone: "",
        icon: "↻",
        title: "Superseded",
        words: "A later version of the item counts, so the item is no longer the latest.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("revised", ("revised", "↻", "Superseded")),
        ("contradiction", ("contradiction", "!", "In a conflict")),
        ("accepted", ("accepted", "✓", "Passes")),
        ("not-proved", ("not-proved", "✗", "Failed")),
    ],
    otherwise: ("open", "◌", "Pending"),
    flags: &[("contested", "±", "disputed")],
    stated: &[
        ("Earlier versions", "(image (closure revises) {})"),
        ("Later versions", "(image (closure (converse revises)) {})"),
        (
            "Built from",
            "(image premise (intersect current (image (converse conclusion) {})))",
        ),
        (
            "Goes into",
            "(image conclusion (intersect current (image (converse premise) {})))",
        ),
        (
            "Conflict checks that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
    ],
    ruled: &[
        ("Its inputs", "(image premise {})"),
        ("What it gives", "(image conclusion {})"),
        ("Earlier versions", "(image (closure revises) {})"),
        ("Later versions", "(image (closure (converse revises)) {})"),
    ],
    machines: "Checks",
    running: "is running",
    waiting: "has not run",
    verbs: Verbs {
        stated: "{} was recorded",
        follows: "{} is built from {}",
        clash: "{} cannot all be verified",
        revises: "{} supersedes {}",
        replaced: "the check {} supersedes an earlier check",
        assigned: "{} is checked by {}",
        proved: "the check {} passed {}",
        refused: "the check {} failed {}",
        withdrawn: "a check was withdrawn",
    },
    words: Vocabulary {
        claim: "item",
        premise: "input",
        proposition: "item",
        rule: "gate",
        not: "conflict check",
        machine: "check",
        key: "account",
        action: "event",
        sign: "check result",
        revision: "later version",
        accepted: "verified",
        contradiction: "conflict",
        proved: "passed",
        not_proved: "failed",
        listed: "The latest items",
        reading: "A check that reads the source passes only that the source states an item, not that the item is so. Each item below is given by a gate whose one input is the source.",
        level: "At level k, every k latest items have their k + 1 gates: one for each item, that it is verified when the others are, and one conflict check, that they cannot all be verified.",
    },
    glossary: "The changes' words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "later version",
            "revision",
            "an item that a revise action names, with each item it supersedes",
        ),
        (
            "supersedes",
            "revises",
            "the item is a later version of an earlier item",
        ),
        ("latest", "current", "no later version of the item counts"),
        (
            "superseded",
            "revised",
            "a later version of the item counts, so it is no longer the latest",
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
            "what an assignment asks to run on an item; a person's machine asks that person",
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
            "one entry of the log: an item or a gate recorded, a later version, an assignment, a withdrawal, or a check result",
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
            set: "superseded",
            icon: "↻",
            words: "superseded",
            term: "superseded",
        },
    ],
    search: "Search the items  ·  press /",
    sheet: include_str!("tracker.css"),
    hint: "No item is in focus. Click an item to read it here in full, with its versions.",
    lanes: &LANES,
    narrow: ["Only the items your check runs on", "All the items"],
    rules: Rules::Lines,
    key: Key {
        marks: &[(
            "k",
            "",
            "an item",
            "An item: a claim with no premises that no claim revises.",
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
