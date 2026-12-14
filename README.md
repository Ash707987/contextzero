# ContextZero

Compress noisy tool output with a Rust log filter, Tree-sitter outlines and a local MCP server.

[![Build and test](https://github.com/Ash707987/contextzero/actions/workflows/build.yml/badge.svg)](https://github.com/Ash707987/contextzero/actions/workflows/build.yml)

## Quick start

Requires stable Rust and a C compiler for Tree-sitter for source installation. [Prebuilt binaries](https://github.com/Ash707987/contextzero/releases) are produced on version tags.

```sh
cargo install --locked --git https://github.com/Ash707987/contextzero
printf "ok\nok\nERROR missing env\n" | contextzero --tokens
```

A thousand identical lines of “test passed” with CRLF endings became one line. The cl100k count fell from 3,000 to 6 before the final newline. This deliberately repetitive input is a best case.

## Use it in a pipeline

```sh
cargo test 2>&1 | contextzero --lines 40 --stats
contextzero --code py < app.py
contextzero --save history.jsonl < build.log
contextzero --save history.jsonl --search failed
```

The filter folds exact repeated lines after trimming trailing whitespace and removing ANSI color sequences. Errors take priority, then the beginning and end of the log. Retained lines stay in original order. This loses chronology and may hide relevant details. Preserve the original output for debugging. A pipeline can mask the original command's exit status. Use pipefail where supported.

Use --json for machine-readable output, --tokens for cl100k counts and --stats for byte counts. Token counts vary by model. Input is buffered up to 64 MiB. Outlines support py, rs, js, jsx, mjs, ts and tsx. Source outlines may retain literal values. History stores raw text locally only when requested. Keep it out of source control.

## Agent integration

Add this entry to an MCP client's server configuration after installing the executable.

```json
{"mcpServers":{"contextzero":{"command":"contextzero","args":["--mcp"]}}}
```

The stdio server exposes reduce_log(text, lines) for supplied text up to 8 MiB. It runs no shell commands. For savings before text reaches a model, pipe commands through the CLI at the source. The MCP tool cannot recover tokens already spent.

## Install a release

Download the executable for your operating system and architecture together with SHA256SUMS.txt from the same release. Compare the file digest with its entry before running. Linux and macOS users can run `shasum -a 256 FILE`, then `chmod +x FILE`. On Windows, use `Get-FileHash FILE -Algorithm SHA256` in PowerShell. Rename the verified executable to `contextzero` (keep .exe on Windows) and put it on your PATH.

## Development

Run `cargo test --locked --release` from the repository root. Open [docs/index.html](docs/index.html) locally for a visual quick start.
