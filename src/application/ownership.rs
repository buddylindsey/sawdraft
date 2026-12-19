//! Process-lifetime ownership of a stable name, independent of atomic file replacement.
use std::{
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
};

pub(crate) struct Ownership {
    pub target: PathBuf,
    // Closing the handle releases the OS lock, including on abnormal process exit.
    _lock: File,
    writing: std::sync::atomic::AtomicBool,
}

impl Drop for Ownership {
    fn drop(&mut self) {
        // Explicit unlock also releases an inherited Unix open-file-description
        // lock while a concurrently spawned child is still between fork and exec.
        // The final Arc owner reaches this point only after outstanding writes.
        let _ = self._lock.unlock();
    }
}

pub(crate) fn physical_target(path: &Path) -> Result<PathBuf, String> {
    crate::persistence::check_document_destination(path)?;
    let target = match path.canonicalize() {
        Ok(target) => Ok(target),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // A dangling file link must not be replaced as an ordinary new file.
            if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!(
                    "Resolve saved-file link {}: {error}",
                    path.display()
                ));
            }
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let parent = parent
                .canonicalize()
                .map_err(|e| format!("Destination folder {}: {e}", parent.display()))?;
            let name = path.file_name().ok_or("Choose a project file name")?;
            Ok(parent.join(name))
        }
        Err(error) => Err(format!("Resolve project {}: {error}", path.display())),
    }?;
    crate::persistence::check_document_destination(&target)?;
    Ok(target)
}

/// A reservation spans capture through completion, including delayed workers.
pub(super) struct WriteReservation(std::sync::Arc<Ownership>);
impl Drop for WriteReservation {
    fn drop(&mut self) {
        self.0
            .writing
            .store(false, std::sync::atomic::Ordering::Release);
    }
}

impl Ownership {
    pub(super) fn begin_write(self: &std::sync::Arc<Self>) -> Result<WriteReservation, String> {
        self.writing
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::Acquire,
                std::sync::atomic::Ordering::Relaxed,
            )
            .map_err(|_| {
                "This project file is still saving. Try again when saving finishes.".to_owned()
            })?;
        Ok(WriteReservation(self.clone()))
    }

    pub fn acquire(target: PathBuf) -> Result<Self, String> {
        let mut name = target.as_os_str().to_owned();
        name.push(".sawdraft-lock");
        // Never unlink this sidecar: removing it lets waiters lock a different inode.
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(PathBuf::from(name))
            .map_err(|e| format!("Protect project {}: {e}", target.display()))?;
        lock.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => format!("This project is already open in another SawDraft window: {}. Cancel or open a separate copy of the last saved snapshot; unsaved changes in the other window are not included.", target.display()),
            std::fs::TryLockError::Error(e) => format!("Protect project {}: {e}", target.display()),
        })?;
        Ok(Self {
            target,
            _lock: lock,
            writing: std::sync::atomic::AtomicBool::new(false),
        })
    }
}
