//! plaq.json: defaults for the command-line flags. The first of ./plaq.json,
//! $XDG_CONFIG_HOME/plaq/config.json and ~/.config/plaq/config.json is read; flags override it.

use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Default, Debug)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// A theme id, or a path to a theme file; a relative path starts from the config file's folder.
    pub theme: Option<String>,
    pub dark: Option<bool>,
    pub light: Option<bool>,
    pub padding: Option<u32>,
    pub font: Option<String>,
    pub line_numbers: Option<bool>,
    /// false is --no-ligatures.
    pub ligatures: Option<bool>,
    pub scale: Option<f32>,
    /// false is --no-bg.
    pub background: Option<bool>,
}

fn find(cwd: &Path, xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let user = match (xdg.filter(|x| !x.is_empty()), home) {
        (Some(x), _) => Some(PathBuf::from(x)),
        (None, Some(h)) => Some(Path::new(&h).join(".config")),
        _ => None,
    };
    [Some(cwd.join("plaq.json")), user.map(|u| u.join("plaq/config.json"))].into_iter().flatten().find(|p| p.is_file())
}

/// The config and the folder it sits in, or None when no file exists.
pub fn load() -> Result<Option<(Config, PathBuf)>, String> {
    let env = |k| std::env::var(k).ok();
    let Some(path) = find(Path::new("."), env("XDG_CONFIG_HOME"), env("HOME")) else { return Ok(None) };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let config = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some((config, path.parent().map(Path::to_path_buf).unwrap_or_default())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_working_folder_wins_over_the_user_folder() {
        let base = std::env::temp_dir().join("plaq-test-config-find");
        let (cwd, home) = (base.join("cwd"), base.join("home"));
        std::fs::create_dir_all(home.join(".config/plaq")).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::write(home.join(".config/plaq/config.json"), "{}").unwrap();
        let h = || Some(home.display().to_string());
        assert_eq!(find(&cwd, None, h()), Some(home.join(".config/plaq/config.json")));
        std::fs::write(cwd.join("plaq.json"), "{}").unwrap();
        assert_eq!(find(&cwd, None, h()), Some(cwd.join("plaq.json")));
        std::fs::remove_file(cwd.join("plaq.json")).unwrap();
        assert_eq!(find(&cwd, Some("/nowhere".into()), None), None);
    }

    #[test]
    fn unknown_keys_are_refused() {
        assert!(serde_json::from_str::<Config>(r#"{ "theem": "candy" }"#).is_err());
    }
}
