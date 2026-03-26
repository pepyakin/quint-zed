use std::{env, fs};

use zed_extension_api::{self as zed, LanguageServerId, Result};

const BINARY_NAME: &str = "quint-language-server";
const PACKAGE_NAME: &str = "@informalsystems/quint-language-server";
const SERVER_PATH: &str = "node_modules/@informalsystems/quint-language-server/out/src/server.js";

struct QuintExtension {
    cached_server_script_path: Option<String>,
}

impl QuintExtension {
    fn server_exists(&self) -> bool {
        fs::metadata(SERVER_PATH).is_ok_and(|stat| stat.is_file())
    }

    fn server_script_path(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        let server_exists = self.server_exists();
        if self.cached_server_script_path.is_some() && server_exists {
            return Ok(SERVER_PATH.to_string());
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let version = zed::npm_package_latest_version(PACKAGE_NAME)?;

        if !server_exists
            || zed::npm_package_installed_version(PACKAGE_NAME)?.as_ref() != Some(&version)
        {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            let result = zed::npm_install_package(PACKAGE_NAME, &version);
            match result {
                Ok(()) => {
                    if !self.server_exists() {
                        return Err(format!(
                            "installed package '{PACKAGE_NAME}' did not contain expected path '{SERVER_PATH}'"
                        ));
                    }
                }
                Err(error) => {
                    if !self.server_exists() {
                        return Err(error);
                    }
                }
            }
        }

        Ok(SERVER_PATH.to_string())
    }

    fn local_server_script_absolute_path(
        &mut self,
        language_server_id: &LanguageServerId,
    ) -> Result<String> {
        if let Some(path) = &self.cached_server_script_path {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(path.clone());
            }
        }

        let relative_server_path = self.server_script_path(language_server_id)?;
        let absolute_server_path = env::current_dir()
            .map_err(|err| format!("failed to resolve extension working directory: {err}"))?
            .join(relative_server_path)
            .to_string_lossy()
            .to_string();

        self.cached_server_script_path = Some(absolute_server_path.clone());
        Ok(absolute_server_path)
    }
}

impl zed::Extension for QuintExtension {
    fn new() -> Self {
        Self {
            cached_server_script_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        match self.local_server_script_absolute_path(language_server_id) {
            Ok(local_server_script_path) => Ok(zed::Command {
                command: zed::node_binary_path()?,
                args: vec![local_server_script_path, "--stdio".to_string()],
                env: worktree.shell_env(),
            }),
            Err(local_error) => {
                if let Some(path) = worktree.which(BINARY_NAME) {
                    return Ok(zed::Command {
                        command: path,
                        args: vec!["--stdio".to_string()],
                        env: worktree.shell_env(),
                    });
                }

                Err(format!(
                    "failed to install local package '{PACKAGE_NAME}': {local_error}. Install it globally with `npm i -g {PACKAGE_NAME}` as a fallback."
                ))
            }
        }
    }
}

zed::register_extension!(QuintExtension);
