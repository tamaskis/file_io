use crate::error::with_context;
use crate::path::get_cwd;
use std::io;
use std::path::{Path, PathBuf};

/// A struct that changes the current working directory to a specified path.
///
/// When an instance of this struct goes out of scope (i.e. it is dropped), it automatically
/// restores the original current working directory. Use [`CdGuard::restore`]
/// to restore it explicitly and handle any error.
///
/// # Panics
///
/// Dropping an instance of this struct panics if the original current working directory cannot be
/// restored. If the thread is already panicking, a warning is printed to `stderr` instead.
#[must_use]
pub struct CdGuard {
    /// Path to the original current working directory ([`None`] once a restore has been attempted).
    original_cwd: Option<PathBuf>,
}

impl CdGuard {
    /// Constructor.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to change the current working directory to (can be a `&str`, [`String`],
    ///   [`Path`], or [`PathBuf`]).
    ///
    /// # Returns
    ///
    /// An instance of [`CdGuard`] that will restore the original directory when dropped.
    ///
    /// # Errors
    ///
    /// Returns an error if `path` does not exist or cannot be accessed.
    pub fn new<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let path = path.as_ref();
        let original_cwd = get_cwd()?;
        std::env::set_current_dir(path).map_err(|e| {
            with_context(
                e,
                &format!("Failed to change directory to '{}'", path.display()),
            )
        })?;
        Ok(Self {
            original_cwd: Some(original_cwd),
        })
    }

    /// Restores the original current working directory.
    ///
    /// Use this instead of dropping the guard to handle a failure without panicking.
    ///
    /// # Errors
    ///
    /// Returns an error if the original directory no longer exists or cannot be accessed. The
    /// current working directory is left unchanged, and the restore is not attempted again.
    ///
    /// # Example
    ///
    /// ```
    /// use file_io::{cd, get_cwd};
    ///
    /// let original_cwd_path = get_cwd()?;
    ///
    /// let guard = cd("src")?;
    /// guard.restore()?;
    ///
    /// assert_eq!(get_cwd()?, original_cwd_path);
    /// # Ok::<(), std::io::Error>(())
    /// ```
    pub fn restore(mut self) -> io::Result<()> {
        self.restore_original_cwd()
    }

    /// Restores the original current working directory if this has not been attempted yet.
    fn restore_original_cwd(&mut self) -> io::Result<()> {
        let Some(original_cwd) = self.original_cwd.take() else {
            return Ok(());
        };
        std::env::set_current_dir(&original_cwd).map_err(|e| {
            with_context(
                e,
                &format!(
                    "Failed to restore original directory '{}'",
                    original_cwd.display()
                ),
            )
        })
    }
}

// Restore the original directory when `cd` goes out of scope.
impl Drop for CdGuard {
    fn drop(&mut self) {
        if let Err(e) = self.restore_original_cwd() {
            // Panicking while already unwinding would abort the process, so only warn in that case.
            if std::thread::panicking() {
                eprintln!("{e}");
            } else {
                panic!("{e}");
            }
        }
    }
}

/// Change the current working directory.
///
/// This function works by creating a [`CdGuard`] instance. When the [`CdGuard`] instance goes out
/// of scope (i.e. when it is dropped), the original current working directory is automatically
/// restored. Use [`CdGuard::restore`] to restore it explicitly and handle any error, since dropping
/// the guard panics if the original directory cannot be restored.
///
/// # Arguments
///
/// * `path` - The path to change the current working directory to (can be a `&str`, [`String`],
///   [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// A [`CdGuard`] instance that will automatically restore the original current working directory
/// when it goes out of scope (i.e. when it is dropped).
///
/// # Errors
///
/// Returns an error if `path` does not exist or cannot be accessed.
///
/// # Example
///
/// ```
/// use file_io::{cd, get_cwd};
///
/// // Get the path to the original current working directory.
/// let original_cwd_path = get_cwd()?;
///
/// // Verify we are in the `file_io` directory.
/// assert!(original_cwd_path.ends_with("file_io"));
///
/// // Define the directory to change to.
/// let src_path = original_cwd_path.join("src");
///
/// // Enter a new scope.
/// {
///     // Change to the `src` directory within this limited scope.
///     let _cd = cd(&src_path)?;
///
///     // Verify the current directory has changed.
///     assert_eq!(get_cwd()?, src_path);
/// }
///
/// // Verify that outside the scope, we are back in the original directory.
/// assert_eq!(get_cwd()?, original_cwd_path);
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn cd<P: AsRef<Path>>(path: P) -> io::Result<CdGuard> {
    CdGuard::new(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::create::create_folder;
    use crate::path::to_path_buf;
    use crate::test_utils::get_temp_dir_path;
    use serial_test::serial;
    use tempfile::tempdir;

    #[test]
    #[serial]
    fn test_cd_without_scope() {
        // Get the path to the original current working directory.
        let original_cwd_path = get_cwd().unwrap();

        // Verify we are in the `file_io` directory.
        assert!(original_cwd_path.ends_with("file_io"));

        // Define the directory to change to.
        let src_path = original_cwd_path.join("src");

        // src directory path in different formats.
        let src_paths: Vec<Box<dyn AsRef<Path>>> = vec![
            Box::new(src_path.to_str().unwrap()),             // &str
            Box::new(src_path.to_str().unwrap().to_string()), // String
            Box::new(src_path.as_path()),                     // Path
            Box::new(src_path.clone()),                       // PathBuf
        ];

        // Test with all different path formats.
        for src_path in src_paths {
            // Get a reference to this path representation (i.e. "unbox").
            let src_path = src_path.as_ref();

            // Change to the `src` directory.
            let _cd = cd(src_path).unwrap();

            // Verify the current directory has changed.
            assert_eq!(get_cwd().unwrap(), to_path_buf(src_path));

            // Change back to the original directory.
            let _cd = cd(&original_cwd_path).unwrap();

            // Verify that we are back in the original directory.
            assert_eq!(get_cwd().unwrap(), original_cwd_path);
        }
    }

    #[test]
    #[serial]
    fn test_cd_with_scope() {
        // Get the path to the original current working directory.
        let original_cwd_path = get_cwd().unwrap();

        // Verify we are in the `file_io` directory.
        assert!(original_cwd_path.ends_with("file_io"));

        // Define the directory to change to.
        let src_path = original_cwd_path.join("src");

        // src directory path in different formats.
        let src_paths: Vec<Box<dyn AsRef<Path>>> = vec![
            Box::new(src_path.to_str().unwrap()),             // &str
            Box::new(src_path.to_str().unwrap().to_string()), // String
            Box::new(src_path.as_path()),                     // Path
            Box::new(src_path.clone()),                       // PathBuf
        ];

        // Test with all different path formats.
        for src_path in src_paths {
            // Get a reference to this path representation (i.e. "unbox").
            let src_path = src_path.as_ref();

            // Enter a new scope.
            {
                // Change to the `src` directory within this limited scope.
                let _cd = cd(src_path).unwrap();

                // Verify the current directory has changed.
                assert_eq!(get_cwd().unwrap(), to_path_buf(src_path));
            }

            // Verify that outside the scope, we are back in the original directory.
            assert_eq!(get_cwd().unwrap(), original_cwd_path);
        }
    }

    #[test]
    #[serial]
    fn test_cd_with_panic() {
        // Create a temporary directory to work in and get its path.
        let temp_dir = tempdir().unwrap();
        let temp_dir_path = get_temp_dir_path(&temp_dir);

        // Get the path to the original current working directory.
        let original_cwd_path = get_cwd().unwrap();

        // Create a folder within the temporary directory to move into.
        let new_cwd_path = temp_dir_path.join("subfolder");
        create_folder(&new_cwd_path).unwrap();

        // Catch the panic inside this scope.
        let result = std::panic::catch_unwind(|| {
            // Change to the new directory.
            let _cd = cd(&temp_dir).unwrap();

            // Ensure we changed into the new directory.
            assert_eq!(get_cwd().unwrap(), new_cwd_path);

            // Simulate failure.
            panic!("Simulated failure.");
        });

        // Make sure a panic actually occurred.
        assert!(result.is_err());

        // Ensure we are back in the original directory.
        assert_eq!(get_cwd().unwrap(), original_cwd_path);
    }

    #[test]
    #[serial]
    fn test_cd_error() {
        let original_cwd_path = get_cwd().unwrap();
        let temp_dir = tempdir().unwrap();
        let error = cd(temp_dir.path().join("missing")).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(get_cwd().unwrap(), original_cwd_path);
    }

    /// Changes into a new folder, then deletes the folder that the returned guard would restore.
    ///
    /// The first guard returned restores the directory that the test started in.
    fn get_unrestorable_guard(temp_dir: &tempfile::TempDir) -> (CdGuard, CdGuard) {
        let deleted_path = temp_dir.path().join("deleted");
        let new_path = temp_dir.path().join("new");
        create_folder(&deleted_path).unwrap();
        create_folder(&new_path).unwrap();
        let outer_guard = cd(&deleted_path).unwrap();
        let guard = cd(&new_path).unwrap();
        std::fs::remove_dir(&deleted_path).unwrap();
        (outer_guard, guard)
    }

    #[test]
    #[serial]
    fn test_restore() {
        let original_cwd_path = get_cwd().unwrap();
        let guard = cd(original_cwd_path.join("src")).unwrap();
        guard.restore().unwrap();
        assert_eq!(get_cwd().unwrap(), original_cwd_path);
    }

    #[test]
    #[serial]
    fn test_restore_error() {
        let temp_dir = tempdir().unwrap();
        let (_outer_guard, guard) = get_unrestorable_guard(&temp_dir);

        // This should return an error without the guard panicking when it is dropped.
        let error = guard.restore().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    #[serial]
    fn test_drop_panics_if_restore_fails() {
        let temp_dir = tempdir().unwrap();
        let (_outer_guard, guard) = get_unrestorable_guard(&temp_dir);
        assert!(std::panic::catch_unwind(|| drop(guard)).is_err());
    }

    #[test]
    #[serial]
    fn test_drop_does_not_abort_while_panicking() {
        let temp_dir = tempdir().unwrap();
        let (_outer_guard, guard) = get_unrestorable_guard(&temp_dir);
        let payload = std::panic::catch_unwind(|| {
            let _guard = guard;
            panic!("Simulated failure.");
        })
        .unwrap_err();

        // The original panic should be the one that propagates.
        assert_eq!(payload.downcast_ref::<&str>(), Some(&"Simulated failure."));
    }
}
