# How VS Code reads `tasks.json`

What VS Code does with a `tasks.json`, found by reading its source. `tsk`
aims to behave the same way; what `tsk` does about each point, and when, is
in [design.md](design.md). Add to this file when you look up more, and link
the lines you read.

Sources, all at VS Code commit [`c5729b1`][commit]:

- [`taskConfiguration.ts`][parser]: the parser that turns the file into
  tasks. This is what VS Code actually does.
- [`jsonSchema_v2.ts`][schema]: the JSON schema the editor checks the file
  against. The [schema appendix] in the docs is a readable version of its
  custom-task part.
- [`abstractTaskService.ts`][task-service]: the task service, which loads
  the files and runs tasks.
- [`terminalTaskSystem.ts`][task-system]: starts a task's process or
  shell in a terminal.

The parser and the schema don't always agree: the schema decides what the
editor underlines, the parser decides what runs. Where they differ, go by
the parser.

## `version`

Everything below is about version 2.0.0, which is the only version VS
Code still supports.

- The parser knows `"0.1.0"` and `"2.0.0"`. A missing `version`, or any
  other value, is read as 2.0.0 ([`JsonSchemaVersion.from`][version-from]).
  The schema only allows `"2.0.0"` ([lines 364-368][schema-version]), so
  the editor underlines anything else, but the file still loads.
- Version 0.1.0 has been removed. When VS Code finds a 0.1.0 file, it
  rewrites it as 2.0.0 and offers a diff to review
  ([lines 4048-4049][upgrade-message]). It doesn't run 0.1.0 tasks as
  they are.
- The two versions don't mean the same thing. In 0.1.0, for example, the
  file usually has one root `command` (such as `gulp`), and each task's
  label is added to its `args` (`suppressTaskName` is off by default). A
  0.1.0 file read as 2.0.0 can run a different command than its author
  meant.

## Problems are per task

A task that breaks one of the rules below is reported in the Tasks output
panel and skipped; the other tasks in the file still load. So one broken
task doesn't stop the rest from being listed or run.

## Two kinds of task

- **Custom tasks** have `"type": "shell"`, `"type": "process"`, or no
  `type` at all ([`isCustomTask`][is-custom]). `"type": null` counts as
  missing. Without a `type`, a task runs as a process
  ([`fillDefaults`][default-runtime]).
- **Configured tasks** have any other `type`, such as `npm` or `cargo`.
  They adjust a task that an extension provides, and only that extension
  knows how to run it. `tsk` can't run them.

## `label`

- **Custom tasks: required.** The schema lists it as required
  ([line 512][schema-label]), and the parser skips a custom task without
  a string `label` (or the deprecated `taskName`) with "Error: a task must
  provide a label property. The task will be ignored."
  ([lines 1579-1586][custom-label]). `"label": null` counts as missing.
- **Configured tasks: optional.** Without one, VS Code makes one up from
  the `type` and the value of the first property that task type requires:
  `{ "type": "npm", "script": "build" }` is shown as `npm: build`
  ([lines 1543-1557][configured-label]).

## `command` and `args`

What they can hold, per the schema:

- `command` ([lines 272-323][schema-command]): a string, an array of
  strings (joined with spaces), or `{ "value": …, "quoting": … }`.
- `args` ([lines 325-357][schema-args]): an array of strings or of
  `{ "value": …, "quoting": … }` objects. `quoting` (`escape`, `strong`,
  `weak`) only matters for shell tasks.

A custom task's command is put together from up to three places, in this
order:

1. **The task's own** `command` and `args`.
2. **The task's OS section** for the current platform (`windows`, `linux`,
   `osx`). Its `command` replaces the task's, and its `args` replace the
   task's `args`, they don't add to them
   ([`CommandConfiguration.from`][os-section] and
   [`assignProperties`][assign-properties]).
3. **The root of the file.** `command` and `args` at the top level (and in
   the top level's own OS section) are a fallback: they're used only when
   the task still has no `command` after steps 1 and 2. Then the root's
   `args` come first and the task's `args` follow
   ([`fillGlobals`][fill-globals]). The old `"suppressTaskName": false`
   also puts the task's label between them; in version 2.0.0 it's off by
   default ([lines 1183-1185][suppress-task-name]).

After that merge, VS Code checks each task. One that ends up with neither
a `command` nor a `dependsOn` is skipped with "the task neither specifies
a command nor a dependsOn property" ([lines 1785-1792][check]):

| `command` | `dependsOn` | What happens                                   |
| --------- | ----------- | ---------------------------------------------- |
| set       | missing     | Runs `command` with `args` (none if missing)   |
| set       | non-empty   | Runs the `dependsOn` tasks and the `command`   |
| missing   | non-empty   | Compound task: runs only the `dependsOn` tasks |
| missing   | missing     | Skipped with an error, whatever `args` holds   |

`args` on their own are never enough: without a `command` there's nothing
to pass them to. An empty `dependsOn` array counts as missing.

How `command` and `args` become a process depends on the type:

- **`process`**: `command` is the program, and each entry of `args` is one
  argument, passed as is, without quoting ([lines 1347-1354][process-launch]).
  No shell is involved.
  - The whole `command` string is the program's name, after variables are
    substituted. VS Code never splits it at spaces: `"command": "echo hello"`
    with no `args` looks for a program named `echo hello`, and fails to
    start. On Windows VS Code looks the name up on `PATH` (including a
    `PATH` set in `options.env`) and otherwise takes it relative to the
    `cwd` ([lines 764-793][process-name], [`_resolveAndFindExecutable`][find-executable]).
  - A `command` that contains its arguments only works on `shell` tasks,
    where the shell splits it.
- **`shell`**: VS Code builds one command line from `command` and `args`
  for the shell ([`_buildShellCommandLine`][shell-command-line]), quoting
  each argument according to its `quoting`. The shell is the default
  terminal profile's ([line 1233][shell-default]), unless the task sets
  `options.shell.executable` ([lines 1241-1249][shell-option]).

### How a shell task's command line is built

On Linux and macOS the shell gets its configured arguments, then `-c`, then
the whole command line as one argument ([lines 1292-1314][shell-dash-c]).
VS Code only adds `-c` when the task doesn't set `options.shell.executable`;
a task that does has to put `-c` in `options.shell.args` itself.

The command line itself ([`_buildShellCommandLine`][shell-command-line]):

- **Without `args`**, a plain string `command` is used exactly as written
  ([lines 1678-1683][shell-no-args]), so `echo hello world` is three words
  to the shell. This leaves out a `command` with variables in it, which
  can still be quoted after they're substituted.
- **With `args`**, the `command` and each argument are quoted if necessary,
  then joined with single spaces. The `command` follows the same rule as
  the arguments: `"command": "echo hello"` with `"args": ["world"]` becomes
  `'echo hello' world`, which fails because there's no program named
  `echo hello`.

A plain string is quoted only when it has a space outside quotes
([`needsQuotes`][needs-quotes]). It's then wrapped in single quotes, and
nothing inside it is escaped. With bash's rules, which are also the default
for unknown shells on Linux and macOS ([lines 122-156][shell-quotes]):

| Argument               | On the command line    | Why                         |
| ---------------------- | ---------------------- | --------------------------- |
| `hello world`          | `'hello world'`        | Space outside quotes        |
| `'hello world'`        | `'hello world'`        | Quoted already              |
| `--name='hello world'` | `--name='hello world'` | The space is inside quotes  |
| `say "hi there"`       | `'say "hi there"'`     | The first space is outside  |
| `$HOME`, `&&`, `*.rs`  | unchanged              | No space, the shell acts on them |
| `hello\ world`         | `'hello\ world'`       | A backslash doesn't count as quoting here |
| `it's here`            | `it's here`            | `'` seems to open a quote; the shell reports a syntax error |
| `you and it's`         | `'you and it's'`       | The inner `'` isn't escaped; the shell reports a syntax error |
| an empty string        | nothing                | No space, so no quotes: the argument disappears |

An argument written as `{ "value": …, "quoting": … }` is always quoted the
way it asks ([`quote`][quote]): `strong` wraps it in `'`, `weak` wraps it in
`"`, and `escape` puts a backslash before each space, `"` and `'`.

## `dependsOn` and `dependsOrder`

- `dependsOn` ([lines 76-97][schema-depends-on]) is a label, a task
  identifier object (`{ "type": "npm", "script": "build" }`, for configured
  tasks), or an array of either.
- `dependsOrder` ([lines 99-108][schema-depends-order]) is `parallel` (the
  default) or `sequence`. It applies only to the task's direct
  dependencies, not to their dependencies.
- A task with `dependsOn` but no `command` of its own doesn't take the
  root's `command` ([lines 1649-1653][depends-on-globals]), so a root
  `command` doesn't turn a compound task into one that runs a command.

## Not looked up yet

- When a task has both `dependsOn` and a `command`: does the `command` run
  after all the dependencies finish, and what happens when one fails?
- What happens to a file that isn't valid JSONC.

[commit]: https://github.com/microsoft/vscode/commit/c5729b10dcc60970b844987fc751a831d0e7ae3b
[parser]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts
[schema]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts
[schema appendix]: https://code.visualstudio.com/docs/reference/tasks-appendix
[is-custom]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1736-L1740
[default-runtime]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1173-L1175
[schema-label]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L512
[custom-label]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1579-L1586
[configured-label]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1543-L1557
[schema-command]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L272-L323
[schema-args]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L325-L357
[os-section]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1027-L1042
[assign-properties]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1108-L1128
[fill-globals]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1135-L1160
[suppress-task-name]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1183-L1185
[check]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1785-L1792
[schema-depends-on]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L76-L97
[schema-depends-order]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L99-L108
[depends-on-globals]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1649-L1653
[task-service]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/abstractTaskService.ts
[task-system]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts
[process-launch]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1347-L1354
[process-name]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L764-L793
[find-executable]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L687-L700
[shell-command-line]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1613
[shell-default]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1233
[shell-option]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1241-L1249
[shell-dash-c]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1292-L1314
[shell-no-args]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1678-L1683
[needs-quotes]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1617-L1643
[shell-quotes]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L122-L156
[quote]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/terminalTaskSystem.ts#L1645-L1664
[version-from]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/taskConfiguration.ts#L1978-L1997
[schema-version]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/common/jsonSchema_v2.ts#L364-L368
[upgrade-message]: https://github.com/microsoft/vscode/blob/c5729b10dcc60970b844987fc751a831d0e7ae3b/src/vs/workbench/contrib/tasks/browser/abstractTaskService.ts#L4048-L4049
