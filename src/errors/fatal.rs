use thiserror::Error;

#[derive(Error, Debug)]
pub enum FatalError {
    #[error("Fatal error: {0}")]
    General(String),
}

#[derive(Error, Debug)]
#[error("Initialization Error: {message}")]
pub struct InitError {
    pub message: String,
}
