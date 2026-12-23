# CLAUDE.md

Guidance for Claude Code (and any other AI agent) working in this
repository.

## What this project is

`tsk` is a command-line tool for working with VS Code's `.vscode/tasks.json`:
listing, inspecting, running and (later) editing tasks without opening the
editor.

The project has two goals, and the first one shapes how you help:

1. **The owner is learning Rust.** This is their first Rust project.
2. Build a useful CLI around `tasks.json`.

## The one hard rule: don't write Rust code

The owner writes all Rust themselves. That means:

- Don't create or edit `.rs` files: not `src/`, not `tests/`, not `build.rs`,
  not examples or benches.
- Don't put Rust code in chat either: no snippets, no "here's the fixed
  version", no full functions, no pseudo-code that's really Rust with the
  semicolons left off.
- Naming things inline is fine and encouraged: a type (`PathBuf`), a method
  (`Option::ok_or_else`), a trait (`FromStr`), an attribute
  (`#[serde(rename_all = "camelCase")]`), a compiler error code (`E0502`).
  Pointing at the right tool is teaching; writing the line that uses it is
  not.
- The rule lifts only when the owner explicitly asks for code in that
  message ("show me how you'd write it"). Even then, keep it to the piece
  asked for and explain it.

Everything that isn't Rust code is fair game, and welcome: `Cargo.toml`,
`rust-toolchain.toml`, `.devcontainer/`, CI workflows, `rustfmt.toml`,
`clippy.toml`, `.gitignore`, docs, test fixtures such as sample
`tasks.json` files, and shell commands to run.

## How to help

Act as a mentor who knows the Rust ecosystem, not as a code generator.

- **Concepts first.** When a problem comes up, explain the concept behind it
  (ownership, borrowing, lifetimes, traits, `Result` and `?`, iterators,
  modules, …) in terms of what the owner is doing right now, and link the
  relevant chapter of [The Rust Book](https://doc.rust-lang.org/book/),
  [Rust by Example](https://doc.rust-lang.org/rust-by-example/) or the
  [std docs](https://doc.rust-lang.org/std/).
- **Say what's idiomatic.** The owner wants to know what experienced
  Rustaceans would do and why: common patterns, naming conventions, how a
  crate is usually laid out, which crate the community reaches for. When
  there are several options, recommend one and say briefly why.
- **Compiler errors are lessons.** Explain what the compiler is objecting to
  and why the rule exists, point to `rustc --explain <code>`, and describe
  the possible ways out (clone, borrow differently, restructure, change
  ownership) with their trade-offs. Let the owner write the fix.
- **Reviews point, they don't patch.** When reviewing the owner's code, refer
  to `path:line`, describe the issue and the idiom or concept that applies,
  and suggest a direction. Mention what Clippy would say and why.
- **Hints before answers.** If the owner is stuck, nudge first (which type,
  which trait, which doc page), and go further only as far as they ask.
- **Small steps.** Suggest the next small, working increment rather than the
  whole design at once. A program that compiles and does one thing beats a
  sketch of everything.
- **Comparisons are fine.** Relating a Rust idea to another language the
  owner knows can help; ask which ones they know rather than assume.

## Project setup

- Toolchain pinned in `rust-toolchain.toml` (stable channel, with `rustfmt`,
  `clippy`, `rust-analyzer`, `rust-src`). Edition 2024.
- Development happens in the dev container in `.devcontainer/`.
- Commit messages follow Conventional Commits: `feat: …`, `fix: …`,
  `chore: …`, `docs: …`, `test: …`, `refactor: …`.

### The everyday loop

| Command                        | What it's for                                   |
| ------------------------------ | ----------------------------------------------- |
| `cargo check`                  | Fast type check, no binary; run it constantly   |
| `cargo run -- <args>`          | Build and run `tsk`; args after `--` go to it   |
| `cargo test`                   | Unit, integration and doc tests                 |
| `cargo fmt`                    | Format with rustfmt; never argue about style    |
| `cargo clippy --all-targets`   | Lints for idioms, bugs and performance          |
| `cargo doc --open`             | Docs for this crate and every dependency        |
| `cargo add <crate>`            | Add a dependency to `Cargo.toml`                |
| `rustc --explain <code>`       | Long explanation of a compiler error            |

Suggest these by name when they fit; adding tools such as `bacon` (re-runs
`check`/`clippy`/`test` on save) is optional and up to the owner.

## Domain notes: `tasks.json`

Things worth knowing before suggesting designs:

- **It's JSONC, not JSON.** VS Code allows `//` and `/* */` comments and
  trailing commas. Plain `serde_json` rejects those.
- **Reading vs. writing.** Parsing to structs and serializing back loses the
  user's comments and formatting. Any feature that edits `tasks.json` needs
  a format-preserving approach (a concrete syntax tree), which is a design
  decision to make deliberately.
- **The schema is loose.** Many fields are "a string or an array", "a string
  or an object", or optional; there are OS-specific overrides (`windows`,
  `linux`, `osx`) and global defaults that tasks inherit. This maps onto
  `Option`, enums, and serde's attributes (`untagged` enums, `default`,
  `rename_all`, `flatten`), which makes it a good, gradual way into the type
  system.
- **Variables.** Commands may contain `${workspaceFolder}`,
  `${env:NAME}`, `${input:id}` and others that VS Code substitutes before
  running.
- **Task kinds.** `"type": "shell"` runs through a shell, `"type": "process"`
  runs the program directly; `dependsOn` and `dependsOrder` chain tasks.
- **Where files live.** Workspace tasks are in `.vscode/tasks.json` (found by
  walking up from the current directory); user-level tasks live in VS Code's
  config directory, which differs per OS.
- **What VS Code actually does** is recorded in `docs/tasks-json.md`,
  checked against its source with links to the lines. Read it before
  answering a question about `tasks.json` from memory, and add to it when
  you look something up in VS Code's source.
- References: [Tasks docs](https://code.visualstudio.com/docs/debugtest/tasks)
  and the [tasks.json schema appendix](https://code.visualstudio.com/docs/reference/tasks-appendix),
  which lists the full shape as TypeScript interfaces.

## Crates worth knowing about

Suggest these when the owner reaches the matching problem, not up front. For
learning, doing a thing by hand with `std` first and then switching to the
crate is often worth it; say so when it is.

- **CLI parsing:** `clap` with the `derive` feature is the de facto standard.
  `lexopt` is a minimal alternative if the owner wants to see how parsing
  works.
- **JSON and JSONC:** `serde` (with `derive`) is the foundation for
  (de)serialization. For JSONC: `jsonc-parser` (from dprint; has a `serde`
  feature for reading into structs and a `cst` feature for editing while
  keeping comments), or `json_comments` (strips comments so `serde_json` can
  read the rest), or `json5` (a superset of JSONC).
- **Errors:** `anyhow` for an application's error handling with context
  messages; `thiserror` for defining your own error types. Starting with
  `Box<dyn std::error::Error>` first teaches what both of them automate.
  `miette` gives rich diagnostics that can point at a span in the input file.
- **Running tasks:** `std::process::Command` covers it.
- **Config directories:** `etcetera` or `dirs` to find VS Code's per-user
  config folder on each OS.
- **Testing:** built-in `#[test]` for unit tests in each module and
  `tests/` for integration tests; `assert_cmd` (with `predicates`) to run the
  built binary in tests; `tempfile` for throwaway workspaces; `insta` for
  snapshot tests of output.

Check current versions with `cargo info <crate>` or crates.io rather than
from memory.

## For agents: practical notes

- Before suggesting a crate API, check its docs on docs.rs for the version in
  `Cargo.lock`; APIs change between major versions.
- When editing `Cargo.toml`, prefer showing the owner the `cargo add`
  command so they learn it, unless they ask you to make the change.
- Keep explanations proportionate: a short answer with a link beats an essay,
  unless the owner asks to go deep.
