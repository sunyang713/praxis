pub const COMMANDS: [(&str, &str, &str); 14] = [
    (
        "init",
        "[--store DIR]",
        "Makes a store, the folder .praxis/, in the directory that the command runs in, or in DIR \
         with --store, and prints the store's folder. Each command run in that directory or in a \
         directory below it then opens that store, so a trial in a new directory leaves \
         ~/.praxis/ as it was.\n\n  \
         mkdir ~/trial && cd ~/trial && praxis init\n\n\
         In a directory that already has a store, praxis init changes nothing and says so.",
    ),
    (
        "tui",
        "[--store DIR] [--key FILE]",
        "Opens the terminal interface on a store. The interface shows the store's claims and \
         machines as a tag reads them, and writes claims, revisions, and assignments. Press ? to \
         list the keyboard shortcuts, and q to quit.",
    ),
    (
        "mcp",
        "[--store DIR] [--key FILE]",
        "Serves a store to a model's session over the Model Context Protocol, on standard input \
         and standard output. Claude Code or Codex starts this command for a session.\n\n\
         The session has two tools. The tool query reads the store. The tool mutate writes a \
         claim, a revision of claims, or an assignment. Neither tool runs a machine or changes a \
         tag, so what a session writes through them accepts nothing.",
    ),
    (
        "view",
        "[--store DIR] [--key FILE] [--port PORT]",
        "Serves a store to a web browser on this computer, and prints the address to open. The \
         page shows the store as a tag reads it: a count of the claims in each reading, a search, \
         and a map of the store. Every claim has one place on the map, set by its premises and \
         conclusions alone, so its place is the same in every tag. A claim's page shows the claim, \
         the claims that give it, the claims it gives, the NOTs that name it, and its versions as \
         cards joined by lines, with every other claim as a dot, and a click on a link moves the \
         view across the map to the claim it names. The graph's page shows the whole map after any \
         number of the log's actions: a slider reads the store after its first actions, each claim \
         appears when it is written, and the page names each action, the key that signed it, and \
         what it changed. Clicking a count there lights its claims on the map. Claims with \
         premises that join the same claims, such as a claim each way between two claims and a \
         NOT of both, share one mark until the pointer rests on it. A claim's page \
         has the same slider, and a link between the graph and a claim moves the view across one \
         map and keeps the point of the log. A source's page shows a source of prose beside its propositions, each \
         with its reading, whether a machine proved that the source states it, and the NOTs it is \
         under. The work's page sorts each claim that is not accepted by where its work stands: \
         no machine assigned, waiting on premises, ready to run, running under a lease, or signed \
         by every machine and proved by none.\n\n  \
         praxis view\n\n\
         Each count is a query, and so is each direction from a claim, and the page shows the \
         query beside it. A \
         panel lists the machines and the keys that the store names: unchecking one that the tag \
         trusts, or checking one that it does not, reads the store again with that change and \
         shows the claims the change makes worse and better, each with its cause. The command \
         writes nothing to the store and changes no tag, and the page redraws when the store \
         changes. It answers only a request to 127.0.0.1 or localhost.",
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
         Writing a claim accepts nothing. A claim is accepted when a machine assigned to it \
         proves it, and the tag trusts the machine and the key that signed the exit, or when it \
         is the conclusion of an accepted claim whose premises are all accepted. The same \
         statement, premises, and conclusion are the same claim, so writing a claim already in \
         the store prints that claim's id. Put -- before a statement that begins \
         with -.\n\n\
         With no statement and no premise, praxis claim reads the statement from standard input, \
         so a statement may contain any bytes:\n\n  \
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
         An accepted claim stays current until its revision is accepted, but a claim that is not \
         accepted reads revised at once. Each claim that names a revised claim as a premise is \
         built again with the revision as that premise, and each assignment of a revised claim \
         applies to its revision, so the machines that ran on the earlier claims are to run on \
         the new ones.\n\n\
         With no statement, no premise, and no --machine, praxis revise reads the revision's \
         statement from standard input.\n\n\
         A claim revises only claims, each named by its number or its id. With --machine, the \
         file's bytes are a machine, and the revision carries forward the assignments of each \
         machine named. A \
         machine revises only machines that an assignment, a sign, or a revision of the store \
         already names; name each by its hash or by the first digits of the hash that no other \
         such machine shares. Each of your tags that trusts both a revised machine and your key \
         then trusts the new machine too.",
    ),
    (
        "assign",
        "[--store DIR] [--key FILE] <claim> <machine file or hash>",
        "Writes an assignment and prints the assign action's id. An assignment asks that a \
         machine run on a claim and on each revision of the claim, until a withdraw action ends \
         the assignment.\n\n  \
         praxis assign px-1 ./sum\n\n\
         A machine is any executable. Name it by its file, whose bytes then enter the store, or \
         by the 64 digits of its hash when it is your own machine or its bytes are in the store. \
         An assignment counts in a tag that trusts the machine; praxis trust adds a machine to a \
         tag.",
    ),
    (
        "withdraw",
        "[--store DIR] [--key FILE] <assign action>...",
        "Ends the assignments that the named assign actions made, and prints the withdraw \
         action's id. Name an action by its id or by the first digits of the id that no other \
         action shares.",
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
         contested, contradiction, unsigned, ready, and leased. The second query above selects \
         the current claims that are not accepted, and the third selects the premises of px-3. \
         SPEC.md \
         gives the grammar under the heading The query.",
    ),
    (
        "work",
        "[--store DIR] [--key FILE] [--tag TAG] [QUERY]",
        "Runs one pass of work: it runs each machine that the tag trusts on each current claim \
         that is assigned to the machine, has no sign from the machine, and has every premise \
         accepted. It records each run's exit in a sign action signed with your key, and stops \
         when no such claim is left.\n\n\
         A machine reads the claim's context on its standard input and exits 0 when it proves the \
         claim and 1 when it does not; any other exit gives nothing to sign. praxis work prints a \
         line for each run on standard output, proved, not proved, or no sign, and prints \
         \"nothing to work\" when it ran no machine. What the machine wrote to its standard \
         error, the run's trace, goes to the standard error of praxis work, under a line that \
         names the run, so praxis work 2>traces keeps each trace in a file. A query narrows the \
         claims.\n\n\
         A machine that asks a person asks at the terminal that praxis work runs in. To prove the \
         claims assigned to your own machine, run praxis work in a terminal: your machine shows \
         each claim and takes yes or no.",
    ),
    (
        "diff",
        "[--store DIR] [--key FILE] [--tag TAG] [--with TAG] [--narrow QUERY] [<first action> \
         [<second action>]]",
        "Prints the claims that a second reading of the store makes worse than a first: a claim \
         no longer accepted, or newly in a contradiction, each with its cause and its \
         provenance. It exits 1 when a claim reads worse, and prints \"nothing made worse\" and \
         exits 0 when no claim does.\n\n  \
         praxis diff 4a8b30a4\n  \
         praxis diff --with what-if\n\n\
         With one action, the first reading is the store at that action and the second is the \
         store now. With two actions, the readings are the store at each. With --with, the \
         second reading also trusts that tag's machines and keys, as praxis diff --with what-if \
         does to read a what-if. With --narrow, the lines are those of the query's claims.",
    ),
    (
        "trust",
        "[--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...",
        "Adds machines and keys to a tag, and prints the tag.\n\n  \
         praxis trust ./sum\n\n\
         A tag is the machines and the keys whose signs you count. A sign counts when the tag \
         trusts both its machine and the key that signed it: a sign of exit 0 that counts is an \
         accept, and one of exit 1 is a reject. An assignment counts when the tag trusts its \
         machine. A tag is a file of yours outside every store, so another agent that reads the \
         same store can trust other machines and read the store otherwise.",
    ),
    (
        "distrust",
        "[--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...",
        "Removes machines and keys from a tag, and prints the tag. The signs of a machine \
         removed from a tag stay in the store but no longer count in that tag.",
    ),
    (
        "help",
        "[<command> | --roff]",
        "Prints the usage of every command, or one command's description. With --roff it prints \
         the manual page, which an install puts where man praxis finds it. The option --help \
         after any command prints the usage and writes nothing.",
    ),
];

pub const OPTIONS: [(&str, &str); 4] = [
    (
        "--store DIR",
        "The store is DIR/.praxis/, which the first command to use it makes. Without this \
         option the store is the nearest .praxis/ in or above the directory that the command runs \
         in, or ~/.praxis/ when no such folder exists. A command refuses a store whose tables \
         differ from those that this version of Praxis makes, such as a store made by an earlier \
         version: move that store's folder aside, and the next command makes a new store there.",
    ),
    (
        "--tag TAG",
        "The command reads with the machines and the keys of that tag, a file of \
         ~/.config/praxis/tags/. Without this option the tag is default. A tag with no file \
         trusts your key and your own machine.",
    ),
    (
        "--key FILE",
        "Praxis signs the command's actions with that key, and the command reads as the agent \
         that holds the key. FILE is a private key's file, or a public key's file whose private half \
         ssh-agent holds. Without this option the key is the one whose public file is the first \
         of id_mldsa44_ed25519.pub, id_ed25519.pub, id_ecdsa.pub, and id_rsa.pub in ~/.ssh.",
    ),
    (
        "--port PORT",
        "The command listens on that port of 127.0.0.1. Without this option the system picks a \
         free port, and the command prints the address.",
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
            "Praxis records claims, runs machines on them when you run praxis work, and computes \
             what follows. A claim is a statement, or premises that give a conclusion, or \
             premises that are not all true. A machine is any executable that exits 0 when it \
             proves a claim and 1 when it does not. A claim is accepted when a machine you trust \
             proved it under a key you trust, or when it follows from accepted claims. A claim \
             that is not accepted is work to do.\n\n\
             A store contains claims, the bytes of machines, and a log of signed actions, and \
             everything in a store enters through an action of its log. An action is added once \
             and never changed. Every reading of a store is computed from the log and from a tag, \
             the machines and the keys that the agent reading trusts.\n\n\
             The command init makes a store. The commands claim, revise, assign, and withdraw \
             write to the log. The command work \
             runs machines and records their exits in sign actions. The commands query, diff, and \
             tui read. The \
             commands trust and distrust change a tag. The command mcp serves a store to a \
             model's session.",
        ),
        format!(".SH COMMANDS\n{commands}"),
        format!(".SH OPTIONS\n{options}"),
        ".SH FILES\n".to_owned(),
        roff(
            ".praxis/praxis.db contains a store: its claims, its log of signed actions, and the \
             bytes of each machine it was given.\n\n\
             ~/.config/praxis/tags/ contains one file for each tag, with a line for each machine \
             and each key the tag trusts.\n\n\
             ~/.ssh contains the key that Praxis signs with. Praxis runs ssh-keygen to sign and \
             asks for no passphrase, so Praxis signs with a key that has a passphrase only while \
             ssh-agent holds the key: add the key with ssh-add.",
        ),
        ".SH EXIT STATUS\n".to_owned(),
        roff(
            "A command exits 0 when it did what it was asked, and 1 with a line on standard \
             error when it did not. The command diff also exits 1 when a claim reads worse.",
        ),
    ]
    .concat()
}
