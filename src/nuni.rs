use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree};

struct Nuni;

impl zed::Extension for Nuni {
    fn new() -> Self {
        Nuni
    }

    /// The language server is the compiler itself. Zed asks only if the settings name no binary.
    fn language_server_command(&mut self, _: &LanguageServerId, worktree: &Worktree) -> Result<zed::Command> {
        let command = worktree.which("nuni").ok_or(
            "nuni is not on the path. Install it, or say where it is with `lsp.nuni.binary` in the settings.",
        )?;
        Ok(zed::Command { command, args: vec!["lsp".into()], env: worktree.shell_env() })
    }
}

zed::register_extension!(Nuni);
