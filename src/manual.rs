pub const COMMANDS: [(&str, &str, &str); 21] = [
    (
        "init",
        "[--store DIR]",
        "Makes a store, the folder .praxis/, in the directory that the command runs in, or in DIR \
         with --store, and prints the store's folder. Each command run in that directory or in a \
         directory below it then opens that store. Every other command but praxis mcp and \
         praxis view mcp needs a store: where neither the directory that it runs in nor a \
         directory above it has one, the command writes nothing, prints a line that says so \
         and names praxis init, and exits 1. praxis mcp and praxis view mcp start there, and \
         each of their tools but init answers with that line.\n\n  \
         mkdir ~/trial && cd ~/trial && praxis init\n\n\
         In a directory that already has a store, praxis init changes nothing and says so.",
    ),
    (
        "key",
        "[--store DIR] [--public] <name>",
        "Makes a pair of a key and its private key, writes the private key to the file \
         .praxis/keys/<name> of the nearest store in or above the directory that the command \
         runs in, or of the store in DIR with --store, and prints the key as 64 hexadecimal \
         digits. A key is a public key of \
         SLH-DSA-SHA2-128s, the signature scheme of FIPS 205.\n\n  \
         praxis key me\n  \
         praxis key --public me\n\n\
         The file contains the 64 bytes of the private key and has no passphrase, and only its \
         owner can read it. A name is a lowercase letter, then lowercase letters, digits, and -. \
         Under a name whose file exists, praxis key makes no key, changes nothing, and exits 1. \
         With --public, it makes no key and prints the key of the private key of that name, \
         which the private key contains. In a directory with \
         no store in or above it, it exits 1, so make a store first with praxis init. A folder \
         under version control that includes .praxis/keys/ publishes the private keys.",
    ),
    (
        "tui",
        "[--store DIR] [--key NAME]",
        "Opens the terminal interface on a store. The interface shows the store's claims and \
         keys as they read in a named view, writes claims and signs your judgement of a claim \
         with the private key that --key names, runs the loop of work, and changes the trust, \
         the claims set aside, and the goals of the named view. Press ? to list the keyboard \
         shortcuts, and q to quit. Started with --key in a store whose named view default has \
         no file, it makes that file with the key of NAME trusted.",
    ),
    (
        "mcp",
        "[--store DIR] [--key NAME]",
        "Serves a store to a model's session over the Model Context Protocol, on standard input \
         and standard output. Claude Code or Codex starts this command for a session.\n\n\
         The session has one tool for each command of the top level, init, key, claim, sign, \
         query, log, context, diff, work, and verify, and no other tool. A tool has its \
         command's \
         name, and a tool's description is the description of its command here. The commands \
         under view are the tools of a second interface, which praxis view mcp starts.\n\n\
         A tool's arguments are its command's arguments and options under the same names, \
         without the dashes and the brackets, and with the same meaning. An option that takes \
         a value, such as --view NAME, is a string under the option's name, view. An option or \
         an argument that the command takes more than once, such as --premise and the queries \
         of work, is a list of strings. --public and --full are true or false, and the \
         --limit of work is \
         a whole number under limit. The exit of sign is the \
         string exit, and the two actions of diff are first_action and second_action. A tool \
         reads the DIR of its --store from the directory that praxis mcp started in. A tool's \
         answer is what its command prints on standard output, and a command's refusal is the \
         tool's error, with the line that the command prints on standard error. A tool reads \
         no standard input.\n\n\
         A tool takes no key. Each write of the session is signed with the private key that \
         --key names when praxis mcp starts, and without it a tool that writes to the log \
         answers with a refusal.\n\n\
         The command starts in any directory and keeps nothing from its start but its \
         arguments. At each call of a tool it looks for the store, and reads the private key \
         then. Where it finds no store, each tool but init answers with the line that names \
         praxis init, and the command keeps running. Where the store's folder has no private \
         key of the name NAME, a tool that reads works, and a tool that writes to the log \
         answers with a line that names the key's file and praxis key NAME. At a call that \
         finds the store and the private key, where the named view default has no file, the \
         command makes that file with the key of NAME trusted.",
    ),
    (
        "wui",
        "[--store DIR]... [--view NAME]... [--port PORT] [--site DIR] \
         [--scene ADDRESS [--from ADDRESS] [--probe CHANGE] [--room WIDTHxHEIGHT]] [--measure]",
        "Serves a store to a web browser on this computer, and prints the address to open. With \
         --store more than once, it serves every store at the one port that --port names. The \
         page is one application, which computes every view in the browser from the store's log \
         and the view's file, with the functions of the core compiled to WebAssembly. The \
         command serves the application's files, the list of the stores, each store's log as one \
         stream of its claims and actions, each store's view file, and a stream of the entries \
         added after, which the page applies as they arrive. The application verifies no \
         signature: the store that served the log checked each one when it took the action in. \
         The whole state of the page is the query of its address, such as \
         ?store=NAME&at=24&focus=px-7&hood=1. store names the store by its folder's name. view \
         names the store's own view. at names the position in the log, and without it the page \
         shows the end of the log and follows it. Without order, the page reads the actions in \
         the log's order, the order in which the store took them in, and order=derivation reads \
         them in the order of derivation, each premise \
         before the claims that rest on it and each conclusion directly before the first claim \
         that concludes it, so each position is a state that a log can have. add and drop \
         change the keys trusted, as key:KEY. aside and restore \
         change the claims set aside. goal and ungoal change the goals. focus names the claim in \
         focus. q holds a query. hood=1 lifts the hood. text names the step of the words that a drawing \
         draws inside its canvas, small, large, or largest, and without it the step is \
         medium. legend=0 folds the legend \
         of a drawing away. A change of the trust, of the claims set \
         aside, or of the goals in the address writes no file. The controls \
         are the same for every store and every view: a dropdown of the stores, a search box \
         that takes text or a query, a row of the keys, each by the name that \
         the view's file gives it and what it signed in the store, with the trust of each, \
         a row of the claims set aside, a row of the goals, and at the bottom a timeline with \
         one tick for each action, a square for the action that wrote a claim, \
         a disc for any other sign of exit 0, and a cross for a sign of exit 1. \
         Dragging along the timeline redraws the page at each \
         position, and play, a step, and the arrow keys move along it. A query in the search \
         box marks each position at which its answer is not empty, and lists its answer. A \
         click on a claim puts the focus on it, and a pane over the right side of the view \
         says, in the store's \
         words, why the claim is accepted or is not: the keys that signed exit 0 on it, \
         by their names, or the premises that it follows from, what rests on it, and the action \
         at which it became accepted. The pane's button close closes the pane. A view's \
         drawing fills the window beside the view's text, and a drag off its marks, the wheel, \
         or two fingers on a trackpad moves it, a pinch on a trackpad or the wheel with the key \
         Control zooms it, and a double click off its marks \
         returns it to the whole. A row of buttons at the top left of a drawing fits the whole \
         drawing again, sets its scale to 1, and chooses the step of the text, which sets the \
         size of the words that the drawing draws inside its canvas and leaves the drawing's \
         marks, its scale, and every text outside the canvas as they are; the browser's zoom \
         sets the size of the text outside the canvas. A panel at the top right holds the drawing's legend. \
         Every store has the hood: the graph of \
         its claims, their premises and conclusions, and their sign actions, in the words of \
         SPEC. A store opens on a page that reads its statements, where the application has \
         one, or else on the argument, which draws the proof tree of each goal, where its \
         named view has a goal, or else on the hood, and lifting the hood keeps the position, \
         the focus, the trust, and the claims \
         set aside. With --view NAME, the page reads with the named view NAME, a file in \
         .praxis/views/ in the store's folder, of the lines trust KEY, to KEY ID, aside ID, goal ID, \
         assign KEY QUERY, machine KEY HASH, and name KEY NAME. One --view applies \
         to every store, and one --view for each --store \
         gives each store its own view, the first --view to the first --store. With --site DIR, \
         it serves no address: it writes to DIR the application, the list of the stores, and \
         for each store one file of its log and one file of its view, NAME.log and NAME.view, \
         all at the top level of DIR, as files that any web server serves, and replaces a DIR \
         that an earlier run wrote. With --scene ADDRESS, it serves no address: it prints as \
         text the scene that the application draws at that address, with --from ADDRESS also \
         the marks of the change from that address, and with --probe CHANGE, such as --probe \
         'aside px-3' or --probe 'trust KEY', the marks that the change would cause. \
         With --room WIDTHxHEIGHT beside --scene, such as --room 1000x580, it also prints the \
         camera at which the stage of that scene opens at that many CSS pixels. \
         With --measure, it prints for each store the longest time that a scene takes at any \
         position.\n\n  \
         praxis wui\n\n\
         The command writes nothing to the store and changes no named view. It answers only a \
         request to 127.0.0.1 or localhost.",
    ),
    (
        "claim",
        "[--store DIR] --key NAME (<statement> | --premise <claim>... [--conclusion <claim>])",
        "Writes a claim by signing exit 0 on it with the private key NAME, and prints the \
         claim's id. A claim has one of three shapes:\n\n  \
         praxis claim --key me \"The fleet has 10 nodes\"\n  \
         praxis claim --key me --premise px-1 --premise px-2 --conclusion px-3\n  \
         praxis claim --key me --premise px-1 --premise px-4\n\n\
         The first states those words. The second states that px-1 and px-2 together imply px-3. \
         The third has no conclusion and is a NOT: px-1 and px-4 are not both true. Each premise \
         and each conclusion is a statement, and praxis claim refuses a claim with premises in \
         either place.\n\n\
         Writing a claim accepts it only in a named view that trusts your key. In any other \
         named view, a claim is accepted when a key that the named view trusts signs exit 0 \
         on it, or when it is the conclusion of an accepted claim whose premises are all \
         accepted. The same statement, premises, and conclusion are the same claim, so writing \
         a claim that your key has written prints that claim's id and adds no action. Without \
         --key the command writes nothing and exits 1. Put -- before a statement that begins \
         with -.\n\n\
         With no statement and no premise, praxis claim reads the statement from standard input, \
         so a statement may contain any bytes:\n\n  \
         praxis claim --key me < statement.txt\n\n\
         The tool claim of praxis mcp takes no key and reads no standard input: the private \
         key that praxis mcp --key named signs the claim, and the statement is the tool's \
         argument.",
    ),
    (
        "context",
        "[--store DIR] [--view NAME] <claim>",
        "Prints the claim's context, the bytes that a machine reads on its standard input when it \
         runs on the claim, and nothing else.\n\n  \
         praxis context px-1\n  \
         praxis context px-1 | ./sum\n\n\
         The context of a statement is the word statement, a space, the statement's length in \
         bytes in decimal, a newline, and the statement's bytes. The context of a claim with \
         premises is such a record under the word premise for each premise, in ascending order \
         of the premises' ids, and then one under the word conclusion for the conclusion, if \
         the claim has one. The context omits every id. praxis context writes nothing to the \
         store or to a named view.",
    ),
    (
        "sign",
        "[--store DIR] --key NAME [--view NAME] <claim> <0|1>",
        "Writes an action signed with the private key NAME, which states an exit on a claim: \
         0 for proved, and 1 for not proved. It \
         prints the action's id and runs no machine.\n\n  \
         praxis sign --key me px-1 0\n\n\
         The sign states your own judgement of the claim: exit 0 that the claim is true, and \
         exit 1 that it is not proved. The store refuses any other exit, and a second sign of \
         your key on one claim. A sign counts in a named view that trusts its key, within the \
         key's limit where the named view sets one: a sign of \
         exit 0 that counts is an accept, and one of exit 1 a reject. Without --key the \
         command writes nothing and exits 1. praxis work runs a machine and signs its exit \
         with the machine's own key.\n\n\
         The tool sign of praxis mcp takes no key: the private key that praxis mcp --key \
         named signs the action.",
    ),
    (
        "query",
        "[--store DIR] [--view NAME] <query>",
        "Prints the claims and the keys that a query selects, one to a line: a claim as its \
         number in the store, how it reads, and its statement.\n\n  \
         praxis query accepted\n  \
         praxis query px-3\n  \
         praxis query '(minus * accepted)'\n  \
         praxis query '(image premise px-3)'\n\n\
         A query is a claim's number or id, a name, or an s-expression. The names of sets are \
         accepted, contested, contradiction, aside, goals, needed, and work-left, and the names \
         of relations are premise, conclusion, accept, and reject, and the named relations \
         of the kits, such as declares, uses, and reading of the logic kit. The second query \
         above selects px-3, the third the claims that are not accepted, and the fourth the \
         premises of px-3. work-left selects the needed claims that the named view does not \
         set aside and on which an assigned machine whose query selects the claim still has \
         to run. SPEC.md states the \
         grammar under the heading Queries.",
    ),
    (
        "log",
        "[--store DIR] [--full]",
        "Prints the claims of a store and then the actions of its log, as text. The command \
         reads the store alone: it reads no named view and takes no key, so two runs on one \
         store print the same bytes.\n\n  \
         praxis log\n  \
         praxis log --full\n\n\
         The first line is the word claims. Each claim of the store follows on a line of its \
         own, in the order of the claims' numbers: the claim's number and its statement, as \
         praxis query prints the two. A claim with premises is its premises, the arrow that \
         praxis query prints, and its conclusion, and a NOT is its premises and the words no \
         conclusion. A line with the word log follows, and then each action on a line of its \
         own, in the order of the log: the action's id, its key, its exit, the number of the \
         claim that it is on, and the id of each action that its from names. The command \
         prints no signature.\n\n\
         The command prints an id or a key as its first eight hexadecimal digits, or as more \
         digits where eight do not tell it apart from every other id and key of the store. \
         With --full, it prints every id and every key whole, and names each claim by its id \
         in place of its number, in the list of claims and on each action's line. The command \
         refuses --view and --key, and writes nothing to the store or to a named view.",
    ),
    (
        "work",
        "[--store DIR] [--view NAME] [--limit SECONDS] [<query>... | -]",
        "Runs the assigned machines of the named view on claims, and signs each exit with the \
         private key of the machine that ran. Each argument is a query, and the claims worked \
         are the answers of all of them together; with no query, they are the claims that the \
         goals of the named view need. Each assigned machine runs on the claims worked that \
         its own query selects, the query of its assign line. In a named view with no \
         assigned machine praxis work \
         runs nothing and prints nothing.\n\n  \
         praxis work\n  \
         praxis work px-1\n  \
         praxis work --limit 60\n\n\
         For each claim worked that the named view does not set aside, and each assigned \
         machine whose query selects the claim and whose key has no sign on it, praxis work \
         runs the machine on the \
         claim. It records the exit code 0 in a sign of exit 0, and any other exit code in a \
         sign of exit 1. The time limit of each run is 90 minutes, or the count of seconds \
         that --limit gives. A run that a signal or the time limit ended is a \
         failed run, which records \
         nothing, and praxis work does not run it again. It then reads the store again, and \
         ends when no run is left. A claim that is accepted is still worked, so each machine \
         runs on it once, and praxis work run again at once runs no machine. The line of a \
         run whose sign does not count in the named view, which does not trust the machine's \
         key, says so.\n\n\
         A machine reads the claim's context on its standard input and exits 0 when it proves \
         the claim, and with any other code when it does not. \
         praxis work prints a line for each run on standard output, proved, not proved, \
         or no sign, and \"nothing to work\" when no run of its machines is left. \
         What the machine \
         wrote to its standard error, the run's trace, goes to the standard error of praxis \
         work, under a line that names the run, so praxis work 2>traces keeps each trace in a \
         file. praxis work holds the lease on the claim and the machine while the machine \
         runs.\n\n\
         Each run executes the machine's program in .praxis/machines/ in the store's folder, \
         after checking that its bytes have the hash that the machine's line gives, and signs \
         with the private key in .praxis/keys/ under that hash. praxis work refuses to run \
         when the store's folder lacks an assigned machine's program or private key, and \
         names what is missing.\n\n\
         The argument - stands for a statement that praxis work reads from standard input: \
         the claims worked include that statement's claim. A claim that the store lacks enters \
         the store with the first sign of a run's exit, and stays out of the store when no run \
         records an exit. Git's hook writes a commit so, with no key of its own.\n\n  \
         praxis work - < statement.txt\n\n\
         The tool work of praxis mcp reads no standard input, so it refuses the argument -, \
         and its answer has each run's trace under the run's line.\n\n\
         Add a machine with praxis view machine, assign it with praxis view assign, and set \
         the goals with praxis view goal. The \
         machines that Praxis installs are files in libexec/praxis/ beside the bin/ folder of \
         praxis, the folder that praxis help --machines prints. One of them, smt-decides, asks \
         no model: it proves a claim with premises whose statements are SMT-LIB declarations \
         and assertions by computing with z3, which Praxis links into it, and exits 1 on any \
         other claim.",
    ),
    (
        "diff",
        "[--store DIR] [--view NAME] [--with NAME] [--narrow QUERY] [<first action> \
         [<second action>]]",
        "Prints the claims that a second view of the store makes worse than a first: a claim \
         no longer accepted, or newly in a contradiction, each with its cause and its \
         provenance. It exits 1 when a claim reads worse, and prints \"nothing made worse\" and \
         exits 0 when no claim does.\n\n  \
         praxis diff 4a8b30a4\n  \
         praxis diff --with other\n\n\
         With one action, the first view is of the store at that action and the second is of \
         the store now. With two actions, the views are of the store at each. With --with, the \
         second view also has the keys and the claims set aside of that named view. With \
         --narrow, the lines are those of the query's claims.",
    ),
    (
        "verify",
        "[--store DIR]",
        "Checks a whole store by the rules that decide whether an action may enter one, from \
         the log's first action to its last: each claim's id, and each action's id, signature, \
         and from. It prints one line that counts the claims and the actions that it checked, \
         and exits 0.\n\n  \
         praxis verify\n\n\
         When a claim or an action breaks a rule, the command prints on standard error the \
         first one that does, by its id, with the rule, and exits 1. Praxis checks an action \
         by these rules when the action enters the store, so a broken rule shows that \
         another program changed .praxis/praxis.db. The rule of one sign for each key and \
         claim governs a write to one store, and the command does not apply it: a merged \
         store keeps two signs of one key on one claim, so a store that contains two follows \
         the rules. The command takes no key, signs nothing, \
         and writes nothing to the store.",
    ),
    (
        "view trust",
        "[--store DIR] [--view NAME] [--to ACTION]... [--remove] <key>...",
        "Adds keys to those that a named view trusts, and prints the named view's lines. Name \
         a key in one of three forms: the 64 hexadecimal digits that praxis key prints, the \
         name of a key that praxis key made in the store's folder, or the path of a machine's \
         program, for which the command takes the machine's key as praxis view machine makes \
         it. The command writes the 64 digits to the named view's file. It refuses a word \
         that is none of the three forms, and a word that is both the name of a key and the \
         path of a file. With --remove it removes the keys \
         with their limits, and the signs of a key removed from a named view stay in the \
         store but no longer count in that named view.\n\n  \
         praxis view trust me\n  \
         praxis view trust ./sum\n  \
         praxis view trust --to 4a8b30a4 KEY\n  \
         praxis view trust --remove KEY\n\n\
         With --to, given once for each action, it limits each key to a past state of the \
         log: it writes the key's trust line and one line to KEY ID for each action, in \
         place of the limit that the file had for the key. Name an action by its id, which \
         praxis sign prints, or by the first digits of its id that no other action of the \
         store begins with. A sign of a limited key counts only when it is one of the named \
         actions or when a named action lists it in its from, directly or through other \
         actions, and a named action that the store lacks puts no sign within the limit. \
         Limit a key that is no longer good, such as a key whose private key was copied: its \
         signs within the limit count as before, and its later signs do not. Without --to, \
         the command trusts each key with no limit and removes the limit that the file had \
         for it, so every sign of the key counts. The command refuses --to beside \
         --remove.\n\n\
         A named view is a file of yours that names four choices: the keys that you trust, \
         the claims that you set aside, your goals, and your assigned machines. A sign counts \
         in it when you trust the key that signed it and the sign is within the key's limit, \
         where you set one: a sign of exit 0 that counts is an \
         accept, and one of exit 1 a reject. No action records a \
         named view, so another agent that reads the same store can trust other keys and read \
         the store otherwise.\n\n\
         The tool trust of praxis view mcp asks you through the client before it changes the \
         named view: the question names each key, and says when the change removes the limit \
         of a key. Where the client cannot ask, the tool changes nothing and answers with \
         this command for you to run.",
    ),
    (
        "view aside",
        "[--store DIR] [--view NAME] [--remove] <claim>...",
        "Sets claims aside in a named view, and prints the named view's lines. With --remove it \
         restores them.\n\n  \
         praxis view aside px-1\n\n\
         A claim set aside is not accepted in the named view, whatever key signed exit 0 on it, and \
         neither is a statement whose every derivation depends on it. A correction is a new \
         claim and the setting aside of the old one. To read what setting a claim aside costs \
         before you do it, set the claim aside in a second named view and run praxis diff --with \
         that named view.\n\n\
         The tool aside of praxis view mcp asks you through the client before it changes the \
         named view. Where the client cannot ask, the tool changes nothing and answers with \
         this command for you to run.",
    ),
    (
        "view goal",
        "[--store DIR] [--view NAME] [--remove] <claim>...",
        "Adds claims to the goals of a named view, the claims that you want accepted, and \
         prints the named view's lines. With --remove it removes them.\n\n  \
         praxis view goal px-3\n\n\
         The goals need each goal, for each statement needed, every claim that concludes \
         the statement, with that claim's premises, and every NOT whose premises are all \
         needed, whichever key wrote the NOT. praxis work runs each assigned machine on \
         the needed claims that its query selects and that are not set aside, and praxis \
         query work-left lists the needed \
         claims on which an assigned machine still has to run.",
    ),
    (
        "view assign",
        "[--store DIR] [--view NAME] (<key> <query> | --remove <key>...)",
        "Assigns a machine of a named view the claims that a query selects, and prints the \
         named view's lines. praxis work runs an assigned machine on each claim that the \
         goals need and that the machine's query selects. With --remove it takes keys and no \
         query, and removes each machine from the assigned machines.\n\n  \
         praxis view assign KEY '(image (converse premise) *)'\n  \
         praxis view assign KEY '*'\n  \
         praxis view assign ./sum '*'\n  \
         praxis view assign --remove KEY\n\n\
         Name a machine by the path of its program, or by the key that its machine line \
         gives, the line that praxis view machine writes: the command takes a key in each \
         form that praxis view trust takes, and --remove takes the same forms. The command \
         refuses a key with no machine line in the named view. \
         It writes the line assign KEY QUERY in the named view's file, and a second run for \
         the same key replaces the key's query. The first query above selects the claims \
         with premises, and the query * selects every claim. SPEC.md states the grammar of a \
         query under the heading Queries.\n\n\
         Assign a machine the claims of a form that it checks. A machine that runs on a claim \
         of another form does not prove the claim, and its sign of exit 1 contests the claim \
         where another machine proves it. Two assigned machines \
         whose keys the named view trusts and that exit 0 and 1 on one claim leave it \
         contested. A named view with no assigned machine has no work left, and praxis work \
         runs nothing in it. Assigning a machine does not trust its key: an exit of an \
         assigned machine counts only once praxis view trust adds the machine's key to the \
         named view.",
    ),
    (
        "view machine",
        "[--store DIR] [--view NAME] <program>",
        "Adds a machine of your own to a named view, and prints the named view's lines. A \
         machine is a program together with the key that signs the exits of its runs.\n\n  \
         praxis view machine ./sum\n\n\
         The command copies the program's bytes to .praxis/machines/ in the store's folder, \
         in a read-only file named by the SHA-256 of the bytes, the program's hash. When \
         .praxis/keys/ in the store's folder has no private key under that hash, the command \
         makes a pair there, and it writes the line machine KEY HASH with the pair's key. The \
         command takes no key: the private key is random, and a program with a changed byte \
         has another hash, so it is another machine with another key. Assign the machine with \
         praxis view assign ./sum QUERY, and trust its key with praxis view trust ./sum: each \
         takes the program's path in the place of the machine's key. The command \
         refuses a program that it cannot read, names the file, and changes nothing.",
    ),
    (
        "view name",
        "[--store DIR] [--view NAME] <key> <name>",
        "Gives a key a name in a named view, and prints the named view's lines. A name is \
         your word for a key, a noun phrase on one line, and an interface shows it in place \
         of the key.\n\n  \
         praxis view name KEY 'the forecaster'\n  \
         praxis view name ./sum 'the adding machine'\n\n\
         The command takes a key in each form that praxis view trust takes, and writes the \
         line name KEY NAME in the named view's file. A key has one name in a named view: a \
         second run for the same key replaces the key's name. The command names a key \
         whether the named view trusts the key or not, and praxis view trust --remove \
         leaves a key's name in the file. No view reads a name, so a name changes nothing \
         that is accepted. The command refuses a name that the named view's file cannot \
         state on one line after the key, such as an empty name or a name of two \
         lines.\n\n\
         The tool name of praxis view mcp takes the key and the name as the strings key and \
         name, and asks you through the client before it changes the named view. Where the \
         client cannot ask, the tool changes nothing and answers with this command for you \
         to run.",
    ),
    (
        "view mcp",
        "[--store DIR]",
        "Serves the named views of a store to a model's session over the Model Context \
         Protocol, on standard input and standard output. Claude Code or Codex starts this \
         command for a session.\n\n\
         The session has one tool for each command under view, trust, aside, goal, assign, \
         machine, and name, and no other tool. A tool has the word of its command that follows \
         view, and a tool's description is the description of its command here. The commands \
         of the top level are the tools of a second interface, which praxis mcp starts.\n\n\
         A tool's arguments are its command's arguments and options under the same names, \
         without the dashes and the brackets, and with the same meaning. An option that takes \
         a value, such as --view NAME, is a string under the option's name, view. An option or \
         an argument that the command takes more than once, such as --to, <key>..., and \
         <claim>..., is a list of strings. --remove is true or false, the query of assign \
         is the string query, and the key and the name of name are the strings key and \
         name. A tool reads the DIR of \
         its --store from the directory that praxis view mcp started in. A tool's answer is \
         what its command prints on standard output, and a command's refusal is the tool's \
         error, with the line that the command prints on standard error. A tool reads no \
         standard input.\n\n\
         The command takes no --key, because no command under view signs, and no tool of it \
         writes to the log. The tools trust, aside, and name ask the person through the \
         client before they change what a named view trusts, sets aside, and names, and \
         change it only when the person accepts. Where the client cannot ask, they change \
         nothing and answer with \
         the command for the person to run.\n\n\
         The command starts in any directory and keeps nothing from its start but its \
         arguments. At each call of a tool it looks for the store. Where it finds no store, \
         each tool answers with the line that names praxis init, and the command keeps \
         running.",
    ),
    (
        "help",
        "[<command> | --roff | --machines]",
        "Prints the usage of every command, or one command's description, or with view the \
         descriptions of view trust, view aside, view goal, view assign, view machine, view \
         name, and view mcp. With --roff it prints \
         the manual page, which an install puts where man praxis finds it. With --machines it \
         prints the folder of the machines and the strategy programs that Praxis installs: \
         libexec/praxis/ beside the bin/ folder of the file that praxis is, once each symbolic \
         link to it is followed. The option --help after any command prints the \
         usage and writes nothing.",
    ),
];

pub const OPTIONS: [(&str, &str); 6] = [
    (
        "--store DIR",
        "The store is DIR/.praxis/, which praxis init --store DIR makes. Without this \
         option the store is the nearest .praxis/ in or above the directory that the command runs \
         in. Where the command finds no store, it writes nothing, prints a line that says so \
         and names praxis init, and exits 1; praxis mcp and praxis view mcp start there, and \
         each of their tools but init answers with that line. A command refuses a store whose tables \
         differ from those that this version of Praxis makes, such as a store made by an earlier \
         version: move that store's folder aside, and praxis init makes a new store there.",
    ),
    (
        "--view NAME",
        "The command reads with the choices of the named view NAME, a file of \
         .praxis/views/ in the store's folder: the keys that it trusts with the limit on each, the \
         claims that it sets \
         aside, its goals, its assigned machines, and its machines. Without this option the \
         named view is default. A named view with no file trusts no key.",
    ),
    (
        "--key NAME",
        "Praxis signs the command's actions with the private key in the file .praxis/keys/NAME \
         of the store's folder, which praxis key NAME makes. No key is the default: a command \
         that writes to the log without this option writes nothing and exits 1. The commands \
         claim and sign write to the log, and tui and mcp take the option for the writes of \
         their sessions. Every other command signs no action, refuses the option, and exits 1. \
         A tool of praxis mcp takes no key: each write of a session is signed with the \
         private key that praxis mcp --key named when it started.",
    ),
    (
        "--limit SECONDS",
        "The time limit of each run of a machine is that count of seconds, a whole number. \
         Without this option the time limit is 90 minutes. A run that the time limit ended is \
         a failed run, which records nothing.",
    ),
    (
        "--full",
        "The command praxis log prints every id and every key whole, as 64 hexadecimal digits, \
         and names each claim by its id in place of its number, in the list of claims and on \
         each action's line. Without this option it prints an id or a key as its first eight \
         digits, or as more where eight do not tell it apart from every other id and key of \
         the store, and names a claim by its number.",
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
            "Praxis records claims, runs machines on them when you run praxis work, and computes \
             which claims are accepted. A claim is a statement, or premises that imply a conclusion, or \
             premises that are not all true. A machine is any executable that exits 0 when it \
             proves a claim, and with any other code when it does not. \
             A claim is accepted when a key you trust \
             signed exit 0 on it, or when it is derived from accepted claims. A claim \
             that is not accepted is work to do.\n\n\
             A store contains claims and a log of signed actions, and \
             everything in a store enters through an action of its log. The log has one type \
             of action, the sign: a key's signature that states an exit on a claim. An action \
             is added once \
             and never changed. An agent's view of a store is computed from the log and from \
             the agent's choices, which a named view names: the keys that the \
             agent trusts, and the claims that the agent sets aside.\n\n\
             The command init makes a store, and the command key makes a private key. The \
             command claim writes a claim by signing exit 0 on it. The \
             command work runs machines and signs their exits with the machines' keys. The command \
             context prints a claim's context, the bytes that a machine reads, and the command \
             sign records your judgement of a claim. The commands query, log, diff, and tui \
             read. The \
             commands view trust, view aside, view goal, view assign, view machine, and view \
             name change a named view. \
             The command mcp serves a store to a model's session, and the command view mcp \
             serves the store's named views to one. The command verify checks \
             every claim and every action of a store by the rules of the store.",
        ),
        format!(".SH COMMANDS\n{commands}"),
        format!(".SH OPTIONS\n{options}"),
        ".SH FILES\n".to_owned(),
        roff(
            ".praxis/praxis.db contains a store: its claims and its log of signed actions.\n\n\
             .praxis/views/ contains one file for each named view, with a line for each \
             key that it trusts, each action of a key's limit, each claim that \
             it sets aside, \
             each goal, each assigned machine with its query, each machine of its agent's \
             own, and each key that its agent names. A named \
             view with no file there trusts no key, and the commands view trust, view aside, \
             view goal, view assign, view machine, and view name write the named view's \
             file.\n\n\
             .praxis/machines/ contains the program of each machine that praxis view machine \
             added, each in a read-only file named by the program's hash, which praxis work \
             runs.\n\n\
             .praxis/keys/ contains the private keys: one under each name that praxis key \
             made, and one under the hash of each machine's program. A private key has no \
             passphrase, and only its owner can read its file.",
        ),
        ".SH EXIT STATUS\n".to_owned(),
        roff(
            "A command exits 0 when it did what it was asked, and 1 with a line on standard \
             error when it did not. The command diff also exits 1 when a claim reads worse, \
             and the command verify when a claim or an action breaks a rule.",
        ),
    ]
    .concat()
}
