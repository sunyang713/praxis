pub const COMMANDS: [(&str, &str, &str); 15] = [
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
         machines as they read in a named view, writes claims, runs your own machine and the \
         loop of work, and changes the trust, the claims set aside, and the goals of the named \
         view. Press ? to list the keyboard shortcuts, and q to quit.",
    ),
    (
        "mcp",
        "[--store DIR] [--key FILE]",
        "Serves a store to a model's session over the Model Context Protocol, on standard input \
         and standard output. Claude Code or Codex starts this command for a session.\n\n\
         The session has three tools. The tool query reads the store. The tool mutate writes a \
         claim, or changes the goals or the machine order of a named view. The tool trust asks \
         the person whether to change what a named view trusts and sets aside. No tool runs a \
         machine, so what a session writes through them accepts nothing.",
    ),
    (
        "wui",
        "[--store DIR]... [--view NAME|FILE]... [--key FILE] [--port PORT] [--page TARGET] [--site DIR]",
        "Serves a store to a web browser on this computer, and prints the address to open. With \
         --store more than once, it serves every store at the one port that --port names. The \
         top of each page has a menu of the stores, a row of the store's views, and one set of \
         controls that every view draws: the position in the log, the trust, the claims set \
         aside, the goals, the focus, and the search. A view is one page over a store. Every \
         store has the views list, sources, graph, board, breakdown, and levels. A store whose \
         statements a kit reads has one view more, first in its row and shown when the address \
         names no view: grid where the statements name cells, maps where they name forecasts, \
         text where they name parts and years, timeline where they name composers, and design \
         where they name the parts of a design. A page's address names each choice as an \
         argument, such as ?store=NAME&view=NAME&named=NAME, and a page whose address names none \
         shows the first store, in its first view, in the named view default. A store's \
         NAME is its folder's name, and two stores whose folders have one name are each named by \
         the shortest end of the path that tells them apart, such as work/notes. The named \
         view decides what is accepted, and the control of the trust lists the named views. A \
         store with a view of its own is read in that view's words in every view, and the link \
         raw words, which sets words=raw in the address, reads it in the words of this manual. \
         The position in the log is a slider from the first action to the last, a step back, a \
         step forward, and play, and the address names it as at=N: every view shows the store \
         as it was after action N, and play, a step, and the slider change the page in place, play at about 8 actions a second. A click on a claim puts the \
         focus on that claim and keeps the view: the pane at the right of the page shows \
         the claim in focus in full, with its state, the claims linked to it, its machines, and \
         its history, and the page's address names the claim as focus=NAME. A choice of another \
         view or named view keeps the focus, and a choice of another store drops \
         it. A page's address also changes the named view on that page alone: aside=px-2,px-9 \
         sets claims aside, restore= restores them, goal= adds goals, and ungoal= removes them, \
         and the controls then show view changed. The list lists the claims \
         without premises that the named view does not \
         set aside, counts the claims in each state, such as accepted and contested, and has a \
         search box that takes text or a query. Every claim has one place on the graph, set by its \
         premises and conclusions alone, so its place is the same in every named view and \
         whichever claim is in focus. The graph draws \
         each claim without premises as the card that the board draws and each claim with \
         premises as a small mark, and names the action of the position, the key that signed \
         it, and the claims it changed. A click on a claim there marks the claim with a line 2 \
         pixels wide and moves the graph to the claim at the zoom that you set, and no claim \
         moves. Clicking a count there highlights its claims on the graph. \
         Claims with premises among the same claims, such as a claim each way between two claims \
         and a NOT of both, are drawn as one mark until the pointer is over it. A source's page shows a source of prose beside its propositions, each with its \
         state, whether a machine proved that the source states it, and the NOTs it is a premise \
         of. The board shows the named view's goals, the count of the claims that the \
         goals need, the count of the work left, and the machine order, and sorts each claim \
         that is not accepted into one of the lanes not needed, work left, not proved, and set \
         aside. The breakdown lists each claim above the \
         premises of the claims that conclude it. The levels' page offers levels 1, 2, and 3 \
         and any level typed in, each with the count of the sets of exactly that many \
         claims with no premises that lack one of their claims, and shows the command of the \
         program level that writes the missing claims of the levels chosen; the page itself \
         writes nothing. With --page TARGET, such as --page '/?view=levels&named=default&level=2', it \
         serves no address: it prints the page at TARGET, and exits 1 when there is no such \
         page, no such store, or no such view of that store. With --site DIR, it serves no address: it writes \
         the pages of every store named to DIR as files that any web server \
         serves, one folder for each store, and in it only the views that apply to the store, and \
         replaces a DIR that an earlier run wrote. A store with a view of its own is written in \
         that view's words, and in the raw words in the folder raw of its folder. The written pages name \
         each store by its folder's name, have no search box and no levels, change no trust, and \
         step through the log on the graph and on the store's first view, which are written at each action. With \
         --view, a page whose address names no named view uses the one named: a NAME is a named \
         view, and a FILE, written with a /, is a file of the lines machine HASH, key ID, \
         aside ID, goal ID, and order HASH. One --view applies to every store, and one --view \
         for each --store gives each store its own view, the first --view to the first --store. \
         --site takes each view as a FILE alone, so the command names what the written pages \
         trust.\n\n  \
         praxis wui\n\n\
         Each count and each list of linked claims is a query, and the page shows the query \
         beside it. The control of the trust lists the machines and the keys that the store's actions name: \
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
         The third has no conclusion and is a NOT: px-1 and px-4 are not both true. Each premise \
         and each conclusion is a statement, and praxis claim refuses a claim with premises in \
         either place.\n\n\
         Writing a claim accepts nothing. A claim is accepted when a machine that the named \
         view trusts proves it under a key that the named view trusts, or when it \
         is the conclusion of an accepted claim whose premises are all accepted. The same \
         statement, premises, and conclusion are the same claim, so writing a claim already in \
         the store prints that claim's id. Put -- before a statement that begins \
         with -.\n\n\
         With no statement and no premise, praxis claim reads the statement from standard input, \
         so a statement may contain any bytes:\n\n  \
         praxis claim < statement.txt",
    ),
    (
        "run",
        "[--store DIR] [--key FILE] [--view NAME] <claim> [<machine file or hash>]",
        "Runs one machine on one claim, records an exit of 0 or 1 in a sign action signed with \
         your key, and prints the run's line: proved, not proved, or no sign.\n\n  \
         praxis run px-1\n  \
         praxis run px-1 ./sum\n\n\
         A machine is any executable. Name it by its file, or by the 64 digits of its hash when \
         it is your own machine or a machine of a machine order. With no machine named, the \
         machine is your own, which shows you the claim at the terminal and takes yes or no. \
         praxis run is the way to run a machine that is in no machine order, such as one that \
         makes a claim so. It exits 1 when the run leaves no sign: the machine exited 77, the \
         run failed, or your key has already signed an exit of the machine on the claim.\n\n\
         The machines that Praxis installs are files in libexec/praxis/ beside the bin/ folder \
         of praxis. One of them, smt-decides, asks no model: it proves a claim with premises \
         whose statements are SMT-LIB declarations and assertions by computing with z3, which \
         Praxis links into it, and exits 77 on any other claim.",
    ),
    (
        "goal",
        "[--store DIR] [--key FILE] [--view NAME] [--remove] <claim>...",
        "Adds claims to the goals of a named view, the claims that you want accepted, and \
         prints the named view's lines. With --remove it removes them.\n\n  \
         praxis goal px-3\n\n\
         The goals need each goal and, for each statement needed, every claim that concludes \
         the statement, with that claim's premises. praxis work runs machines on the needed \
         claims that are neither accepted nor set aside, and praxis query work-left lists them.",
    ),
    (
        "aside",
        "[--store DIR] [--key FILE] [--view NAME] [--remove] <claim>...",
        "Sets claims aside in a named view, and prints the named view's lines. With --remove it \
         restores them.\n\n  \
         praxis aside px-1\n\n\
         A claim set aside is not accepted in the named view, whatever machine proved it, and \
         neither is a statement whose every derivation depends on it. A correction is a new \
         claim and the setting aside of the old one. To read what setting a claim aside costs \
         before you do it, set the claim aside in a second named view and run praxis diff --with \
         that named view.",
    ),
    (
        "order",
        "[--key FILE] [--view NAME] [--remove] [<machine file or hash>...]",
        "Sets the machine order of a named view to the machines named, the most exact first, \
         and prints the named view's lines. praxis work runs the machines of the order on a \
         claim, in order, until one exits with a code other than 77, and that machine is the \
         claim's machine.\n\n  \
         praxis order ./sum\n\n\
         The command keeps the bytes of each machine under ~/.local/share/praxis/machines/, by \
         hash, where praxis work finds them. With no machine named it changes nothing, and with \
         --remove and no machine it empties the order. A named view with an empty order uses the \
         machines solver, git-entails, and entails of libexec/praxis/ beside the bin/ folder of \
         praxis. An exit of a machine in the order counts only once you trust the machine: \
         praxis trust adds it to the named view. Leave out of the order a machine that makes a \
         claim so.",
    ),
    (
        "query",
        "[--store DIR] [--key FILE] [--view NAME] <query>",
        "Prints the claims and the machines that a query selects, one to a line: a claim as its \
         number in the store, how it reads, and its statement.\n\n  \
         praxis query accepted\n  \
         praxis query '(minus * accepted)'\n  \
         praxis query '(image premise \"px-3\")'\n\n\
         A query is a name or an s-expression. The names are accepted, contested, \
         contradiction, aside, goals, needed, and work-left. The second query above selects \
         the claims that are not accepted, and the third selects the premises of px-3. \
         SPEC.md \
         states the grammar under the heading Queries.",
    ),
    (
        "work",
        "[--store DIR] [--key FILE] [--view NAME] [QUERY]",
        "Runs the loop of work: for each claim that the goals of the named view need and that \
         is neither accepted nor set aside, it runs the machines of the named view's machine \
         order on the claim, in order, until one exits with a code other than 77. It records an \
         exit of 0 or 1 in a sign action signed with your key, reads the store again, and stops \
         when no such claim is left. It skips a claim whose machine already has a sign that \
         counts or that your key signed.\n\n\
         A machine reads the claim's context on its standard input and exits 0 when it proves the \
         claim, 1 when it does not, and 77 when the claim is not of a form that it checks; any \
         other exit is a failed run and leaves nothing to sign. praxis work prints a \
         line for each run on standard output, proved, not proved, or no sign, a line for each \
         claim that no machine of the order checks, and \
         \"nothing to work\" when it ran no machine. What the machine wrote to its standard \
         error, the run's trace, goes to the standard error of praxis work, under a line that \
         names the run, so praxis work 2>traces keeps each trace in a file. A query narrows the \
         claims.\n\n\
         Set the goals with praxis goal and the machine order with praxis order. A machine that \
         asks a person asks at the terminal that praxis work runs in.",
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
        "Adds machines and keys to those that a named view trusts, and prints the named view's \
         lines.\n\n  \
         praxis trust ./sum\n\n\
         A named view is a file of yours that names four choices: the machines and the keys \
         that you trust, the claims that you set aside, your goals, and your machine order. A \
         sign counts in it when you trust both the machine that the sign names and the key that \
         signed it: a sign of exit 0 that counts is an accept, and one of exit 1 is a reject. A \
         named view is outside every store, so another agent that reads the same store can \
         trust other machines and read the store otherwise.",
    ),
    (
        "distrust",
        "[--key FILE] [--view NAME] <machine file, machine hash, key file, or key:ID>...",
        "Removes machines and keys from those that a named view trusts, and prints the named \
         view's lines. The signs of a machine removed from a named view stay in the store but no \
         longer count in that named view.",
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
        "The command reads with the choices of the named view NAME, a file of \
         ~/.config/praxis/views/: the machines and the keys that it trusts, the claims that it \
         sets aside, its goals, and its machine order. Without this option the named view is \
         default. A named view with no file trusts your key and your own machine.",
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
         connected socket, TCP or Unix, as tcpserver gives a server, the command answers that \
         one connection on that socket and exits, and binds no port and prints no address.",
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
            "Praxis records claims, runs machines on them when you run praxis work or praxis \
             run, and computes \
             which claims are accepted. A claim is a statement, or premises that imply a conclusion, or \
             premises that are not all true. A machine is any executable that exits 0 when it \
             proves a claim and 1 when it does not. A claim is accepted when a machine you trust \
             proved it under a key you trust, or when it is derived from accepted claims. A claim \
             that is not accepted is work to do.\n\n\
             A store contains claims and a log of signed actions, and \
             everything in a store enters through an action of its log. An action is added once \
             and never changed. An agent's view of a store is computed from the log and from \
             the agent's choices, which a named view names: the machines and the keys that the \
             agent trusts, and the claims that the agent sets aside.\n\n\
             The command init makes a store. The command claim writes a claim to the log. The \
             commands work and run \
             run machines and record their exits in sign actions. The commands query, diff, and \
             tui read. The \
             commands trust, distrust, aside, goal, and order change a named view. The command \
             mcp serves a store to a \
             model's session.",
        ),
        format!(".SH COMMANDS\n{commands}"),
        format!(".SH OPTIONS\n{options}"),
        ".SH FILES\n".to_owned(),
        roff(
            ".praxis/praxis.db contains a store: its claims and its log of signed actions.\n\n\
             ~/.config/praxis/views/ contains one file for each named view, with a line for each \
             machine and each key that it trusts, each claim that it sets aside, each goal, and \
             each machine of its machine order. A named view with no file there trusts your key \
             and your own machine, and the commands trust, distrust, aside, goal, and order write \
             the named view's file.\n\n\
             ~/.local/share/praxis/machines/ contains the bytes of each machine that praxis order \
             put in a machine order, each in a file named by the machine's hash.\n\n\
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
