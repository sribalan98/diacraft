//! The command line as clap describes it: one grammar that the parser ([`crate::args`]), the completion scripts ([`crate::completions`]) and
//! the manual pages ([`crate::man`]) all read, so that what the program completes and documents is what it accepts.
//!
//! Only clap's builder is used, and none of what it prints: the help page is `crate::help`'s table, the errors are `args.rs`'s words and the
//! colour is `crate::term`'s. clap checks the grammar (`docs/cli.md`, "Options"); `args.rs` checks the values and their combinations after
//! it, so a value option takes any text here and only says what it suggests ([`Suggest`]), which is all a completion script needs.
//!
//! [`app_command`] gives the window app's options, so one command writes the scripts of both programs. The app's parser is
//! `apps/diacraft/src/args.rs`, which this crate does not depend on (the window's crates are not the command line's): a test holds the two together.

use std::ffi::OsStr;

use clap::builder::{PossibleValue, TypedValueParser};
use clap::{Arg, ArgAction, Command, ValueHint};

use crate::help::{describe, summary};
use crate::term::When;

/// The program's name: the command line's.
pub const PROGRAM: &str = "diacraft-cli";

/// The desktop app's name.
pub const APP: &str = "diacraft";

/// The commands, in the order the help lists them.
pub const COMMANDS: [&str; 11] = ["mcp", "run", "commands", "oracle", "export", "report", "convert", "roundtrip", "compare", "completions", "man"];

/// The shells the completions are written for, in the order the help names them.
pub const SHELLS: [&str; 5] = ["bash", "zsh", "fish", "powershell", "elvish"];

/// The types of drawing, stencil and template that `file.open` reads.
pub const DRAWINGS: [&str; 27] = [
    "diacraft",
    "diacraft-stencil",
    "diacraft-template",
    "vsdx",
    "vsdm",
    "vssx",
    "vssm",
    "vstx",
    "vstm",
    "odg",
    "otg",
    "fodg",
    "drawio",
    "dio",
    "svg",
    "svgz",
    "excalidraw",
    "json",
    "dot",
    "gv",
    "graphml",
    "bpmn",
    "mmd",
    "mermaid",
    "vdx",
    "vsx",
    "vtx",
];

/// Input formats supported by the round-trip reader: it writes the type it reads, so the imports no command writes (a scene, a legacy XML drawing) are not part of that command.
pub const ROUNDTRIP_DRAWINGS: [&str; 16] = [
    "diacraft",
    "diacraft-stencil",
    "diacraft-template",
    "vsdx",
    "vsdm",
    "vssx",
    "vssm",
    "vstx",
    "vstm",
    "odg",
    "otg",
    "fodg",
    "drawio",
    "dio",
    "svg",
    "svgz",
];

/// The types `export` writes: the pictures, the presentation and the scenes `convert` writes too (the first seven), and a web page (`.html` or `.htm`), which `convert` does not write.
pub const EXPORT_TYPES: [&str; 9] = ["png", "svg", "pdf", "pptx", "excalidraw", "excalidraw.png", "excalidraw.svg", "html", "htm"];

/// What a completion script offers where a command takes a file, by the type of file, as (command, argument, extensions in lower case without the dot). The arguments of no row
/// complete every file: a script of steps, which can be called anything. A drawing is any type [`DRAWINGS`] names; `oracle` and `compare` read the types their help says.
pub const FILE_TYPES: &[(&str, &str, &[&str])] = &[
    ("export", "file", &DRAWINGS),
    ("export", "out", &EXPORT_TYPES),
    ("report", "file", &DRAWINGS),
    ("report", "out", &["csv"]),
    ("convert", "file", &DRAWINGS),
    (
        "convert",
        "out",
        &[
            "diacraft",
            "diacraft-stencil",
            "diacraft-template",
            "vsdx",
            "vsdm",
            "vssx",
            "vssm",
            "vstx",
            "vstm",
            "odg",
            "otg",
            "drawio",
            "png",
            "svg",
            "pdf",
            "pptx",
            "excalidraw",
            "excalidraw.png",
            "excalidraw.svg",
        ],
    ),
    ("roundtrip", "file", &ROUNDTRIP_DRAWINGS),
    ("roundtrip", "out", &["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"]),
    ("oracle", "file", &["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "jsonl", "json"]),
    ("compare", "file", &["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"]),
    (APP, "file", &DRAWINGS),
];

/// A command of the registry: its id and its label, which a completion script lists as a value of `run --cmd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandId {
    pub id: String,
    pub label: String,
}

/// A value parser that takes any text and says which texts it would suggest: all a completion script reads of it. The value is checked, in its own words, after the line is read.
#[derive(Clone, Debug)]
pub struct Suggest(Vec<PossibleValue>);

impl Suggest {
    /// Suggests each of `words`.
    pub fn words(words: &[&'static str]) -> Suggest {
        Suggest(words.iter().map(|word| PossibleValue::new(*word)).collect())
    }
}

impl Suggest {
    /// Suggests the names of the manual pages (`man.rs` lists them, and this is where they are made).
    pub fn pages() -> Suggest {
        let mut names = vec![PROGRAM.to_owned(), APP.to_owned()];
        names.extend(COMMANDS.iter().map(|command| format!("{PROGRAM}-{command}")));
        Suggest(names.into_iter().map(PossibleValue::new).collect())
    }
}

impl TypedValueParser for Suggest {
    type Value = String;

    fn parse_ref(&self, _command: &Command, _arg: Option<&Arg>, value: &OsStr) -> Result<String, clap::Error> {
        Ok(value.to_string_lossy().into_owned())
    }

    fn possible_values(&self) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        Some(Box::new(self.0.iter().cloned()))
    }
}

/// `arg` described by the table's words for `key`: the first sentence as its short help, which a completion script lists, and the whole as its long help, which a manual page gives.
fn described(arg: Arg, key: &str) -> Arg {
    let (short, full) = (summary(key), describe(key));
    let arg = arg.help(short.clone());
    if full == short { arg } else { arg.long_help(full) }
}

/// A flag of `command`: given once, takes no value.
fn flag(command: &str, id: &'static str) -> Arg {
    described(Arg::new(id).long(id).action(ArgAction::SetTrue), &format!("{command}.{id}"))
}

/// An option of `command` that takes one value, the next word whatever it begins with. It completes no file unless it is told it names one.
fn option(command: &str, id: &'static str, name: &'static str) -> Arg {
    described(
        Arg::new(id).long(id).value_name(name).num_args(1).action(ArgAction::Set).allow_hyphen_values(true).value_hint(ValueHint::Other),
        &format!("{command}.{id}"),
    )
}

/// An option that may be given again, its values in order.
fn repeated(command: &str, id: &'static str, name: &'static str) -> Arg {
    option(command, id, name).action(ArgAction::Append)
}

/// The words after the options: any number of them, and the command counts them and says what is wrong in its own words.
fn words(id: &'static str, name: &'static str, help: &'static str) -> Arg {
    Arg::new(id).value_name(name).num_args(0..).action(ArgAction::Append).value_hint(ValueHint::Other).help(help)
}

fn bundled_fonts(command: &str) -> Arg {
    flag(command, "bundled-fonts")
}

/// A command of the program, with the settings every one has.
fn sub(name: &'static str, about: &'static str) -> Command {
    Command::new(name)
        .about(about)
        .long_about(paragraphs(name, about))
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
}

/// The words of a command's description: its paragraphs of the page, or its one line.
fn paragraphs(name: &str, about: &'static str) -> String {
    let paragraphs = crate::help::paragraphs(name);
    if paragraphs.is_empty() { about.to_owned() } else { paragraphs.join("\n\n") }
}

/// The type of file an argument names, as a completion hint: files, and the folders to walk to them.
fn file_arg(arg: Arg) -> Arg {
    arg.value_hint(ValueHint::FilePath)
}

/// The ids of the reports `report --report` takes, for a completion script.
fn report_ids() -> Vec<&'static str> {
    diacraft_engine::report::REPORTS.iter().map(|r| r.id).collect()
}

/// The program's own options, taken by every command.
fn program_args() -> [Arg; 3] {
    [
        described(Arg::new("help").short('h').long("help").action(ArgAction::SetTrue).global(true), "options.help"),
        described(Arg::new("version").short('V').long("version").action(ArgAction::SetTrue).global(true), "options.version"),
        described(
            Arg::new("color")
                .long("color")
                .value_name("WHEN")
                .num_args(1)
                .action(ArgAction::Set)
                .allow_hyphen_values(true)
                .global(true)
                .value_hint(ValueHint::Other)
                .value_parser(Suggest::words(&When::WORDS)),
            "options.color",
        ),
    ]
}

/// The whole command line. With `registry`, `run --cmd` suggests each command id of the registry (what `commands` lists, with its label); without, it suggests none: the parser has
/// no use for them and a run of the program need not build a session to list them.
pub fn command(registry: Option<&[CommandId]>) -> Command {
    Command::new(PROGRAM)
        .bin_name(PROGRAM)
        .version(env!("CARGO_PKG_VERSION"))
        .about("DiaCraft's command line: an MCP server, headless runs of commands, and tools to convert, export and check drawings")
        .long_about(
            "diacraft-cli runs DiaCraft's commands without a window, for scripts and for agents. It reaches the same registry of commands as the menus and the control channel. \
             Results go to standard output and nothing else does: messages for people, and the log, go to standard error.",
        )
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .subcommand_required(true)
        .args(program_args())
        .subcommand(mcp_command())
        .subcommand(run_command(registry))
        .subcommand(commands_command())
        .subcommand(oracle_command())
        .subcommand(export_command())
        .subcommand(report_command())
        .subcommand(convert_command())
        .subcommand(roundtrip_command())
        .subcommand(compare_command())
        .subcommand(completions_command())
        .subcommand(man_command())
}

fn mcp_command() -> Command {
    sub("mcp", "Run the MCP server on standard input and output")
        .arg(flag("mcp", "headless"))
        .arg(option("mcp", "connect", "ADDR").value_parser(Suggest::words(&["127.0.0.1:7997"])).hide_possible_values(true))
        .arg(repeated("mcp", "automation-read-root", "DIR").value_hint(ValueHint::DirPath))
        .arg(repeated("mcp", "automation-write-root", "DIR").value_hint(ValueHint::DirPath))
        .arg(bundled_fonts("mcp"))
}

fn run_command(registry: Option<&[CommandId]>) -> Command {
    let ids: Option<Vec<PossibleValue>> =
        registry.map(|ids| ids.iter().map(|command| PossibleValue::new(command.id.clone()).help(command.label.clone())).collect());
    let run_cmd = match ids {
        Some(ids) => repeated("run", "cmd", "ID").value_parser(Suggest(ids)).hide_possible_values(true),
        None => repeated("run", "cmd", "ID"),
    };
    sub("run", "Run commands one after another in a new headless session")
        .arg(run_cmd)
        .arg(repeated("run", "params", "JSON"))
        .arg(repeated("run", "commands", "SRC").value_hint(ValueHint::FilePath))
        .arg(bundled_fonts("run"))
}

fn commands_command() -> Command {
    sub("commands", "Print every command, with its parameter doc and whether it can run, as JSON")
}

fn oracle_command() -> Command {
    sub("oracle", "Score the recalculation of drawings against the values they saved")
        .arg(file_arg(words("file", "FILE", "the drawings to report on, or with --aggregate the reports to total")))
        .arg(flag("oracle", "json"))
        .arg(option("oracle", "source", "NAME"))
        .arg(flag("oracle", "aggregate"))
        .arg(option("oracle", "cap", "N").help("with --aggregate, the most files one source adds to the capped figure (5 by default)"))
}

fn export_command() -> Command {
    sub("export", "Write a page as a picture, or every page as a web page or a presentation")
        .arg(file_arg(words("file", "FILE", "the drawing to read")))
        .arg(option("export", "out", "PATH").value_hint(ValueHint::FilePath))
        .arg(option("export", "page", "N"))
        .arg(option("export", "dpi", "N").value_parser(Suggest::words(&["96", "150", "300", "600"])).hide_possible_values(true))
        .arg(option("export", "text", "MODE").value_parser(Suggest::words(&["text", "outlines"])))
        .arg(flag("export", "transparent"))
        .arg(bundled_fonts("export"))
}

fn report_command() -> Command {
    sub("report", "Write a shape report of a drawing as a CSV file, or list the reports")
        .arg(file_arg(words("file", "FILE", "the drawing to read")))
        .arg(flag("report", "list"))
        .arg(option("report", "report", "ID").value_parser(Suggest::words(&report_ids())).hide_possible_values(false))
        .arg(option("report", "out", "PATH").value_hint(ValueHint::FilePath))
        .arg(flag("report", "all-pages"))
        .arg(option("report", "page", "N"))
        .arg(option("report", "separator", "WORD").value_parser(Suggest::words(&["comma", "semicolon", "tab"])))
}

fn convert_command() -> Command {
    sub("convert", "Write a drawing as another type, a picture or a presentation")
        .arg(file_arg(words("file", "FILE", "the drawing, stencil or template to read")))
        .arg(option("convert", "out", "PATH").value_hint(ValueHint::FilePath))
        .arg(flag("convert", "drop-macros"))
        .arg(flag("convert", "drop-objects"))
        .arg(flag("convert", "compressed"))
        .arg(option("convert", "page", "N"))
        .arg(option("convert", "dpi", "N").value_parser(Suggest::words(&["96", "150", "300", "600"])).hide_possible_values(true))
        .arg(option("convert", "text", "MODE").value_parser(Suggest::words(&["text", "outlines"])))
        .arg(flag("convert", "transparent"))
        .arg(bundled_fonts("convert"))
}

fn roundtrip_command() -> Command {
    sub("roundtrip", "Open a drawing, save it, and report what the save changed")
        .arg(file_arg(words("file", "FILE", "the drawing, stencil or template to open")))
        .arg(option("roundtrip", "out", "PATH").value_hint(ValueHint::FilePath))
        .arg(option("roundtrip", "move", "DX,DY"))
        .arg(option("roundtrip", "via", "FORMAT").value_parser(Suggest::words(&["diacraft"])))
        .arg(option("roundtrip", "edit", "KIND").value_parser(Suggest::words(&["cell", "move", "retext", "delete", "add"])))
        .arg(bundled_fonts("roundtrip"))
}

fn compare_command() -> Command {
    sub("compare", "Compare two drawings")
        .arg(file_arg(words("file", "FILE", "the two drawings, first and second")))
        .arg(flag("compare", "content").help("check the two files for the same content: two VSDX packages, or two OpenDocument drawings"))
        .arg(flag("compare", "changes").help("list the changes between two drawings of any type: the older one first, the newer one second"))
        .arg(option("compare", "results", "FILE.csv").value_hint(ValueHint::FilePath).help("with --changes, also write the changes to this CSV file"))
}

fn completions_command() -> Command {
    sub("completions", "Print the completion script of a shell")
        .arg(
            Arg::new("shell")
                .value_name("SHELL")
                .num_args(0..)
                .action(ArgAction::Append)
                .value_parser(Suggest::words(&SHELLS))
                .help("bash, zsh, fish, powershell or elvish"),
        )
        .arg(option("completions", "program", "NAME").value_parser(Suggest::words(&[PROGRAM, APP])))
}

fn man_command() -> Command {
    sub("man", "Print a manual page")
        .arg(words("page", "PAGE", "the page: diacraft-cli, a command of it, or diacraft").value_parser(Suggest::pages()))
        .arg(flag("man", "list"))
}

/// The desktop app's command line, for its completion script: the options `apps/diacraft/src/args.rs` takes.
pub fn app_command() -> Command {
    Command::new(APP)
        .bin_name(APP)
        .version(env!("CARGO_PKG_VERSION"))
        .about("DiaCraft, the diagram editor: opens the window on a drawing, and can start the control server")
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .arg(
            Arg::new("control")
                .long("control")
                .value_name("PORT")
                .num_args(1)
                .action(ArgAction::Set)
                .value_parser(Suggest::words(&["7997"]))
                .value_hint(ValueHint::Other)
                .hide_possible_values(true)
                .help("Start the control server on 127.0.0.1:PORT, a port from 1 to 65535 (or DIACRAFT_CONTROL_PORT)"),
        )
        .arg(
            Arg::new("automation-read-root")
                .long("automation-read-root")
                .value_name("FOLDER")
                .num_args(1)
                .action(ArgAction::Append)
                .value_hint(ValueHint::DirPath)
                .help(
                    "Keep the files the control channel reads to this folder and the folders in it; give it again for more folders (needs --control)",
                ),
        )
        .arg(
            Arg::new("automation-write-root")
                .long("automation-write-root")
                .value_name("FOLDER")
                .num_args(1)
                .action(ArgAction::Append)
                .value_hint(ValueHint::DirPath)
                .help("The same for the files the control channel writes: a save, an export, a print or a screenshot (needs --control)"),
        )
        .arg(
            Arg::new("automation-open-links")
                .long("automation-open-links")
                .action(ArgAction::SetTrue)
                .help("Let window.followLink, on the control channel, open a web, FTP or mail address of a link (needs --control)"),
        )
        .arg(
            Arg::new("lang")
                .long("lang")
                .value_name("code")
                .num_args(1)
                .action(ArgAction::Set)
                .value_hint(ValueHint::Other)
                .help(
                    "Show the window in this language for this start: auto (the system's preferred languages) or a code that Options > Language lists, such as en or de (or DIACRAFT_LANG); it is not saved",
                ),
        )
        .arg(
            Arg::new("reset-graphics")
                .long("reset-graphics")
                .action(ArgAction::SetTrue)
                .help("Start after forgetting the graphics adapters that earlier starts left out, so that every one is tested again"),
        )
        .arg(Arg::new("version").long("version").action(ArgAction::SetTrue).help("Print the version and exit"))
        .arg(Arg::new("help").short('h').long("help").action(ArgAction::SetTrue).help("Print this help and exit"))
        .arg(Arg::new("file").value_name("FILE").num_args(0..).action(ArgAction::Append).value_hint(ValueHint::FilePath).help("the drawing to open"))
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/cli/tests.rs"]
mod tests;
