use std::{io, path::PathBuf};

use rand::TryRngCore;

#[derive(Debug)]
pub struct TemporaryDatabase {
    directory: PathBuf,
}

impl TemporaryDatabase {
    pub fn new() -> io::Result<Self> {
        let directory = std::env::temp_dir().join(format!(
            "openholdem-db-{}-{}",
            std::process::id(),
            rand::rngs::OsRng.try_next_u64().map_err(io::Error::other)?
        ));
        std::fs::create_dir(&directory)?;
        Ok(Self { directory })
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join("shared.sqlite3")
    }
}

impl Drop for TemporaryDatabase {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.directory) {
            eprintln!("temporary database cleanup failed: {error}");
        }
    }
}
