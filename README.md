# janet-zed

Canonical repository: <https://gitea.worotyns.ovh/worotyns/janet-zed>

[Janet](https://janet-lang.org) language support for the [Zed](https://zed.dev) editor.

## Features

- Syntax highlighting (core functions, macros, special forms, docstrings)
- Code outline, bracket matching, auto-indent, vim text objects
- [Janet LSP](https://github.com/CFiggers/janet-lsp): diagnostics, completion, hover docs, signature help, formatting
  (downloaded automatically, or uses `janet-lsp` from your `PATH`)
- Optional [janet-language-server](https://github.com/JohnDoneth/janet-language-server)
- Tasks: run file, start REPL, load file into REPL, evaluate selection, `jpm test` / `build` / `deps`, `judge`
- Run buttons on `(defn main …)` and test forms

## Install

1. Install [Janet](https://janet-lang.org) and make sure `janet` is on your `PATH`.
2. Install Rust **via [rustup](https://rustup.rs)** (Zed needs the `wasm32-wasip2` target, which rustup provides).
3. Clone this repo:
   ```sh
   git clone https://gitea.worotyns.ovh/worotyns/janet-zed.git
   ```
4. In Zed, run `zed: install dev extension` from the command palette and select the cloned folder.

If you have another Janet extension installed, uninstall it first.

## Configuration

Pass flags to Janet LSP:

```json
{
  "lsp": {
    "janet-lsp": {
      "binary": { "arguments": ["--dont-search-jpm-tree"] }
    }
  }
}
```

Use janet-language-server instead (build it with `jpm install` first):

```json
{
  "languages": {
    "Janet": { "language_servers": ["janet-language-server", "!janet-lsp"] }
  }
}
```

Keybindings for evaluation (`~/.config/zed/keymap.json`):

```json
[
  {
    "context": "Editor && extension == janet",
    "bindings": {
      "alt-e": ["task::Spawn", { "task_name": "Janet: Evaluate selection in file context" }],
      "alt-l": ["task::Spawn", { "task_name": "Janet: Load file into REPL" }]
    }
  }
]
```

## License

[MIT](LICENSE)

## Credits

- [Janet++ (vscode-janet-plus-plus)](https://github.com/CFiggers/vscode-janet-plus-plus) by Caleb Figgers, the VS Code extension this is ported from
- [janet-lsp](https://github.com/CFiggers/janet-lsp) by Caleb Figgers
- [tree-sitter-janet-simple](https://github.com/sogaiu/tree-sitter-janet-simple) by sogaiu
- [janet-language-server](https://github.com/JohnDoneth/janet-language-server) by John Doneth
- [zed-janet](https://codeberg.org/iceghost/zed-janet) by Khang Nguyen Duy, and [janet-zed](https://github.com/vijaykiran/janet-zed) by Vijay Kiran, earlier Zed extensions for Janet
- [Janet](https://github.com/janet-lang/janet) by Calvin Rose and contributors
