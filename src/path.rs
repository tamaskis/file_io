use crate::error::{invalid_path, with_context};
use std::env::VarError;
use std::io;
use std::path::{Path, PathBuf};

/// Retrieves the user's home directory from the `$HOME` environment variable.
///
/// # Returns
///
/// Path to the user's home directory.
///
/// # Errors
///
/// Returns an error if the `$HOME` environment variable is not set or is not valid Unicode.
///
/// # Example
///
/// ```
/// use file_io::get_home;
///
/// let home: String = get_home()?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn get_home() -> io::Result<String> {
    std::env::var("HOME").map_err(|e| {
        let kind = match e {
            VarError::NotPresent => io::ErrorKind::NotFound,
            VarError::NotUnicode(_) => io::ErrorKind::InvalidData,
        };
        io::Error::new(
            kind,
            format!("Failed to read the HOME environment variable: {e}"),
        )
    })
}

/// Get the current working directory.
///
/// # Returns
///
/// Current working directory.
///
/// # Errors
///
/// Returns an error if the current directory cannot be determined.
///
/// # Example
///
/// ```
/// use file_io::get_cwd;
/// use std::path::PathBuf;
///
/// let cwd: PathBuf = get_cwd()?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn get_cwd() -> io::Result<PathBuf> {
    std::env::current_dir()
        .map_err(|e| with_context(e, "Failed to get the current working directory"))
}

/// Get the last component of a path (file or folder name).
///
/// # Arguments
///
/// * `path` - Path (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// The last component of the path.
///
/// # Errors
///
/// Returns an error if the last path component cannot be determined.
///
/// # Examples
///
/// ## File path
///
/// ```
/// use file_io::get_last_path_component;
///
/// let name = get_last_path_component("/some/path/to/file.txt")?;
/// assert_eq!(name, "file.txt");
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// ## Folder path
///
/// ```
/// use file_io::get_last_path_component;
///
/// let name = get_last_path_component("some/path/to/folder")?;
/// assert_eq!(name, "folder");
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn get_last_path_component<P: AsRef<Path>>(path: P) -> io::Result<String> {
    let path = path.as_ref();
    path.components()
        .next_back()
        .map(|comp| comp.as_os_str().to_string_lossy().into_owned())
        .ok_or_else(|| {
            invalid_path(format!(
                "Failed to get the last component of '{}'",
                path.display()
            ))
        })
}

/// Get the file name (including any extension).
///
/// # Arguments
///
/// * `path` - The path to the file (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// The file name (including any extension).
///
/// # Errors
///
/// Returns an error if the file name cannot be determined.
///
/// # Example
///
/// ```
/// use file_io::get_file_name;
///
/// let file_name = get_file_name("/some/path/to/file.txt")?;
/// assert_eq!(file_name, "file.txt");
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn get_file_name<P: AsRef<Path>>(path: P) -> io::Result<String> {
    let path = path.as_ref();
    path.file_name()
        .and_then(|s| s.to_str())
        .map(String::from)
        .ok_or_else(|| {
            invalid_path(format!(
                "Failed to get the file name of '{}'",
                path.display()
            ))
        })
}

/// Get the file stem (i.e. file name without its extension).
///
/// # Arguments
///
/// * `path` - The path to the file (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// The file stem (i.e. the file name without its extension).
///
/// # Errors
///
/// Returns an error if the file stem cannot be determined.
///
/// # Example
///
/// ```
/// use file_io::get_file_stem;
///
/// let file_stem = get_file_stem("/some/path/to/file.txt")?;
/// assert_eq!(file_stem, "file");
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn get_file_stem<P: AsRef<Path>>(path: P) -> io::Result<String> {
    let path = path.as_ref();
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(String::from)
        .ok_or_else(|| {
            invalid_path(format!(
                "Failed to get the file stem of '{}'",
                path.display()
            ))
        })
}

/// Get the file extension.
///
/// # Arguments
///     
/// * `path` - The path to the file (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// The file extension. If the file has no extension, or if the extension cannot be determined, this
/// function returns an empty string.
///
/// # Example
///
/// ```
/// use file_io::get_file_extension;
///
/// let file_extension = get_file_extension("/some/path/to/file.txt");
/// assert_eq!(file_extension, "txt");
/// ```
pub fn get_file_extension<P: AsRef<Path>>(path: P) -> String {
    path.as_ref()
        .extension()
        .and_then(|s| s.to_str())
        .map_or(String::new(), String::from)
}

/// Converts a path to a `PathBuf`.
///
/// # Arguments
///
/// * `path` - The path to convert (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// A `PathBuf` representation of the path.
///
/// # Examples
///
/// ## Using a string literal
///
/// ```
/// use file_io::to_path_buf;
/// use std::path::PathBuf;
///
/// let path: &str = "folder/subfolder_9/file.txt";
/// let path_buf: PathBuf = to_path_buf(path);
/// ```
///
/// ## Using a `Path` reference
///
/// ```
/// use file_io::to_path_buf;
/// use std::path::{Path, PathBuf};
///
/// let path: &Path = Path::new("folder/subfolder_10/file.txt");
/// let path_buf: PathBuf = to_path_buf(path);
/// ```
pub fn to_path_buf<P: AsRef<Path>>(path: P) -> PathBuf {
    path.as_ref().to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_cwd;
    use serial_test::serial;
    use temp_env::with_var;

    #[test]
    fn test_get_home() {
        with_var("HOME", Some("/tmp/test_home"), || {
            let home = get_home().unwrap();
            assert_eq!(home, "/tmp/test_home");
        });
    }

    #[test]
    #[serial]
    fn test_get_cwd() {
        assert_eq!(
            get_last_path_component(get_cwd().unwrap()).unwrap(),
            "file_io"
        );
    }

    #[test]
    fn test_get_last_path_component_str() {
        assert_eq!(
            get_last_path_component("/some/path/to/file.txt").unwrap(),
            "file.txt"
        );
        assert_eq!(
            get_last_path_component("some/path/to/file.txt").unwrap(),
            "file.txt"
        );
        assert_eq!(
            get_last_path_component("/some/path/to/folder/").unwrap(),
            "folder"
        );
        assert_eq!(
            get_last_path_component("/some/path/to/folder").unwrap(),
            "folder"
        );
        assert_eq!(
            get_last_path_component("some/path/to/folder/").unwrap(),
            "folder"
        );
        assert_eq!(
            get_last_path_component("some/path/to/folder").unwrap(),
            "folder"
        );
        assert_eq!(get_last_path_component("/file.txt").unwrap(), "file.txt");
        assert_eq!(get_last_path_component("file.txt").unwrap(), "file.txt");
        assert_eq!(get_last_path_component("/folder/").unwrap(), "folder");
        assert_eq!(get_last_path_component("/folder").unwrap(), "folder");
        assert_eq!(get_last_path_component("folder/").unwrap(), "folder");
        assert_eq!(get_last_path_component("folder").unwrap(), "folder");
    }

    #[test]
    fn test_get_last_path_component_other_type_spot_checks() {
        // Spot check with `String`.
        assert_eq!(
            get_last_path_component(String::from("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );

        // Spot check with `Path`.
        assert_eq!(
            get_last_path_component(Path::new("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );

        // Spot check with `PathBuf`.
        assert_eq!(
            get_last_path_component(PathBuf::from("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );
    }

    #[test]
    fn test_get_file_name_str() {
        assert_eq!(get_file_name("/some/path/to/file.txt").unwrap(), "file.txt");
        assert_eq!(get_file_name("some/path/to/file.txt").unwrap(), "file.txt");
        assert_eq!(get_file_name("/file.txt").unwrap(), "file.txt");
        assert_eq!(get_file_name("file.txt").unwrap(), "file.txt");
        assert_eq!(get_file_name("/some/path/to/file").unwrap(), "file");
        assert_eq!(get_file_name("some/path/to/file").unwrap(), "file");
        assert_eq!(get_file_name("/file").unwrap(), "file");
        assert_eq!(get_file_name("file").unwrap(), "file");
    }

    #[test]
    fn test_get_file_name_other_type_spot_checks() {
        // Spot check with `String`.
        assert_eq!(
            get_file_name(String::from("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );

        // Spot check with `Path`.
        assert_eq!(
            get_file_name(Path::new("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );

        // Spot check with `PathBuf`.
        assert_eq!(
            get_file_name(PathBuf::from("/some/path/to/file.txt")).unwrap(),
            "file.txt"
        );
    }

    #[test]
    fn test_get_file_stem_str() {
        assert_eq!(get_file_stem("/some/path/to/file.txt").unwrap(), "file");
        assert_eq!(get_file_stem("some/path/to/file.txt").unwrap(), "file");
        assert_eq!(get_file_stem("/file.txt").unwrap(), "file");
        assert_eq!(get_file_stem("file.txt").unwrap(), "file");
        assert_eq!(get_file_stem("/some/path/to/file").unwrap(), "file");
        assert_eq!(get_file_stem("some/path/to/file").unwrap(), "file");
        assert_eq!(get_file_stem("/file").unwrap(), "file");
        assert_eq!(get_file_stem("file").unwrap(), "file");
    }

    #[test]
    fn test_get_file_stem_other_type_spot_checks() {
        // Spot check with `String`.
        assert_eq!(
            get_file_stem(String::from("/some/path/to/file.txt")).unwrap(),
            "file"
        );

        // Spot check with `Path`.
        assert_eq!(
            get_file_stem(Path::new("/some/path/to/file.txt")).unwrap(),
            "file"
        );

        // Spot check with `PathBuf`.
        assert_eq!(
            get_file_stem(PathBuf::from("/some/path/to/file.txt")).unwrap(),
            "file"
        );
    }

    #[test]
    fn test_get_file_extension_str() {
        assert_eq!(get_file_extension("/some/path/to/file.txt"), "txt");
        assert_eq!(get_file_extension("some/path/to/file.txt"), "txt");
        assert_eq!(get_file_extension("/file.txt"), "txt");
        assert_eq!(get_file_extension("file.txt"), "txt");
        assert_eq!(get_file_extension("/some/path/to/file"), "");
        assert_eq!(get_file_extension("some/path/to/file"), "");
        assert_eq!(get_file_extension("/file"), "");
        assert_eq!(get_file_extension("file"), "");
    }

    #[test]
    fn test_get_file_extension_other_type_spot_checks() {
        // Spot check with `String`.
        assert_eq!(
            get_file_extension(String::from("/some/path/to/file.txt")),
            "txt"
        );

        // Spot check with `Path`.
        assert_eq!(
            get_file_extension(Path::new("/some/path/to/file.txt")),
            "txt"
        );

        // Spot check with `PathBuf`.
        assert_eq!(
            get_file_extension(PathBuf::from("/some/path/to/file.txt")),
            "txt"
        );
    }

    #[test]
    fn test_to_path_buf() {
        // Test with a `&str`.
        let path_str: &str = "folder/subfolder/file.txt";
        let path_buf: PathBuf = to_path_buf(path_str);
        assert_eq!(path_buf.to_str().unwrap(), path_str);

        // Test with a `String`.
        let path_string: String = String::from("folder/subfolder/file.txt");
        let path_buf: PathBuf = to_path_buf(path_string);
        assert_eq!(path_buf.to_str().unwrap(), "folder/subfolder/file.txt");

        // Test with a `Path`.
        let path: &Path = Path::new("folder/subfolder/file.txt");
        let path_buf: PathBuf = to_path_buf(path);
        assert_eq!(path_buf.to_str().unwrap(), "folder/subfolder/file.txt");

        // Test with a `PathBuf`.
        let path_buf_input: PathBuf = PathBuf::from("folder/subfolder/file.txt");
        let path_buf_output: PathBuf = to_path_buf(path_buf_input);
        assert_eq!(
            path_buf_output.to_str().unwrap(),
            "folder/subfolder/file.txt"
        );
    }

    #[test]
    fn test_get_home_not_set() {
        with_var("HOME", None::<&str>, || {
            assert_eq!(get_home().unwrap_err().kind(), io::ErrorKind::NotFound);
        });
    }

    #[test]
    fn test_path_component_errors() {
        for error in [
            get_last_path_component("").unwrap_err(),
            get_file_name("/").unwrap_err(),
            get_file_stem("/").unwrap_err(),
        ] {
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        }
    }
}
