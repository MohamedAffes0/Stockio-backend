//! Files kept on disk under `UPLOAD_DIR` and served at `/uploads`.

use std::{env, io, path::PathBuf};

use futures_util::future::join_all;
use tokio::fs;
use uuid::Uuid;

#[derive(Clone)]
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    pub fn from_env() -> Self {
        let root = env::var("UPLOAD_DIR").unwrap_or_else(|_| "uploads".into());
        Self { root: root.into() }
    }

    /// Tests write in a temporary directory.
    #[cfg(all(test, feature = "db-tests"))]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }

    /// Writes the files in parallel. `urls` receives those written, in the
    /// order of `files`, even on failure so that the caller can delete them.
    pub async fn save_all(
        &self,
        folder: &str,
        files: &[Vec<u8>],
        urls: &mut Vec<String>,
    ) -> io::Result<()> {
        // `join_all` lets every write finish, so none is left unreported.
        let results = join_all(files.iter().map(|file| self.save(folder, "webp", file))).await;

        let mut failure = None;
        for result in results {
            match result {
                Ok(url) => urls.push(url),
                Err(error) => failure = Some(error),
            }
        }
        failure.map_or(Ok(()), Err)
    }

    /// Writes a file under a unique name and returns its public URL.
    pub async fn save(&self, folder: &str, extension: &str, data: &[u8]) -> io::Result<String> {
        let dir = self.root.join(folder);
        fs::create_dir_all(&dir).await?;

        let name = format!("{}.{extension}", Uuid::new_v4());
        let path = dir.join(&name);
        if let Err(error) = fs::write(&path, data).await {
            // A partial file (disk full) must not stay behind.
            let _ = fs::remove_file(&path).await;
            return Err(error);
        }
        Ok(format!("/uploads/{folder}/{name}"))
    }

    /// Removes the files behind these URLs; failures are only logged.
    pub async fn delete_all(&self, urls: &[String]) {
        for url in urls {
            // External URLs (sample data) have no file here.
            let Some(relative) = url.strip_prefix("/uploads/") else {
                continue;
            };
            if let Err(error) = fs::remove_file(self.root.join(relative)).await {
                tracing::warn!(%error, %url, "failed to delete an upload");
            }
        }
    }
}
