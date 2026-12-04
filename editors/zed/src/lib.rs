use zed_extension_api::{self as zed, LanguageServerId, Result};

struct MvmExtension;

impl zed::Extension for MvmExtension {
    fn new() -> Self {
        MvmExtension
    }

    // Tells Zed how to start `mvm-lsp` (installed with `cargo install --path lsp`).
    fn language_server_command(
        &mut self,
        _id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let env = worktree.shell_env();
        let command = worktree
            .which("mvm-lsp")
            .or_else(|| {
                let (_, home) = env.iter().find(|(key, _)| key == "HOME")?;
                Some(format!("{home}/.cargo/bin/mvm-lsp"))
            })
            .ok_or("mvm-lsp not found, run: cargo install --path lsp")?;
        Ok(zed::Command {
            command,
            args: vec![],
            env,
        })
    }
}

zed::register_extension!(MvmExtension);
