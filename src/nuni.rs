use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

struct Nuni;

impl zed::Extension for Nuni {
    fn new() -> Self {
        Nuni
    }

    /// The language server is the compiler itself, the one of the settings or else the one on the path.
    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &Worktree) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)?.binary;
        let (path, args) = binary.map_or((None, None), |b| (b.path, b.arguments));
        let command = path.or_else(|| worktree.which("nuni")).ok_or(
            "nuni is not on the path. Install it, or set `lsp.nuni.binary.path` in the settings to where it is.",
        )?;
        Ok(zed::Command { command, args: args.unwrap_or_else(|| vec!["lsp".into()]), env: worktree.shell_env() })
    }
}

zed::register_extension!(Nuni);
