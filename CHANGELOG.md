# Changelog

## 0.2.0

1. **Breaking:** Functions that previously panicked on failure now return a `std::io::Result`. The error preserves the underlying `ErrorKind`, and its message includes the path and the underlying error.
1. **Breaking:** `copy_folder` and `list_folder_contents` now return an error if a folder entry cannot be read (previously, unreadable entries were silently skipped). As a result, `copy_folder` now fails if the source folder does not exist.
1. Added `CdGuard::restore` to restore the original directory explicitly and handle any error.
1. Dropping a `CdGuard` still panics if the original directory cannot be restored, but it now prints a warning to `stderr` instead if the thread is already panicking (previously, this aborted the process).
1. `replace_str_in_files` now includes the underlying error in the warnings it prints to `stderr`.

## 0.1.12

1. Updated `walkdir` dependency from `2.5.0` to `3.1.1`.
1. Removed unused `slab` dependency.
1. Updated `serial_test` dev dependency from `3.2.0` to `4.0.1`.
1. Updated `tempfile` dev dependency from `3.22.0` to `3.27.0`.
1. Added `#[must_use]` to `get_home` and `get_cwd`.
1. Paths in panic messages are no longer wrapped in an extra pair of double quotes.
1. `list_folder_contents` now includes the underlying I/O error in its panic message when it fails to read a folder.
1. Added `keywords` and `categories` to the package metadata.

## 0.1.11

1. Updated `tempfile` dev dependency from `3.20.0` to `3.22.0`.
1. Added `slab` dependency at `0.4.11` (since `0.4.10` is yanked).

## 0.1.10

1. Improved documentation.

## 0.1.9

1. Added `copy_folder`, `print_folder_tree`, and `list_folder_contents` functions.

## 0.1.8

1. Reduced the length of the printout to `stderr` when `replace_str_in_files` hits an error.

## 0.1.7

1. Updated `replace_str_in_files` to print a warning to `stderr` instead of `panicking` when it fails to write to a file.

## 0.1.6

1. Added `copy_file` and `delete_file` functions.

## 0.1.5

1. Added `get_file_extension`, `delete_folder`, and `to_path_buf` functions.
1. Updated the `cd` function to return a `CdGuard` which automatically restores the current working directory when it moves out of a scope.

## 0.1.4

1. Added `get_file_name` and `get_file_stem` functions.

## 0.1.3

1. Fixed all references to the GitHub repository after it was renamed from `file-io` to `file_io`.

## 0.1.2

1. Better error messages.

## 0.1.1

1. Fix README.

## 0.1.0

1. Initial release.