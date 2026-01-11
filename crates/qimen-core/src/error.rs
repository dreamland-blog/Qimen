#[derive(Debug, thiserror::Error)]
pub enum QimenError {
    #[error("OpenCV error: {0}")]
    OpenCV(String),
    #[error("IO error: {0}")]
    Io(String),
}
