use crate::error::with_context;
use std::io;
use std::path::{Path, PathBuf};

/// Lists the contents of a folder at the specified path.
///
/// # Arguments
///
/// * `path` - The path to the folder (can be a `&str`, [`String`], [`Path`], or [`PathBuf`]).
///
/// # Returns
///
/// Paths of the files and folders in the specified directory (in alphabetical order). Note that
/// folders are included in the list, but their contents are not recursively listed.
///
/// # Errors
///
/// Returns an error if the provided path is not a folder or if an error occurs while reading
/// the folder.
///
/// # Examples
///
/// ## Using a string literal
///
/// ```
/// use file_io::list_folder_contents;
/// use std::path::PathBuf;
///     
/// let contents: Vec<PathBuf> = list_folder_contents(".vscode")?;
///
/// assert_eq!(
///     contents,
///     vec![PathBuf::from(".vscode/extensions.json"), PathBuf::from(".vscode/settings.json")]
/// );
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// ## Using a `Path` reference
///
/// ```
/// use file_io::list_folder_contents;
/// use std::path::{Path, PathBuf};
///
/// let contents: Vec<PathBuf> = list_folder_contents(Path::new(".vscode"))?;
///
/// assert_eq!(
///    contents,
///    vec![PathBuf::from(".vscode/extensions.json"), PathBuf::from(".vscode/settings.json")]
/// );
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn list_folder_contents<P: AsRef<Path>>(path: P) -> io::Result<Vec<PathBuf>> {
    // Convert the input path to a Path reference.
    let path = path.as_ref();

    // Read the folder entries into a vector.
    let mut entries = std::fs::read_dir(path)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|e| e.path()))
                .collect::<io::Result<Vec<PathBuf>>>()
        })
        .map_err(|e| with_context(e, &format!("Failed to read folder '{}'", path.display())))?;

    // Sort the entries alphabetically.
    entries.sort();

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::save_string_to_file;
    use crate::test_utils::get_temp_dir_path;
    use tempfile::tempdir;

    #[test]
    fn test_list_folder_contents() {
        // Create a temporary directory to work in.
        let temp_dir = tempdir().unwrap();

        // Get the path to the temporary directory.
        let temp_dir_path = get_temp_dir_path(&temp_dir);

        // Create some test files and folders.
        save_string_to_file("Content 1", temp_dir_path.join("file1.txt")).unwrap();
        save_string_to_file("Content 2", temp_dir_path.join("file2.txt")).unwrap();
        save_string_to_file("Content 3", temp_dir_path.join("subfolder/file3.txt")).unwrap();

        // List the contents of the temporary directory.
        let contents = list_folder_contents(&temp_dir_path).unwrap();

        // Check that the contents are as expected.
        assert_eq!(
            contents,
            vec![
                temp_dir_path.join("file1.txt"),
                temp_dir_path.join("file2.txt"),
                temp_dir_path.join("subfolder")
            ]
        );
    }

    #[test]
    fn test_list_folder_contents_errors() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("file.txt");
        save_string_to_file("", &file_path).unwrap();
        let error = list_folder_contents(&file_path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
        let error = list_folder_contents(temp_dir.path().join("missing")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }
}
