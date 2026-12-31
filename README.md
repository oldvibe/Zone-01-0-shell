# 0-Shell | Rust Minishell

A lightweight Unix-like shell implemented in Rust. The project explores interactive input, command parsing and filesystem operations through a set of built-in commands instead of delegating every command to an external executable.

## Development status

This version is a learning prototype. The current source contains an incomplete history-handling statement in `main.rs` (`rl.add_history`), which must be resolved before the shell can build successfully. The instructions below describe the intended build command.

## Build and run

Requires a Unix-like environment, Rust (edition 2021) and Cargo. The original README specified Rust 1.75+; dependency resolution can require a newer toolchain.

```bash
git clone https://github.com/oldvibe/Zone-01-0-shell.git
cd Zone-01-0-shell
cargo check
cargo run
```

Historical project links: [the-rust-minishell](https://github.com/sadiqui/the-rust-minishell) and [Zone01 source](https://learn.zone01oujda.ma/git/asadiqui/0-shell).

## Built-in commands

| Command | Purpose |
| --- | --- |
| `pwd`, `cd` | Inspect and change the working directory |
| `ls` | List directory contents |
| `cat`, `echo` | Print file contents or text |
| `mkdir`, `cp`, `mv`, `rm` | Create, copy, move and remove filesystem entries |
| `clear`, `help`, `exit` | Control the interactive shell |

## Architecture

```mermaid
flowchart LR
    A[Rustyline input] --> B[Command parser]
    B -->|Incomplete| A
    B -->|Complete| C[Command map]
    C --> D[Built-in command]
    D --> E[Output or error]
```

- [main.rs](main.rs) contains the prompt loop, parser, quote tracking and command dispatch.
- [commands/](commands/) contains individual filesystem commands and shared terminal operations.
- [Cargo.toml](Cargo.toml) declares the executable and dependencies, including `rustyline`, `colored`, `dirs`, `chrono` and `users`.

The implementation is scoped to its registered built-ins. It is not a full POSIX shell and does not implement arbitrary external commands, pipelines or full shell expansion.

## License and attribution

The original README identifies this project as open source under the [MIT License](https://opensource.org/license/mit). The original project links and Git contributor history are preserved. No separate license file was found in this revision.
