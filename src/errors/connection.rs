#[derive(Debug)]
pub struct ConnectionError {
    pub message: String,
}

impl core::error::Error for ConnectionError {}
impl core::fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Connection Error: {}", self.message)
    }
}
