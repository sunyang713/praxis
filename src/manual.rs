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
         machines as they read in a named view, and writes claims, revisions, and assignments. Press ? to \
         list the keyboard shortcuts, and q to quit.",
    ),
    (
        "mcp",
        "[--store DIR] [--key FILE]",
        "Serves a store to a model's session over the Model Context Protocol, on standard input \
         and standard output. Claude Code or Codex starts this command for a session.\n\n\
         The session has two tools. The tool query reads the store. The tool mutate writes a \
         claim, a revision of claims, or an assignment. Neither tool runs a machine or changes a \
         named view, so what a session writes through them accepts nothing.",
    ),
    (
        "wui",
        "[--store DIR]... [--view NAME|FILE] [--key FILE] [--port PORT] [--page TARGET] [--site DIR]",
        "Serves a store to a web browser on this computer, and prints the address to open. With \
         --store more than once, it serves every store at the one port that --port names. The \
         top of each page has a row of choices for the store, for the theme, for the rendering, \
         and for the named view: a click on one choice changes it and keeps the other three. A \
         page's address names each choice as an argument, such as \
         ?store=NAME&theme=NAME&view=NAME, and a page whose address names none shows the first \
         store, in the theme raw, in the named view default. A store's \
         NAME is its folder's name, and two stores whose folders have one name are each named by \
         the shortest end of the path that tells them apart, such as work/notes. The named \
         view decides what is accepted. The renderings are the list, the \
         sources, the graph, the board, the breakdown, and the levels, and every theme draws each \
         of them, so any store, theme, and rendering make a page. A click on a claim in a rendering puts the \
         focus on that claim and keeps the rendering: the pane at the right of the page shows \
         the claim in focus in full, with its state, the claims linked to it, its machines, and \
         its history, and the page's address names the claim as focus=NAME. A choice of another \
         rendering, theme, or named view keeps the focus, and a choice of another store drops \
         it. The claims' page lists the current claims without \
         premises, counts the claims in each state, such as accepted and contested, and has a \
         search box that takes text or a query. Every claim has one place on the map, set by its \
         premises and conclusions alone, so its place is the same in every named view and \
         whichever claim is in focus. The graph's page draws \
         the whole map, each claim without premises as the card that the work's page draws and each claim with premises as a small mark, after any number of the log's actions: a slider sets the number, each claim \
         appears at the action that wrote it, and the page names each action, the key that signed \
         it, and the claims it changed. A click on a claim there marks the claim with a line 2 \
         pixels wide and moves the view to the claim at the zoom that you set, and no claim \
         moves. Clicking a count there highlights its claims on the map. \
         Claims with premises among the same claims, such as a claim each way between two claims \
         and a NOT of both, are drawn as one mark until the pointer is over it. A source's page shows a source of prose beside its propositions, each with its \
         state, whether a machine proved that the source states it, and the NOTs it is a premise \
         of. The work's page sorts each claim that is not accepted by the state of its work: no \
         machine assigned, waiting on premises, ready to run, running under a lease, or run by \
         every assigned machine and proved by none. The breakdown lists each claim above the \
         premises of the claims that conclude it. The levels' page offers levels 1, 2, and 3 \
         and any level typed in, each with the count of the sets of exactly that many current \
         claims with no premises that lack one of their claims, and shows the command of the \
         program level that writes the missing claims of the levels chosen; the page itself \
         writes nothing. With --page TARGET, such as --page '/levels?view=default&level=2', it \
         serves no address: it prints the page at TARGET, of the store and in the theme that \
         TARGET names, and exits 1 when there is no such page, store, or theme. With --site DIR, it serves no address: it writes \
         the pages of every store named to DIR, in every theme, as files that any web server \
         serves, one folder for each store with a folder inside it for each theme but raw, and \
         replaces a DIR that an earlier run wrote. The written pages name \
         each store by its folder's name, and have no search box and no panel of trust. With \
         --view, a page whose address names no named view uses the one named: a NAME is a named \
         view, and a FILE, written with a /, is a file of the lines machine HASH and key ID. \
         --site takes its view as a FILE alone, so the command names what the written pages \
         trust. The themes are raw, which is the pages above, and tracker. In a theme, the pages \
         are the same renderings in the theme's words, and list the word of this manual that \
         each of the theme's words stands for. The theme tracker shows the store as a tracker: a ticket is a current claim \
         without premises; the list lists the tickets; the board sorts each ticket into one of the lanes Blocked, To do, In \
         progress, Failed, and Done; the breakdown lists each ticket above the tickets that it \
         depends on; the graph draws each ticket as the board's card under the tickets that it depends \
         on, at its place on the map, with a line from each of them and the same slider; and the pane at the right shows the ticket in focus with its assignees, what it depends on, what it is \
         needed for, its conflicts, and its history.\n\n  \
         praxis wui\n\n\
         Each count and each list of linked claims is a query, and the page shows the query \
         beside it. A panel lists the machines and the keys that the store's actions name: \
         unchecking one that the named view trusts, or checking one that it does not, shows the \
         claims that the change makes worse and better, each with its cause. The command writes \
         nothing to the store and changes no named view, and the page reloads when the store \
         changes. It answers only a request to 127.0.0.1 or localhost.",
    ),
    (
        "claim",
        "[--store DIR] [--key FILE] (<statement> | --premise <claim>... [--conclusion <claim>])",
        "Writes a claim and prints its id. A claim has one of three shapes:\n\n  \
         praxis claim \"The fleet has 10 nodes\"\n  \
         praxis claim --premise px-1 --premise px-2 --conclusion px-3\n  \
         praxis claim --premise px-1 --premise px-4\n\n\
         The first states those words. The second states that px-1 and px-2 together imply px-3. \
         The third has no conclusion and is a NOT: px-1 and px-4 are not both true.\n\n\
         Writing a claim accepts nothing. A claim is accepted when a machine assigned to it \
         proves it, and the named view has the machine and the key that signed the exit, or when it \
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
        "[--store DIR] [--key FILE] (<claim> | --machine <file>) --revises <claim or machine>...",
        "Writes one revise action and prints the revision's id: a claim of the store that \
         revises the claims named, or a machine that revises the machines named. Write the \
         revision with praxis claim first, which prints its id, and name the revision by that id \
         or by its number:\n\n  \
         praxis claim \"The fleet has 12 nodes\"\n  \
         praxis revise px-2 --revises px-1\n  \
         praxis revise --machine ./sum --revises 7778955c\n\n\
         An accepted claim stays current until its revision is accepted, but a claim that is not \
         accepted reads revised at once. Each assignment of a revised claim applies to its \
         revision, so the machines that ran on the earlier claim are to run on the new one.\n\n\
         The command writes no other action. A claim that names a revised claim, as a premise \
         or as its conclusion, keeps naming it and is no longer derived through it, until an agent \
         writes the claim's propagated revision, a new claim with the revision in that place, and \
         then revises the claim with it:\n\n  \
         praxis claim --premise px-10 --premise px-2 --conclusion px-4\n  \
         praxis revise px-11 --revises px-5\n\n\
         The programs propagate-claim and propagate-revise, in libexec/praxis/ beside the bin/ \
         folder of praxis, write those claims and those revise actions for every revision in the \
         store.\n\n\
         A claim revises only claims, each named by its number or its id, and the revision is a \
         claim already in the store. With --machine, the \
         file's bytes are a machine, and the revision carries forward the assignments of each \
         machine named. A \
         machine revises only machines that an assignment, a sign, or a revision of the store \
         already names; name each by its hash or by the first digits of the hash that no other \
         such machine shares. Each of your named views that has both a revised machine and your \
         key then has the new machine too.",
    ),
    (
        "assign",
        "[--store DIR] [--key FILE] <claim> [<machine file or hash>]",
        "Writes an assignment and prints the assign action's id. An assignment asks that a \
         machine run on a claim and on each revision of the claim, until a withdraw action ends \
         the assignment.\n\n  \
         praxis assign px-1 ./sum\n  \
         praxis assign px-1\n\n\
         A machine is any executable. Name it by its file, whose bytes then enter the store, or \
         by the 64 digits of its hash when its bytes are in the store. With no machine named, \
         the assignment is to your own machine, which asks you whether the claim is true. \
         An assignment counts in a named view that has the machine; praxis trust adds a machine \
         to a named view.",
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
        "[--store DIR] [--key FILE] [--view NAME] <query>",
        "Prints the claims and the machines that a query selects, one to a line: a claim as its \
         number in the store, how it reads, and its statement.\n\n  \
         praxis query accepted\n  \
         praxis query '(minus current accepted)'\n  \
         praxis query '(image premise \"px-3\")'\n\n\
         A query is a name or an s-expression. The names are revised, current, accepted, \
         contested, contradiction, unsigned, ready, and leased. The second query above selects \
         the current claims that are not accepted, and the third selects the premises of px-3. \
         SPEC.md \
         states the grammar under the heading The query.",
    ),
    (
        "work",
        "[--store DIR] [--key FILE] [--view NAME] [QUERY]",
        "Runs one pass of work: it runs each machine of the named view on each current claim \
         that is assigned to the machine, has no sign from the machine, and has every premise \
         accepted. It records each run's exit in a sign action signed with your key, and stops \
         when no such claim is left.\n\n\
         A machine reads the claim's context on its standard input and exits 0 when it proves the \
         claim and 1 when it does not; any other exit leaves nothing to sign. praxis work prints a \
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
        "[--store DIR] [--key FILE] [--view NAME] [--with NAME] [--narrow QUERY] [<first action> \
         [<second action>]]",
        "Prints the claims that a second view of the store makes worse than a first: a claim \
         no longer accepted, or newly in a contradiction, each with its cause and its \
         provenance. It exits 1 when a claim reads worse, and prints \"nothing made worse\" and \
         exits 0 when no claim does.\n\n  \
         praxis diff 4a8b30a4\n  \
         praxis diff --with what-if\n\n\
         With one action, the first view is of the store at that action and the second is of \
         the store now. With two actions, the views are of the store at each. With --with, the \
         second view also has the machines and the keys of that named view, as praxis diff \
         --with what-if does to read a what-if. With --narrow, the lines are those of the query's claims.",
    ),
    (
        "trust",
        "[--key FILE] [--view NAME] <machine file, machine hash, key file, or key:ID>...",
        "Adds machines and keys to a named view, and prints the named view's machines and \
         keys.\n\n  \
         praxis trust ./sum\n\n\
         A named view is a name for a set of machines and keys that you trust. A sign counts in \
         it when the set has both the machine that the sign names and the key that signed it: a \
         sign of exit 0 that counts is an accept, and one of exit 1 is a reject. An assignment \
         counts when the set has its machine. A named view is a file of yours outside every \
         store, so another agent that reads the same store can trust other machines and read \
         the store otherwise.",
    ),
    (
        "distrust",
        "[--key FILE] [--view NAME] <machine file, machine hash, key file, or key:ID>...",
        "Removes machines and keys from a named view, and prints the named view's machines and \
         keys. The signs of a machine removed from a named view stay in the store but no longer \
         count in that named view.",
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
        "--view NAME",
        "The command reads with the machines and the keys of the named view NAME, a file of \
         ~/.config/praxis/views/. Without this option the named view is default. A named view \
         with no file has your key and your own machine.",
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
         free port, and the command prints the address. When the command's standard input is a \
         listening socket, TCP or Unix, as inetd gives a server in its wait mode, the command \
         serves on that socket in place of a port of its own, and prints that socket's address.",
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
             which claims are accepted. A claim is a statement, or premises that imply a conclusion, or \
             premises that are not all true. A machine is any executable that exits 0 when it \
             proves a claim and 1 when it does not. A claim is accepted when a machine you trust \
             proved it under a key you trust, or when it is derived from accepted claims. A claim\
             that is not accepted is work to do.\n\n\
             A store contains claims, the bytes of machines, and a log of signed actions, and \
             everything in a store enters through an action of its log. An action is added once \
             and never changed. An agent's view of a store is computed from the log and from \
             the machines and the keys that the agent trusts, which a named view names.\n\n\
             The command init makes a store. The commands claim, revise, assign, and withdraw \
             write to the log. The command work \
             runs machines and records their exits in sign actions. The commands query, diff, and \
             tui read. The \
             commands trust and distrust change a named view. The command mcp serves a store to a \
             model's session.",
        ),
        format!(".SH COMMANDS\n{commands}"),
        format!(".SH OPTIONS\n{options}"),
        ".SH FILES\n".to_owned(),
        roff(
            ".praxis/praxis.db contains a store: its claims, its log of signed actions, and the \
             bytes of each machine written to it.\n\n\
             ~/.config/praxis/views/ contains one file for each named view, with a line for each \
             machine and each key that it names. A named view with no file there has your key and \
             your own machine, and praxis trust and praxis distrust write the named view's \
             file.\n\n\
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
