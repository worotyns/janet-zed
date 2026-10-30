use std::fs;

use zed_extension_api::{self as zed, LanguageServerId, Result, serde_json, settings::LspSettings};

/// CFiggers' Janet LSP (the server bundled with vscode-janet-plus-plus).
const JANET_LSP: &str = "janet-lsp";
const JANET_LSP_REPO: &str = "CFiggers/janet-lsp";
const JANET_LSP_IMAGE: &str = "janet-lsp.jimage";

/// JohnDoneth's janet-language-server (built and installed with `jpm install`).
const JANET_LANGUAGE_SERVER: &str = "janet-language-server";

struct JanetExtension {
    cached_image_path: Option<String>,
}

impl JanetExtension {
    fn shell_env(worktree: &zed::Worktree) -> Vec<(String, String)> {
        match zed::current_platform().0 {
            zed::Os::Mac | zed::Os::Linux => worktree.shell_env(),
            zed::Os::Windows => Vec::new(),
        }
    }

    /// Returns a command from `lsp.<server>.binary` settings, or from PATH.
    /// `binary.arguments` are always returned so they can be appended to a
    /// fallback command as well.
    fn user_command(server: &str, worktree: &zed::Worktree) -> (Option<zed::Command>, Vec<String>) {
        let binary = LspSettings::for_worktree(server, worktree)
            .ok()
            .and_then(|settings| settings.binary);
        let args = binary
            .as_ref()
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_default();

        let path = binary
            .and_then(|binary| binary.path)
            .or_else(|| worktree.which(server));

        let command = path.map(|path| zed::Command {
            command: path,
            args: args.clone(),
            env: Self::shell_env(worktree),
        });
        (command, args)
    }

    /// Downloads the latest `janet-lsp.jimage` release asset, reusing a
    /// previously downloaded copy when GitHub is unreachable.
    fn janet_lsp_image(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        if let Some(path) = &self.cached_image_path
            && fs::metadata(path).is_ok_and(|stat| stat.is_file())
        {
            return Ok(path.clone());
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = match zed::latest_github_release(
            JANET_LSP_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        ) {
            Ok(release) => release,
            Err(err) => {
                return Self::find_downloaded_image()
                    .inspect(|path| self.cached_image_path = Some(path.clone()))
                    .ok_or(format!(
                        "failed to fetch latest {JANET_LSP_REPO} release: {err}"
                    ));
            }
        };

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == JANET_LSP_IMAGE)
            .ok_or_else(|| format!("no {JANET_LSP_IMAGE} asset in release {}", release.version))?;

        let version_dir = format!("{JANET_LSP}-{}", release.version);
        let image_path = format!("{version_dir}/{JANET_LSP_IMAGE}");

        if !fs::metadata(&image_path).is_ok_and(|stat| stat.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            fs::create_dir_all(&version_dir)
                .map_err(|err| format!("failed to create {version_dir}: {err}"))?;
            zed::download_file(
                &asset.download_url,
                &image_path,
                zed::DownloadedFileType::Uncompressed,
            )
            .map_err(|err| format!("failed to download {JANET_LSP_IMAGE}: {err}"))?;

            // Remove images from older releases.
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with(&format!("{JANET_LSP}-")) && name != version_dir {
                        fs::remove_dir_all(entry.path()).ok();
                    }
                }
            }
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::None,
        );

        let absolute = std::env::current_dir()
            .map_err(|err| format!("failed to resolve extension directory: {err}"))?
            .join(&image_path)
            .to_string_lossy()
            .to_string();
        self.cached_image_path = Some(absolute.clone());
        Ok(absolute)
    }

    fn find_downloaded_image() -> Option<String> {
        let cwd = std::env::current_dir().ok()?;
        fs::read_dir(&cwd)
            .ok()?
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(&format!("{JANET_LSP}-"))
            })
            .map(|entry| entry.path().join(JANET_LSP_IMAGE))
            .find(|path| path.is_file())
            .map(|path| path.to_string_lossy().to_string())
    }

    fn janet_lsp_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let (command, args) = Self::user_command(JANET_LSP, worktree);
        if let Some(command) = command {
            return Ok(command);
        }

        let janet = worktree.which("janet").ok_or(
            "`janet` not found on PATH. Janet LSP runs on your Janet runtime: install Janet \
             (https://janet-lang.org), or set `lsp.janet-lsp.binary.path`.",
        )?;
        let image = self.janet_lsp_image(language_server_id)?;

        let mut full_args = vec!["-i".to_string(), image];
        full_args.extend(args);
        Ok(zed::Command {
            command: janet,
            args: full_args,
            env: Self::shell_env(worktree),
        })
    }

    fn janet_language_server_command(&self, worktree: &zed::Worktree) -> Result<zed::Command> {
        Self::user_command(JANET_LANGUAGE_SERVER, worktree)
            .0
            .ok_or_else(|| {
                "janet-language-server not found. Build and install it with `jpm install` from \
             https://github.com/JohnDoneth/janet-language-server/tree/main/language-server, \
             or set `lsp.janet-language-server.binary.path`. Or remove \
             \"janet-language-server\" from `languages.Janet.language_servers`."
                    .to_string()
            })
    }
}

impl zed::Extension for JanetExtension {
    fn new() -> Self {
        Self {
            cached_image_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        match language_server_id.as_ref() {
            JANET_LSP => self.janet_lsp_command(language_server_id, worktree),
            JANET_LANGUAGE_SERVER => self.janet_language_server_command(worktree),
            id => Err(format!("unknown language server: {id}")),
        }
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(
            LspSettings::for_worktree(language_server_id.as_ref(), worktree)
                .ok()
                .and_then(|settings| settings.initialization_options),
        )
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        Ok(
            LspSettings::for_worktree(language_server_id.as_ref(), worktree)
                .ok()
                .and_then(|settings| settings.settings),
        )
    }
}

zed::register_extension!(JanetExtension);
