pub const COMMANDS: [(&str, &str, &str); 12] = [
    (
        "tui",
        "[--store DIR] [--key FILE]",
        "Opens the terminal interface on a store. It shows the store's claims and machines as a \
         tag reads them, and it writes claims, revisions, and assignments. The key ? lists every \
         key, and q quits.",
    ),
    (
        "mcp",
        "[--store DIR] [--key FILE]",
        "Serves a store to a model's session over the Model Context Protocol, on standard input \
         and standard output. Claude Code and Codex start this command, and a person does not.\n\n\
         The session has two tools. The tool query reads the store. The tool mutate writes a \
         claim, a revision of claims, or an assignment. A session runs no machine and changes no \
         tag, so it accepts nothing.",
    ),
    (
        "claim",
        "[--store DIR] [--key FILE] (<statement> | --premise <claim>... [--conclusion <claim>])",
        "Writes a claim and prints its id. A claim has one of three shapes:\n\n  \
         praxis claim \"The fleet has 10 nodes\"\n  \
         praxis claim --premise px-1 --premise px-2 --conclusion px-3\n  \
         praxis claim --premise px-1 --premise px-4\n\n\
         The first states those words. The second states that px-1 and px-2 together give px-3. \
         The third has no conclusion and is a NOT: px-1 and px-4 are not both true.\n\n\
         A claim is not accepted when it is written. It is accepted when a machine assigned to it \
         accepts it, or when it is the conclusion of an accepted claim whose premises are all \
         accepted. The same statement, premises, and conclusion are the same claim, so writing \
         one that the store holds prints the id it has. A statement that begins with - follows \
         the argument --.\n\n\
         With no statement and no premise, the statement is the bytes of standard input, so a \
         statement may hold any bytes:\n\n  \
         praxis claim < statement.txt",
    ),
    (
        "revise",
        "[--store DIR] [--key FILE] (<statement> | --premise <claim>... [--conclusion <claim>] | \
         --machine <file>) --revises <claim or machine>...",
        "Writes a revision and prints its id: a claim that revises the claims named, or a \
         machine that revises the machines named.\n\n  \
         praxis revise \"The fleet has 12 nodes\" --revises px-1\n  \
         praxis revise --machine ./sum --revises 7778955c\n\n\
         A revised claim that is accepted stays current until its revision is accepted, and any \
         other revised claim reads revised at once. Each claim that names a revised claim as a \
         premise is built again with the revision as that premise, and each assignment of a \
         revised claim applies to its revision, so the machines that ran on the earlier claims \
         are to run on the new ones.\n\n\
         With no statement, no premise, and no --machine, the revision's statement is the bytes of \
         standard input.\n\n\
         A claim revises only claims, each named by its number or its id. With --machine, the \
         file's bytes are a machine that takes over the assignments of each machine named, and a \
         machine revises only machines that an assignment, a sign, or a revision of the \
         store already names, each named by its hash or by the first digits of it that no other \
         such machine shares. Each of your tags that trusts a revised machine then trusts the new \
         one too.",
    ),
    (
        "assign",
        "[--store DIR] [--key FILE] <claim> <machine file or hash>",
        "Writes an assignment and prints its action's id. An assignment asks that a machine run \
         on a claim and each revision of it, until a withdraw ends it.\n\n  \
         praxis assign px-1 ./sum\n\n\
         A machine is any executable. It is named by its file, whose bytes the store then keeps, \
         or by the 64 digits of its hash, for your own machine or a machine whose bytes the store \
         holds. An assignment counts in a tag that trusts the machine, and praxis trust adds a \
         machine to a tag.",
    ),
    (
        "withdraw",
        "[--store DIR] [--key FILE] <assign action>...",
        "Ends the assignments that the named assign actions made, and prints its own action's id. \
         An action is named by its id or by the first digits of it that no other action shares.",
    ),
    (
        "query",
        "[--store DIR] [--key FILE] [--tag TAG] <query>",
        "Prints the claims and the machines that a query selects, one to a line: a claim as its \
         number in the store, how it reads, and its statement.\n\n  \
         praxis query accepted\n  \
         praxis query '(minus current accepted)'\n  \
         praxis query '(image premise \"px-3\")'\n\n\
         A query is a name or an s-expression. The names are revised, current, accepted, \
         contested, contradiction, unsigned, ready, and leased. The second query above is the \
         current claims that are not accepted, and the third is the premises of px-3. SPEC.md \
         gives the grammar under the heading The query.",
    ),
    (
        "work",
        "[--store DIR] [--key FILE] [--tag TAG] [QUERY]",
        "Runs one pass of work: it runs each machine that the tag trusts on each \
         current claim that is assigned to the machine, has no sign from it, and has every \
         premise accepted. It signs each run's exit with your key, and it stops when no such claim \
         is left.\n\n\
         A machine reads the claim on its standard input and exits 0 when it proves the claim and \
         1 when it does not; any other exit gives nothing to sign. It prints a line for \
         each run, proved, not proved, or no sign, with what the machine wrote to its standard \
         error, and prints nothing to work when it ran none. A query narrows the claims.\n\n\
         A machine that asks a person asks at the terminal praxis work runs in. So praxis work in a terminal \
         is how you prove the claims assigned to your own machine: it shows each claim and takes \
         yes or no.",
    ),
    (
        "diff",
        "[--store DIR] [--key FILE] [--tag TAG] [--with TAG] [--narrow QUERY] [<first action> \
         [<second action>]]",
        "Prints the claims that a second reading of the store makes worse than a first: a claim \
         no longer accepted, or newly in a contradiction, each with its cause and its \
         provenance. It exits 1 when a claim reads worse, and prints nothing made worse when none \
         does.\n\n  \
         praxis diff 4a8b30a4\n  \
         praxis diff --with what-if\n\n\
         With one action, the first reading is the store at that action and the second is the \
         store now. With two actions, the readings are the store at each. With --with, the \
         second reading also has that tag's machines and keys, which is how a what-if is read. \
         With --narrow, the lines are those of the query's claims.",
    ),
    (
        "trust",
        "[--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...",
        "Adds machines and keys to a tag, and prints the tag.\n\n  \
         praxis trust ./sum\n\n\
         A tag is the machines and the keys whose signs you count. A sign counts when the tag \
         trusts both its machine and the key that signed it: a counted sign of exit 0 is an \
         accept, and one of exit 1 is a reject, and an \
         assignment counts when the tag trusts its machine. A tag is yours and is in no store, so \
         another agent reading the same store may trust other machines and read it otherwise.",
    ),
    (
        "distrust",
        "[--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...",
        "Removes machines and keys from a tag, and prints the tag. The signs of a machine \
         removed from a tag stay in the store and count no longer in that tag.",
    ),
    (
        "help",
        "[<command> | --roff]",
        "Prints the usage of every command, or one command's description. With --roff it prints \
         the manual page, which an install puts where man praxis finds it. The option --help \
         after any command prints the usage and writes nothing.",
    ),
];

pub const OPTIONS: [(&str, &str); 3] = [
    (
        "--store DIR",
        "The store is DIR/.praxis/, which is made at its first use. Without this option the \
         store is the nearest .praxis/ in or above the directory the command runs in, and \
         ~/.praxis/ when there is none.",
    ),
    (
        "--tag TAG",
        "The command reads with the machines and the keys of that tag, a file of \
         ~/.config/praxis/tags/. Without this option the tag is default, and a tag with no file \
         trusts your key and your own machine.",
    ),
    (
        "--key FILE",
        "The command signs with that key and reads as the agent with that key. FILE is a private key's file, \
         or a public key's file whose private half ssh-agent holds. Without this option the key \
         is the first of id_mldsa44_ed25519, id_ed25519, id_ecdsa, and id_rsa in ~/.ssh.",
    ),
];

pub fn usage() -> String {
    COMMANDS
        .iter()
        .enumerate()
        .map(|(at, (name, arguments, _))| {
            format!(
                "{} praxis {name} {arguments}\n",
                if at == 0 { "usage:" } else { "      " }
            )
        })
        .collect()
}

fn roff(text: &str) -> String {
    text.split("\n\n")
        .map(|paragraph| {
            let lines: String = paragraph
                .lines()
                .map(|line| {
                    let escaped = line.trim_start().replace('\\', "\\\\").replace('-', "\\-");
                    if escaped.starts_with(['.', '\'']) {
                        format!("\\&{escaped}\n")
                    } else {
                        format!("{escaped}\n")
                    }
                })
                .collect();
            if paragraph.starts_with("  ") {
                format!(".RS\n.nf\n{lines}.fi\n.RE\n")
            } else {
                lines
            }
        })
        .collect::<Vec<_>>()
        .join(".PP\n")
}

pub fn page() -> String {
    let synopsis: String = COMMANDS
        .iter()
        .map(|(name, arguments, _)| format!("praxis {name} {arguments}\n"))
        .collect();
    let commands: String = COMMANDS
        .iter()
        .map(|(name, arguments, text)| {
            format!(
                ".SS praxis {name}\n{}.PP\n{}",
                roff(&format!("  praxis {name} {arguments}")),
                roff(text)
            )
        })
        .collect();
    let options: String = OPTIONS
        .iter()
        .map(|(option, text)| format!(".TP\n{}{}", roff(option), roff(text)))
        .collect();
    [
        format!(
            ".TH PRAXIS 1 \"\" \"Praxis {}\"\n",
            env!("CARGO_PKG_VERSION")
        ),
        ".SH NAME\npraxis \\- the language of knowledge and work\n".to_owned(),
        format!(".SH SYNOPSIS\n.nf\n{}.fi\n", roff(&synopsis)),
        ".SH DESCRIPTION\n".to_owned(),
        roff(
            "Praxis records claims, has a machine run on each one, and computes what follows. A \
             claim is a statement, or premises that give a conclusion, or premises that are not \
             all true. A machine is any executable that exits 0 when it proves a claim and 1 when \
             it does not. A claim is accepted when a machine you trust proved it under a key you \
             trust, or when it follows from accepted claims, and a claim that is not accepted is \
             work to do.\n\n\
             A store is a log of signed actions, and the log is its only state: an action is \
             added and never changed. Every reading of a store is computed from the log and from \
             a tag, the machines and the keys that the agent reading trusts.\n\n\
             The commands claim, revise, assign, and withdraw write to the log. The command work \
             runs machines and signs their exits. The commands query, diff, and tui read. The \
             commands trust and distrust change a tag. The command mcp serves a store to a \
             model's session.",
        ),
        format!(".SH COMMANDS\n{commands}"),
        format!(".SH OPTIONS\n{options}"),
        ".SH FILES\n".to_owned(),
        roff(
            ".praxis/praxis.db is a store: the log of signed actions and the bytes of each \
             machine it was given.\n\n\
             ~/.config/praxis/tags/ holds one file for each tag, with a line for each machine \
             and each key the tag trusts.\n\n\
             ~/.ssh holds the key that signs. Praxis runs ssh-keygen to sign and asks for no \
             passphrase, so a key with a passphrase signs while ssh-agent holds it.",
        ),
        ".SH EXIT STATUS\n".to_owned(),
        roff(
            "A command exits 0 when it did what it was asked, and 1 with a line on standard \
             error when it did not. The command diff also exits 1 when a claim reads worse.",
        ),
    ]
    .concat()
}
