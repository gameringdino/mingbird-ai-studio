use crate::model::AppData;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Disk {
    version: u32,
    data: AppData,
}

#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    data: AppData,
}

impl Store {
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        let data = if path.exists() {
            let text =
                fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            let disk: Disk = serde_json::from_str(&text)
                .map_err(|e| format!("parse {}: {e}", path.display()))?;
            if disk.version != 1 {
                return Err(format!("unsupported store version {}", disk.version));
            }
            disk.data
        } else {
            AppData::default()
        };
        let store = Self {
            path: path.clone(),
            data,
        };
        store.save()?;
        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn data(&self) -> &AppData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut AppData {
        &mut self.data
    }

    pub fn save(&self) -> Result<(), String> {
        let disk = Disk {
            version: 1,
            data: self.data.clone(),
        };
        let text = serde_json::to_string_pretty(&disk).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("json.tmp");
        let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }
}
