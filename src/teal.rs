use zed_extension_api::{self as zed, LanguageServerId, Result};

struct TealExtension {
    cached_lsp_binary_path: Option<String>,
}

impl TealExtension {
    fn language_server_binary_path(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String> {
        if let Some(cached) = self.cached_lsp_binary_path.to_owned() {
            return Ok(cached);
        }

        if let Some(path) = worktree.which("teal-language-server") {
            return Ok(path.to_owned());
        }

        Err("currently only support using installed language server".to_string())
    }
}

impl zed::Extension for TealExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            cached_lsp_binary_path: Default::default(),
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed_extension_api::Worktree,
    ) -> Result<zed_extension_api::Command> {
        let cmd = zed::Command {
            command: { self.language_server_binary_path(language_server_id, worktree)? },
            args: vec![],
            env: Default::default(),
        };
        Ok(cmd)
    }
}

zed::register_extension!(TealExtension);
