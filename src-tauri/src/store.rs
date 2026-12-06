//! Stockage local en fichiers JSON (pas de base de données).
//! Écriture atomique : fichier temporaire puis renommage.

use serde::{de::DeserializeOwned, Serialize};
use std::{fs, path::{Path, PathBuf}};

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { dir }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Charge un fichier ; absent → valeur par défaut.
    /// Illisible → le fichier est mis de côté (`.corrompu`), jamais supprimé.
    pub fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        let path = self.path(name);
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_else(|e| {
                eprintln!("[bekhol] {name} illisible ({e}), sauvegardé à part");
                let _ = fs::rename(&path, path.with_extension("json.corrompu"));
                T::default()
            }),
            Err(_) => T::default(),
        }
    }

    pub fn save<T: Serialize>(&self, name: &str, value: &T) -> Result<(), String> {
        write_atomic(&self.path(name), value)
    }
}

pub fn write_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Settings;

    fn temp_store(tag: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("bekhol-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        Store::new(dir)
    }

    #[test]
    fn roundtrip_and_missing_file() {
        let s = temp_store("rt");
        let d: Settings = s.load("settings.json");
        assert_eq!(d, Settings::default());
        let mut v = Settings::default();
        v.interval_minutes = 45;
        s.save("settings.json", &v).unwrap();
        let back: Settings = s.load("settings.json");
        assert_eq!(back.interval_minutes, 45);
    }

    #[test]
    fn corrupt_file_is_kept_aside() {
        let s = temp_store("corrupt");
        fs::write(s.path("settings.json"), "{ pas du json").unwrap();
        let v: Settings = s.load("settings.json");
        assert_eq!(v, Settings::default());
        assert!(s.path("settings.json.corrompu").exists());
    }
}
