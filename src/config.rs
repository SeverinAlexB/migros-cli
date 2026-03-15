use crate::cli::Language;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Default)]
struct ConfigFile {
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Debug)]
pub struct AppConfig {
    pub lang: Language,
    pub no_cache: bool,
    pub json_output: bool,
    pub cache_dir: PathBuf,
}

impl AppConfig {
    pub fn load(cli_lang: Language, no_cache: bool, json_output: bool) -> Self {
        let lang = Self::resolve_lang(cli_lang);
        let cache_dir = dirs::cache_dir()
            .map(|d| d.join("migros-cli"))
            .unwrap_or_else(|| PathBuf::from(".cache/migros-cli"));

        Self {
            lang,
            no_cache,
            json_output,
            cache_dir,
        }
    }

    fn resolve_lang(cli_lang: Language) -> Language {
        // CLI flag takes priority (clap already sets default to "en")
        // Check env var only if CLI is at default
        if cli_lang != Language::En {
            return cli_lang;
        }

        if let Ok(env_lang) = std::env::var("MIGROS_LANG") {
            match env_lang.to_lowercase().as_str() {
                "de" => return Language::De,
                "fr" => return Language::Fr,
                "it" => return Language::It,
                "en" => return Language::En,
                _ => {}
            }
        }

        if let Some(file_lang) = Self::load_config_file().and_then(|c| c.lang) {
            match file_lang.to_lowercase().as_str() {
                "de" => return Language::De,
                "fr" => return Language::Fr,
                "it" => return Language::It,
                _ => {}
            }
        }

        cli_lang
    }

    fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("migros-cli").join("config.toml"))
    }

    fn load_config_file() -> Option<ConfigFile> {
        let path = Self::config_path()?;
        let content = std::fs::read_to_string(path).ok()?;
        toml::from_str(&content).ok()
    }
}
