use std::fmt;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Root directory of the Spicetify installation (default: ~/.spicetify).
pub fn data_dir() -> Result<PathBuf, Error> {
    let dir = dirs::home_dir()
        .ok_or(Error::HomeDirNotFound)?
        .join(".spicetify");
    Ok(dir)
}

/// Path to the config file.
pub fn config_path() -> Result<PathBuf, Error> {
    Ok(data_dir()?.join("config.toml"))
}

/// Path to the themes directory.
pub fn themes_dir() -> Result<PathBuf, Error> {
    Ok(data_dir()?.join("themes"))
}

/// Path to the extensions directory.
pub fn extensions_dir() -> Result<PathBuf, Error> {
    Ok(data_dir()?.join("extensions"))
}

/// Spicetify configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Path to the Spotify installation.
    pub spotify_path: String,
    /// Currently selected theme.
    pub current_theme: String,
    /// Color scheme within the theme (optional).
    pub color_scheme: String,
    /// Path to the custom user.css injected after the theme.
    pub custom_css_path: String,
    /// Whether the adblock extension is enabled.
    pub adblock: bool,
    /// Whether the fullscreen extension is enabled.
    pub fullscreen: bool,
    /// Whether the history extension is enabled.
    pub history: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            spotify_path: default_spotify_path().unwrap_or_else(|| "/opt/spotify".to_string()),
            current_theme: "default".to_string(),
            color_scheme: String::new(),
            custom_css_path: String::new(),
            adblock: true,
            fullscreen: true,
            history: true,
        }
    }
}

impl fmt::Display for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "spotify_path = {}\ncurrent_theme = {}\ncolor_scheme = {}\n\
             custom_css_path = {}\nadblock = {}\nfullscreen = {}\nhistory = {}",
            self.spotify_path,
            self.current_theme,
            self.color_scheme,
            self.custom_css_path,
            self.adblock,
            self.fullscreen,
            self.history,
        )
    }
}

/// Loads the configuration from disk, creating a default one if missing.
pub fn load_config() -> Result<Config, Error> {
    let path = config_path()?;
    if path.exists() {
        let raw = fs::read_to_string(&path).map_err(|e| Error::Io(e.to_string()))?;
        let config = toml::from_str(&raw).map_err(|e| Error::Config(e.to_string()))?;
        Ok(config)
    } else {
        let default = Config::default();
        save_config(&default)?;
        Ok(default)
    }
}

/// Persists the configuration to disk.
pub fn save_config(config: &Config) -> Result<(), Error> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::Io(e.to_string()))?;
    }
    let raw = toml::to_string_pretty(config).map_err(|e| Error::Config(e.to_string()))?;
    fs::write(&path, raw).map_err(|e| Error::Io(e.to_string()))?;
    Ok(())
}

/// Copies the original Spotify resource files to a backup directory.
pub fn backup_files() -> Result<(), Error> {
    let backup_dir = data_dir()?.join("backup");
    fs::create_dir_all(&backup_dir).map_err(|e| Error::Io(e.to_string()))?;
    let spotify = load_config()?.spotify_path;
    let apps = PathBuf::from(&spotify).join("Apps");
    let mut count = 0;

    for entry in fs::read_dir(&apps).map_err(|e| Error::Io(e.to_string()))? {
        let entry = entry.map_err(|e| Error::Io(e.to_string()))?;
        let dest = backup_dir.join(entry.file_name());
        if !dest.exists() {
            fs::copy(entry.path(), &dest).map_err(|e| Error::Io(e.to_string()))?;
            count += 1;
        }
    }
    println!(
        "[INFO] Backed up {} files to {}.",
        count,
        backup_dir.display()
    );
    Ok(())
}

/// Restores the original Spotify files from the backup directory.
pub fn restore_files() -> Result<(), Error> {
    let backup_dir = data_dir()?.join("backup");
    if !backup_dir.exists() {
        return Err(Error::NoBackup);
    }
    let spotify = load_config()?.spotify_path;
    let apps = PathBuf::from(&spotify).join("Apps");
    let mut count = 0;

    for entry in fs::read_dir(&backup_dir).map_err(|e| Error::Io(e.to_string()))? {
        let entry = entry.map_err(|e| Error::Io(e.to_string()))?;
        let dest = apps.join(entry.file_name());
        fs::copy(entry.path(), &dest).map_err(|e| Error::Io(e.to_string()))?;
        count += 1;
    }
    println!("[INFO] Restored {} files.", count);
    Ok(())
}

/// Reads the CSS of a theme from the local themes directory.
pub fn read_theme_css(theme: &str) -> Result<String, Error> {
    let path = themes_dir()?.join(theme).join("user.css");
    if path.exists() {
        fs::read_to_string(&path).map_err(|e| Error::Io(e.to_string()))
    } else {
        Ok(String::new())
    }
}

/// Builds the JavaScript that Spicetify injects into Spotify.
pub fn build_injected_js(config: &Config) -> Result<String, Error> {
    let mut parts = Vec::new();

    if config.adblock {
        parts.push(include_extension("adblock")?);
    }
    if config.fullscreen {
        parts.push(include_extension("fullscreen")?);
    }
    if config.history {
        parts.push(include_extension("history")?);
    }

    let body = parts.join("\n;\n");
    Ok(format!(
        "(function() {{\n// Spicetify injected extensions\n{}\n}})();",
        body
    ))
}

/// Reads the contents of an extension file from the local extensions directory.
fn include_extension(name: &str) -> Result<String, Error> {
    let path = extensions_dir()?.join(format!("{}.js", name));
    if path.exists() {
        fs::read_to_string(&path).map_err(|e| Error::Io(e.to_string()))
    } else {
        Ok(String::new())
    }
}

/// Writes the generated CSS/JS into the Spotify resource files.
pub fn write_injected_files(css: &str, js: &str) -> Result<(), Error> {
    let spotify = load_config()?.spotify_path;
    let apps = PathBuf::from(&spotify).join("Apps");
    let xpui = apps.join("xpui");
    let js_path = xpui.join("xpui.js");
    let css_path = xpui.join("xpui.css");

    if js_path.exists() {
        let original = fs::read_to_string(&js_path).map_err(|e| Error::Io(e.to_string()))?;
        let marker = "//spicetify-start";
        let patched = if original.contains(marker) {
            original
        } else {
            format!("{}\n{}//spicetify-end\n", original, js)
        };
        fs::write(&js_path, patched).map_err(|e| Error::Io(e.to_string()))?;
    }

    if css_path.exists() {
        let original = fs::read_to_string(&css_path).map_err(|e| Error::Io(e.to_string()))?;
        fs::write(&css_path, format!("{}\n{}", original, css))
            .map_err(|e| Error::Io(e.to_string()))?;
    }

    Ok(())
}

/// Lists installed extensions (from the local extensions directory).
pub fn installed_extensions() -> Result<Vec<String>, Error> {
    let dir = extensions_dir()?;
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.ends_with(".js") {
                    out.push(name.trim_end_matches(".js").to_string());
                }
            }
        }
    }
    Ok(out)
}

/// Lists installed themes (from the local themes directory).
pub fn installed_themes() -> Result<Vec<String>, Error> {
    let dir = themes_dir()?;
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    out.push(name.to_string());
                }
            }
        }
    }
    Ok(out)
}

/// Fetches a component manifest from the Marketplace.
pub fn fetch_marketplace_manifest(name: &str) -> Result<Manifest, Error> {
    let url = format!(
        "https://api.github.com/repos/spicetify/themes/contents/{}/theme.json",
        name
    );
    let client = reqwest::blocking::Client::new();
    let resp = client
        .get(&url)
        .header("User-Agent", "spicetify-cli")
        .send()
        .map_err(|e| Error::Network(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(Error::NotFound(name.to_string()));
    }

    let content: GitHubContent = resp.json().map_err(|e| Error::Parse(e.to_string()))?;

    let decoded = base64_decode(&content.content)?;
    let manifest: Manifest =
        serde_json::from_str(&decoded).map_err(|e| Error::Parse(e.to_string()))?;
    Ok(manifest)
}

/// Downloads a theme directory from the Marketplace into the local themes folder.
pub fn download_to_themes(name: &str) -> Result<(), Error> {
    let url = format!(
        "https://api.github.com/repos/spicetify/themes/git/trees/{}?recursive=1",
        name
    );
    let client = reqwest::blocking::Client::new();
    let resp = client
        .get(&url)
        .header("User-Agent", "spicetify-cli")
        .send()
        .map_err(|e| Error::Network(e.to_string()))?;

    if !resp.status().is_success() {
        return Err(Error::NotFound(name.to_string()));
    }

    let tree: Tree = resp.json().map_err(|e| Error::Parse(e.to_string()))?;
    let dest = themes_dir()?.join(name);
    fs::create_dir_all(&dest).map_err(|e| Error::Io(e.to_string()))?;

    for node in tree.tree {
        if node.type_.as_deref() == Some("blob") {
            let rel = node.path.trim_start_matches(&format!("{}/", name));
            let file_path = dest.join(rel);
            if let Some(parent) = file_path.parent() {
                fs::create_dir_all(parent).map_err(|e| Error::Io(e.to_string()))?;
            }
            let content = fetch_raw(&node.url)?;
            fs::write(&file_path, content).map_err(|e| Error::Io(e.to_string()))?;
        }
    }
    Ok(())
}

/// Fetches a raw file by blob URL.
fn fetch_raw(url: &str) -> Result<String, Error> {
    let client = reqwest::blocking::Client::new();
    let resp = client
        .get(url)
        .header("User-Agent", "spicetify-cli")
        .send()
        .map_err(|e| Error::Network(e.to_string()))?;
    let blob: Blob = resp.json().map_err(|e| Error::Parse(e.to_string()))?;
    base64_decode(&blob.content)
}

/// Decodes standard base64, tolerating whitespace.
fn base64_decode(input: &str) -> Result<String, Error> {
    use base64::Engine as _;
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(cleaned)
        .map_err(|e| Error::Parse(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| Error::Parse(e.to_string()))
}

/// Best-effort detection of the default Spotify path per platform.
fn default_spotify_path() -> Option<String> {
    if cfg!(target_os = "windows") {
        Some(r"%APPDATA%\Spotify".to_string())
    } else if cfg!(target_os = "macos") {
        Some("/Applications/Spotify.app/Contents/Resources".to_string())
    } else {
        Some("/opt/spotify".to_string())
    }
}

/// Manifest describing a Marketplace component.
#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub scripts: Vec<String>,
}

/// GitHub Contents API response.
#[derive(Debug, Deserialize)]
struct GitHubContent {
    content: String,
}

/// GitHub Git Tree API response.
#[derive(Debug, Deserialize)]
struct Tree {
    tree: Vec<TreeNode>,
}

#[derive(Debug, Deserialize)]
struct TreeNode {
    path: String,
    #[serde(rename = "type")]
    type_: Option<String>,
    url: String,
}

/// GitHub Blob API response.
#[derive(Debug, Deserialize)]
struct Blob {
    content: String,
}

/// Errors returned by the CLI.
#[derive(Debug)]
pub enum Error {
    HomeDirNotFound,
    NoBackup,
    NotFound(String),
    Network(String),
    Parse(String),
    Config(String),
    Io(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::HomeDirNotFound => write!(f, "Unable to locate the home directory."),
            Error::NoBackup => write!(f, "No backup found. Run `spicetify backup` first."),
            Error::NotFound(name) => {
                write!(f, "Component '{}' was not found on the Marketplace.", name)
            }
            Error::Network(msg) => write!(f, "Network error: {}", msg),
            Error::Parse(msg) => write!(f, "Parse error: {}", msg),
            Error::Config(msg) => write!(f, "Configuration error: {}", msg),
            Error::Io(msg) => write!(f, "I/O error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_default_theme() {
        let config = Config::default();
        assert_eq!(config.current_theme, "default");
        assert!(config.adblock);
    }

    #[test]
    fn config_roundtrip_via_toml() {
        let config = Config::default();
        let raw = toml::to_string(&config).unwrap();
        let parsed: Config = toml::from_str(&raw).unwrap();
        assert_eq!(parsed.current_theme, "default");
    }

    #[test]
    fn base64_decode_ignores_whitespace() {
        let encoded = "dGhlbWUgY29udGVudA==";
        assert_eq!(base64_decode(encoded).unwrap(), "theme content");
    }
}
