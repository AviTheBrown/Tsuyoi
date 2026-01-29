#[derive(Debug)]
pub struct InitError {
    pub message: String,
}

impl std::error::Error for InitError {}
impl std::fmt::Display for InitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Initialization Error: {}", self.message)
    }
}
