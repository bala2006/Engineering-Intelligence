//! A private temporary directory that is removed together with its owner.

use std::fs::DirBuilder;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs, io, process};

pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new() -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let base = env::temp_dir();
        // macOS reaches this folder through a link. Windows tools reject resolved verbatim paths.
        let base = if cfg!(windows) {
            base
        } else {
            base.canonicalize()?
        };
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let count = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = base.join(format!("ei-{}-{count}-{nanos:x}", process::id()));
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.recursive(false).create(&path)?;
        Ok(Self(path))
    }
}

impl Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::Scratch;
    use std::fs;

    #[test]
    fn directories_are_distinct_and_removed_with_their_content() {
        let first = Scratch::new().unwrap();
        let second = Scratch::new().unwrap();
        assert_ne!(first.0, second.0);
        fs::write(first.join("file"), "content").unwrap();
        let path = first.to_path_buf();
        drop(first);
        assert!(!path.exists() && second.is_dir());
    }
}
