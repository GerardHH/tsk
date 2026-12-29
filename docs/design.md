# Design

This document describes how `tsk` is put together and in which order it
gets built. It's a working document: update it when a decision changes.

What VS Code itself does with `tasks.json` (which fields are required,
how `command`, `args` and `dependsOn` combine) is in
[tasks-json.md](tasks-json.md). That file holds facts about VS Code; this
one holds what `tsk` does about them.

## Goal

Run the tasks in VS Code's `.vscode/tasks.json` from the command line:
`tsk` shows the tasks it found, the user picks one, picks or types any
inputs the task needs, and `tsk` runs it.

Later, not now:

- More of VS Code's task features (`dependsOn`, OS overrides, global
  defaults, user-level tasks).
- Use from nvim.
- Packaging for nix.
- Other task providers, such as navi-style cheatsheets for system-wide
  tasks, or tasks defined in Lua.
- History of what was run.

## Command line

| Command                              | What it does                                  |
| ------------------------------------ | --------------------------------------------- |
| `tsk`                                | Pick a task, pick its inputs, run it          |
| `tsk list`                           | Print task labels, one per line               |
| `tsk show <label>`                   | Print the resolved task, as it will run       |
| `tsk run <label>`                    | Run a task without prompting                  |
| `tsk run <label> --input id=value`   | Give an input's value up front                |
| `tsk run <label> --dry-run`          | Print the command and cwd instead of running  |

Bare `tsk` only chains `list`, the picker and `run` together. Everything
else is non-interactive, which keeps it easy to test and to call from other
tools:

- **nvim** can call `tsk list` (later `tsk list --json`), show its own
  picker, and call `tsk run <label> --input …` with what the user chose.
  The CLI is the interface, so the nvim side doesn't need to understand
  `tasks.json`.
- **fzf previews** can use `tsk show`: `--preview 'tsk show {}'`.
- **Tests** mostly assert on `--dry-run`: this fixture plus these inputs
  gives this command in this directory.

`tsk` exits with the task's exit code, so scripts and editors can tell
whether the task succeeded.

## Pipeline

Each invocation goes through the same steps. They're modules in the
library, not necessarily subcommands.

1. **Discover**: find `.vscode/tasks.json`. At first only in the current
   directory, later by walking up from it. The workspace folder is the
   parent of `.vscode/`.
2. **Load**: parse the file (JSONC: comments and trailing commas allowed)
   into types that mirror its schema.
3. **Select**: choose a task, by label on the command line or through the
   picker.
4. **Resolve**: collect the inputs the task uses, substitute variables, and
   apply defaults such as `options.cwd`.
5. **Run**: start the process, wait for it, and pass on its exit code.

## The picker

The picker is any program that reads choices on stdin, one per line, and
prints the chosen one on stdout (the dmenu convention). fzf is the default;
a flag or environment variable sets another one.

- Users can use `sk`, `fzy`, `gum choose`, `rofi -dmenu` and the like.
- Tests can set the picker to `head -n1` and exercise the interactive path
  without a terminal.
- No picker abstraction in code is needed yet: it's a child process with
  piped stdin and stdout.

fzf details to handle:

- Exit code 130 means the user cancelled, and 1 means nothing matched.
  Both mean "do nothing", not an error.
- Labels can contain spaces and don't have to be unique. Feed the picker
  `index<TAB>label` and show only the label (`--with-nth=2
  --delimiter='\t'`), so the selection maps back to a task without parsing
  the label.

## Inputs

Inputs are declared in the top-level `inputs` array and used as
`${input:id}` in a task's `command`, `args` or `options`.

| Input type     | How `tsk` handles it                                          |
| -------------- | ------------------------------------------------------------- |
| `pickString`   | Through the picker. `options` are strings or `{label, value}` |
| `promptString` | A line read from the terminal, showing the `default`          |
| `command`      | Can't run VS Code commands: needs `--input`, or fails clearly |

- Only prompt for inputs the chosen task actually uses.
- Ask once per input, even when it's used in several places.
- `--input id=value` skips the prompt for that input, and when not
  running interactively a missing input is an error.
- `promptString` with `password: true` should hide what's typed; that can
  wait.

## Running tasks

- **`"type": "process"`**, or no `type`: run `command` with `args`
  directly, each entry of `args` as one argument.
- **`"type": "shell"`**: run one command line, built from `command` and
  `args`, through a shell. String `args` are quoted by VS Code's rules
  ([tasks-json.md](tasks-json.md#how-a-shell-tasks-command-line-is-built)),
  so a task does the same in both; that includes leaving `$HOME` and `&&`
  for the shell. `{ "value": …, "quoting": … }` objects come later.
- **Any other `type`**, such as `npm` or `cargo`: `tsk run` fails with
  "unsupported type" and the type's name. The task is fine in VS Code, but
  only the extension that provides it knows how to run it
  ([tasks-json.md](tasks-json.md#two-kinds-of-task)), so the message says
  what `tsk` can't do, not that the file is wrong. Check the type before
  the `command`: an `npm` task has a `script` instead, and "missing
  command" would send the user after the wrong problem. `tsk list` still
  shows the task.
- **Working directory**: `options.cwd`, defaulting to the workspace folder.
  Two things to settle when `tsk` first sets it (`Command::current_dir`,
  from milestone 3 on):
  - **A missing directory looks like a missing program.** Both fail the
    same way, with `ENOENT`, so `status()` returns an `io::Error` of kind
    `NotFound` either way, and the error doesn't say which path it was
    about. `run` now reports every `NotFound` as "could not find program",
    which would blame the program for a `cwd` that doesn't exist. Check
    that the directory exists before spawning, or look again in the
    `NotFound` case, so the message names the right one.
  - **A relative program, such as `./build.sh`**, may be looked up from
    `tsk`'s own directory or from the new one: the std docs of
    `Command::current_dir` call this platform-specific and unstable, and
    recommend an absolute path (`fs::canonicalize`). Decide which
    directory it's relative to, after checking what VS Code does on Linux
    and macOS ([tasks-json.md](tasks-json.md#command-and-args) only has
    Windows).
- **Tasks without a `label`** (provider tasks, such as `npm` tasks with a
  `script`) are skipped with a warning.
- **Problems are per task, and show up when the task is run.** Like VS
  Code, `tsk` loads a file even when some of its tasks are broken:
  `tsk list` still lists the others, and `tsk run <label>` fails with an
  error naming the task and what's wrong with it.
- **No `command`**: an error when that task is run. `args` alone aren't a
  command, because there's nothing to pass them to.
- **`dependsOn`**: until it's supported (milestone 7), `tsk run` on a task
  with `dependsOn` fails with "not supported yet", even when the task has
  its own `command`. Running only the `command` would silently skip what
  the task depends on, such as a build step.
- **Where the command comes from**: at first only the task's own `command`
  and `args`. The task's OS section and the root's `command` and `args`
  come later; [tasks-json.md](tasks-json.md#command-and-args) has the
  order VS Code merges them in.

## Code layout

- A library crate (`src/lib.rs`) with a module per pipeline step, and a
  thin binary (`src/main.rs`) that parses arguments and calls into it.
  Unit tests live next to the code; integration tests in `tests/` run the
  built binary against fixture workspaces.
- Keep two kinds of types apart, once resolving makes the difference real:
  - **File types** that mirror `tasks.json` as written (optional fields,
    "string or array", OS overrides).
  - **`tsk`'s own task**: resolved, with defaults and overrides merged in.

  Turning a file task into `tsk`'s own task is the one place that merges
  the sources of a command and checks the rules, and it can fail. It
  happens for the task being run, not for the whole file, which keeps
  problems per task. Afterwards, the code that starts the process only
  gets tasks that have a command: `tsk`'s task has a `command`, not an
  optional one.

  Other providers later produce the same task from their own files.
- No provider abstraction until a second provider exists: one
  implementation isn't enough to design an interface around.

## Milestones

Each one ends in a program that works and does one more thing.

1. **`tsk list`**: read `./.vscode/tasks.json`, parse the JSONC, print the
   labels.
2. **`tsk run <label>`**: run a task with no variables, such as
   `echo hello`, as `process` or plain `shell`, in the current directory.
   Pass on the exit code; add `--dry-run`. A task with another `type`,
   without a `command`, or with `dependsOn`, fails with an error naming it.

   Shell tasks start with reading `type`; until then every task runs as a
   process task. They get the same tests as process tasks, like Catch2's
   `GENERATE`: in `tests/run.rs`, each pair of tests (`echo`, `fail`)
   differs only in the label it runs, so it becomes one test body, run once
   per label:
   - Make the fixtures' outputs match first. In
     `workspace/.vscode/tasks.json` the two `echo` tasks print different
     text ("hello from a shell task", "… a process task"), so the expected
     output can't be shared yet.
   - Then do it by hand, with `std` only: one helper that takes the label
     and asserts, called from one `#[test]` per label.
   - `rstest` (0.29.1, `cargo add --dev rstest`) automates that. With
     `#[case]`, each row becomes a test of its own, which
     `#[case::shell(…)]` can name. An attribute just before a `#[case]`
     applies to that case only, so the shell cases can stay `#[ignore]`d
     while the process cases run. Check that with `#[ignore]`: rstest's
     docs only show it with `#[should_panic]`. `#[values]` is closer to
     `GENERATE`, but it can't mark single values.

   Until shell tasks work, errors only get a `Display`: `main` prints them
   itself instead of with `Debug`, so tests can check the messages. Then
   errors become the milestone's last step, once shell tasks have added
   failures of their own. `tsk` gets its own error type instead of
   `Box<dyn Error>` and `format!` strings, which rebuild the context
   (`{path} -> {label}`) in every message:
   - First an `enum` written by hand, with `Display`, `std::error::Error`
     and `source()`, to see what `thiserror` automates.
   - Then the usual split: `thiserror` for the library's errors, `anyhow`
     in `main.rs` for adding context and printing.
   - Later, maybe `miette`, for errors that point at a line in
     `tasks.json`.
3. **Discovery**: walk up from the current directory to find
   `.vscode/tasks.json`, run tasks in the workspace folder, and give a
   useful error when there's no file.
4. **Variables**: `${workspaceFolder}` and `${env:NAME}`, and `options.cwd`.
5. **Inputs from the command line**: `--input id=value`, with an error for
   missing ones.
6. **Interactive `tsk`**: the picker for tasks and `pickString`, a terminal
   prompt for `promptString`.
7. **Later**: `dependsOn`, OS overrides, global defaults, `--json` output,
   history, nix packaging, other providers.

## Open questions

- **Names**: the pipeline steps and subcommands above are working names.
- **Which shell for `shell` tasks**: `options.shell.executable` when set,
  otherwise `$SHELL` like VS Code's terminal, or `/bin/sh` for
  predictability?
- **Picker configuration**: a flag, an environment variable, a config file,
  or a combination.
