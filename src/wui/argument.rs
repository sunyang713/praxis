use super::reading::{self, Reading, Verbs};
use super::theme::{Key, Lane, Rules, Theme, Tile, Vocabulary};
use leptos::prelude::AnyView;
use praxis_core::{Action, View};

pub const SETS: [(&str, &str); 6] = [
    ("points", "(minus current (image (converse premise) *))"),
    ("inconsistent", "(intersect points contradiction)"),
    (
        "overruled",
        "(minus (intersect points not-proved) inconsistent)",
    ),
    (
        "established",
        "(minus (intersect points accepted) inconsistent)",
    ),
    (
        "argued",
        "(minus (intersect points (image conclusion (intersect current (image (converse conclusion) *)))) \
         (union established (union inconsistent overruled)))",
    ),
    (
        "asserted",
        "(minus points (union established (union inconsistent (union overruled argued))))",
    ),
];

const LANES: [Lane; 5] = [
    Lane {
        set: "asserted",
        tone: "",
        icon: "○",
        title: "Asserted",
        words: "A point that no argument concludes and no reviewer has upheld.",
    },
    Lane {
        set: "argued",
        tone: "",
        icon: "◐",
        title: "Argued",
        words: "An argument concludes the point, and the point is not established yet: a reason of the argument, or the argument itself, is not established.",
    },
    Lane {
        set: "overruled",
        tone: "not-proved",
        icon: "✗",
        title: "Overruled",
        words: "Every reviewer of the point has reviewed it, and none upheld it.",
    },
    Lane {
        set: "established",
        tone: "accepted",
        icon: "✓",
        title: "Established",
        words: "A reviewer upheld the point, or an established argument concludes it from established reasons.",
    },
    Lane {
        set: "inconsistent",
        tone: "contradiction",
        icon: "!",
        title: "Inconsistent",
        words: "The point is established, and so are an incompatibility that names it and every other point that the incompatibility names.",
    },
];

const READING: Reading = Reading {
    sets: &SETS,
    lanes: &LANES,
    others: &[
        ("revised", ("revised", "↻", "Amended")),
        ("contradiction", ("contradiction", "!", "Inconsistent")),
        ("accepted", ("accepted", "✓", "Upheld")),
        ("not-proved", ("not-proved", "✗", "Not upheld")),
    ],
    otherwise: ("open", "○", "Not established"),
    flags: &[("contested", "±", "disputed")],
    stated: &[
        ("Arguments for it", "(image (converse conclusion) {})"),
        (
            "A reason in",
            "(intersect (image (converse premise) {}) (image (converse conclusion) *))",
        ),
        (
            "Incompatibilities that name it",
            "(minus (image (converse premise) {}) (image (converse conclusion) *))",
        ),
        ("It amends", "(image revises {})"),
        ("Amended by", "(image (converse revises) {})"),
    ],
    ruled: &[
        ("Its reasons", "(image premise {})"),
        ("Its point", "(image conclusion {})"),
        ("It amends", "(image revises {})"),
        ("Amended by", "(image (converse revises) {})"),
    ],
    machines: "Reviewers",
    running: "is reviewing it",
    waiting: "has not reviewed it",
    verbs: Verbs {
        stated: "{} was stated",
        follows: "{} follows from {}",
        clash: "{} cannot all hold",
        revises: "{} amends {}",
        replaced: "the reviewer {} replaces an earlier reviewer",
        assigned: "{} is put to the reviewer {}",
        proved: "the reviewer {} upheld {}",
        refused: "the reviewer {} did not uphold {}",
        withdrawn: "a review was withdrawn",
    },
    words: Vocabulary {
        claim: "point",
        premise: "reason",
        proposition: "point",
        rule: "argument",
        not: "incompatibility",
        machine: "reviewer",
        key: "account",
        action: "entry",
        sign: "review",
        revision: "amendment",
        accepted: "established",
        contradiction: "inconsistency",
        proved: "upheld",
        not_proved: "did not uphold",
        listed: "The current points",
        reading: "A reviewer that reads the source upholds only that the source states a point, not that the point is so. Each point below is the conclusion of an argument whose one reason is the source.",
        level: "At level k, every k current points have their k + 1 arguments: one for each point, that the others are reasons for it, and one incompatibility, that they cannot all hold.",
    },
    glossary: "The argument's words, and the word of Praxis that each stands for",
    glossed: &[
        (
            "argument",
            "claim with premises",
            "its reasons imply its point",
        ),
        (
            "reason",
            "premise",
            "a point that an argument names as one of its inputs",
        ),
        (
            "incompatibility",
            "NOT",
            "an argument with no point: the points it names cannot all hold",
        ),
        (
            "reviewer",
            "machine",
            "what an assignment asks to run on a point; a person's machine asks that person",
        ),
        (
            "upheld",
            "accept",
            "a reviewer proved the point: a sign of exit 0 that counts",
        ),
        (
            "did not uphold",
            "reject",
            "a reviewer did not prove the point: a sign of exit 1 that counts",
        ),
        (
            "established",
            "accepted",
            "upheld, or concluded by an established argument from established reasons",
        ),
        (
            "inconsistency",
            "contradiction",
            "an incompatibility is established, and so is every point it names",
        ),
        (
            "disputed",
            "contested",
            "one reviewer upheld the point and another did not",
        ),
        (
            "amends",
            "revises",
            "the point is a revision of an earlier point",
        ),
        (
            "entry",
            "action",
            "one entry of the log: a point or an argument stated, an amendment, an assignment, a withdrawal, or a review",
        ),
        (
            "account",
            "key",
            "what signs each entry; its id is the one name of a person, a script, or a session",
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
    name: "argument",
    tiles: &[
        Tile {
            set: "asserted",
            icon: "○",
            words: "asserted",
            term: "asserted",
        },
        Tile {
            set: "argued",
            icon: "◐",
            words: "argued",
            term: "argued",
        },
        Tile {
            set: "overruled",
            icon: "✗",
            words: "overruled",
            term: "overruled",
        },
        Tile {
            set: "established",
            icon: "✓",
            words: "established",
            term: "established",
        },
        Tile {
            set: "inconsistent",
            icon: "!",
            words: "inconsistent",
            term: "inconsistent",
        },
        Tile {
            set: "contested",
            icon: "±",
            words: "disputed",
            term: "contested",
        },
    ],
    search: "Search the points  ·  press /",
    sheet: include_str!("tracker.css"),
    hint: "No point is in focus. Click a point or an argument to read it here in full.",
    lanes: &LANES,
    narrow: ["Only the points you review", "All the points"],
    rules: Rules::Marks,
    key: Key {
        marks: &[
            (
                "k",
                "",
                "a point",
                "A point: a claim with no premises that no claim revises.",
            ),
            (
                "k rule",
                "⇒",
                "an argument",
                "An argument: its reasons imply its point, and a reviewer upholds that they do.",
            ),
            (
                "k rule not",
                "⊥",
                "an incompatibility",
                "An incompatibility: the points it names cannot all hold.",
            ),
            (
                "k rule bundle",
                "⇒⇒⊥",
                "arguments among the same points",
                "Arguments among the same points, drawn as one mark. Point at the mark to see each one.",
            ),
        ],
        focused: "the point in focus",
        lines: &[
            ("line accepted", "established"),
            ("line contested", "disputed"),
            ("line contradiction", "inconsistent"),
            ("line", "not established"),
        ],
        how: "click a point to read it · drag to move · pinch to zoom · double-click to see the whole graph",
    },
    changed: [
        "no longer established",
        "newly inconsistent",
        "newly established",
        "no longer inconsistent",
    ],
    unchanged: "No point became established or stopped being established at this entry, and no inconsistency began or ended.",
    told,
    words: READING.words,
    status,
    card: |read, id, _| reading::card(&READING, read, id),
    pane: |end, read, scene, asked| reading::pane(&READING, told, end, read, scene, asked),
    glossary: || reading::glossary(&READING),
    page: super::raw,
};
