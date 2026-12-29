# Nuni for Zed

Colors, outline, indentation and the language server of [nuni](https://github.com/nuni-lang) in
[Zed](https://zed.dev).

The language server is the compiler, `nuni lsp`. It is taken from the path, or from the settings:

```json
{ "lsp": { "nuni": { "binary": { "path": "/path/to/nuni", "arguments": ["lsp"] } } } }
```

Zed lays out a file when it is saved only if the settings say so, as it does that by itself for few languages:

```json
{ "languages": { "Nuni": { "format_on_save": "on" } } }
```

## Working on it

Run `zed: install dev extension` in Zed and choose this directory. It needs Rust from
[rustup](https://rustup.rs). The grammar is [tree-sitter-nuni](https://github.com/nuni-lang/tree-sitter-nuni);
its commit is in `extension.toml`.
