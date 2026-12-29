use std::io::{Error, ErrorKind};

/// Adds a description of the failed operation to an I/O error, preserving its [`ErrorKind`].
///
/// # Arguments
///
/// * `error` - The underlying error.
/// * `context` - Description of the operation that failed (without trailing punctuation).
///
/// # Returns
///
/// An error with the message `"{context}: {error}"`.
pub(crate) fn with_context<E: Into<Error>>(error: E, context: &str) -> Error {
    let error = error.into();
    Error::new(error.kind(), format!("{context}: {error}"))
}

/// Creates an error indicating that a path does not have the requested component.
///
/// # Arguments
///
/// * `message` - The error message.
///
/// # Returns
///
/// An error with kind [`ErrorKind::InvalidInput`].
pub(crate) fn invalid_path(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
