# To do: `tsk run` for simple process tasks

What's left before `tsk run <label>` runs a process task and exits with
its exit code. Every task counts as a process task until `type` is read,
so shell tasks wait. Each step points at the lines it's about; the line
numbers are from 2026-12-26 and drift as the code changes. Delete each
step once it's done, and this file with the last one.

## 3. Run it in `run.rs`

- TODO: `src/commands/run.rs:32`: an `io::Error` of kind `NotFound` from
  `status()` means the program doesn't exist: return an error that names
  the task. The `?` passes it on as it is now, so `tsk` prints
  `Error: Os { code: 2, kind: NotFound, … }` and nothing about the task.
  `io::Error::kind` and `Result::map_err` are the tools for it.

## 5. Integration tests

- TODO: `src/tsk.rs:32`, `:45`: the two conversion tests pass a `Tsk` by
  value, but `From` is implemented for `&Tsk` (`E0277`). Until they pass a
  reference, `cargo test` and `cargo clippy --all-targets` stop there;
  `cargo test --test run --test list` runs the integration tests alone.
- TODO: `tests/run.rs`: a test for a label that isn't in the file, and one
  for a task without a `command`: both exit non-zero with an error naming
  the task. The second needs a fixture.
- TODO: `src/main.rs:50`: when `main` returns an `Err`, the `Termination`
  trait prints it with `Debug`, so users see
  `Error: MissingCommand { label: "no command" }` and
  `Error: "error: could not find …"`. Give the errors a `Display`, print
  them yourself and return `ExitCode::FAILURE`, or switch to `anyhow`.
  Settle this before the tests above check the message.
- TODO: `src/main.rs:43-47`: rustfmt leaves `to_exit_code` unformatted
  because the warning at `:47` doesn't fit on a line, and
  `cargo fmt --check` doesn't say so. Shorten the string or split it with
  a `\` at the end of a line, then put the number in a named `let` and
  comment the 128 (the shell's "killed by signal N").
- TODO: run `cargo test`, `cargo clippy --all-targets` and `cargo fmt`.

## After this

Milestone 2 in [design.md](design.md#milestones) also has shell tasks
(read `type` first), `--dry-run`, and an error for `dependsOn`.
