# Commander-Rust

> [中文](README.md) | English

Commander-Rust is a Rust command-line parsing library inspired by [commander.js](https://github.com/tj/commander.js). It provides a clean, chainable API for defining commands, options, and arguments, with support for subcommands, default values, automatic help generation, and more.

## Features

- Chainable API design, simple and easy to use
- Support for options (boolean, single-value, optional-value)
- Support for arguments (required, optional, multi-value)
- Support for subcommands and nested commands
- Support for default values and automatic type inference (int, float, bool, string)
- Automatic help generation (dynamic column alignment, full command path)
- Layered error handling (unknown option warning, missing required value error)
- Support for option aliases and combinations (like `-vd`)
- Support for building command trees from JSON

## Installation

This repository is not published to crates.io yet. Use a local path or a Git dependency.

Local path:

```toml
[dependencies]
commander-rust = { path = "/path/to/commander-rust" }
```

Git dependency:

```toml
[dependencies]
commander-rust = { git = "https://github.com/DoYoungDo/commander-rust.git" }
```

## Quick Start

```rust
use commander_rust::{new, Action, Context, Varaint};

fn main() {
    let mut app = new("example");
    app.version("1.0.0")
        .description("An example command-line application")
        .options(
            "-n, --name <name>",
            "Your name",
            Varaint::from_string("".to_string()),
        )
        .action(Some(Box::new(|ctx: &mut Context| {
            let name = ctx.opt("name").to_string();
            if !name.is_empty() {
                println!("Hello, {}", name);
            } else {
                println!("Hello, World!");
            }
        }) as Action));

    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(err) = app.parse(&args) {
        eprintln!("error: {}", err);
        std::process::exit(1);
    }
}
```

Usage example:

```bash
$ cargo run -- -n Alice
Hello, Alice

$ cargo run -- -V
1.0.0

$ cargo run -- --help
Usage: example [options]

An example command-line application

Options:
  -h, --help         display help for command
  -V, --version      output the version number
  -n, --name <name>  Your name
```

## Core Concepts

### Option Syntax

| Format | Description |
|--------|-------------|
| `--option` | Boolean option |
| `-o, --option` | Boolean option with alias |
| `--option <value>` | Option with required value |
| `--option [value]` | Option with optional value |

### Argument Syntax

| Format | Description |
|--------|-------------|
| `<arg>` | Required argument |
| `[arg]` | Optional argument |
| `<arg...>` | Multi-value required argument |
| `[arg...]` | Multi-value optional argument |

### Subcommand Syntax

| Format | Description |
|--------|-------------|
| `command` | Subcommand |
| `command <arg>` | Subcommand with one required argument |
| `command [arg]` | Subcommand with one optional argument |
| `command <arg...>` | Subcommand with one required multi-value argument |
| `command [arg...]` | Subcommand with one optional multi-value argument |

## Detailed Usage

### 1. Defining Options

```rust
let mut app = new("app");
app.options("-v, --verbose", "Verbose output", Varaint::from_bool(false))
    .options(
        "-o, --output <file>",
        "Output file",
        Varaint::from_string("".to_string()),
    )
    .options("-n, --num <n>", "Number", Varaint::from_int(0))
    .action(Some(Box::new(|ctx: &mut Context| {
        if ctx.opt("verbose").to_bool() {
            println!("verbose mode");
        }
        println!("output: {}", ctx.opt("output").to_string());
        println!("num: {}", ctx.opt("num").to_int());
    }) as Action));
```

### 2. Defining Arguments

```rust
let mut app = new("copy");
app.arguments("<from>", "Source file", Varaint::empty())
    .arguments("[to]", "Target file", Varaint::empty())
    .action(Some(Box::new(|ctx: &mut Context| {
        println!("from: {}", ctx.args()[0].to_string());
        println!("to: {}", ctx.args()[1].to_string());
    }) as Action));
```

### 3. Defining Subcommands

```rust
let mut app = new("git");
app.version("1.0.0").description("Git command-line tool");

app.command("add", "Add files to staging area")
    .arguments("<files...>", "File list", Varaint::empty())
    .options("-f, --force", "Force add", Varaint::from_bool(false))
    .action(Some(Box::new(|ctx: &mut Context| {
        println!("add: {:?}", ctx.args());
    }) as Action));

app.command("commit", "Commit changes")
    .options(
        "-m, --message <msg>",
        "Commit message",
        Varaint::from_string("".to_string()),
    )
    .action(Some(Box::new(|ctx: &mut Context| {
        println!("commit: {}", ctx.opt("message").to_string());
    }) as Action));
```

### 4. Option Combinations

Support for short option combinations (like `tar -xzvf`):

```bash
$ ./app -vd
```

### 5. Automatic Type Inference

Values are automatically converted to the appropriate type during parse:

```bash
$ ./app --num 42
$ ./app --rate 1.5
$ ./app --flag true
$ ./app --name hello
```

### 6. Error Handling

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
if let Err(err) = app.parse(&args) {
    eprintln!("error: {}", err);
    std::process::exit(1);
}
```

- Unknown option: prints warning to stderr, continues parsing, action still executes
- Missing required option value: returns error, stops parsing
- Missing required argument: returns error, stops parsing
- With `parse_strict`, unknown options, unknown aliases, and extra positional arguments return errors

## Building Commands From JSON

```rust
use commander_rust::new_from_json;

let mut app = new_from_json(r#"{
  "name": "todo",
  "version": "1.0.0",
  "description": "todo app",
  "arguments": [
    {
      "name": "filter",
      "desc": "filter todos",
      "defaultValue": "all",
      "valueRequired": false,
      "multiValue": false
    }
  ],
  "options": [
    {
      "name": "output",
      "alias": "o",
      "desc": "output file",
      "value": {
        "valueName": "file",
        "defaultValue": "stdout",
        "valueRequired": true
      }
    }
  ]
}"#);
```

## Complete Example

The repository includes two todo examples:

- `examples/todo.rs`
- `examples/todo/`

Run the root example:

```bash
cargo run --example todo -- --help
```

Run the standalone example crate:

```bash
cd examples/todo
cargo run -- --help
```

## Testing

```bash
cargo test
```

Strict checks:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## License

MIT License
