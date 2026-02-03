use tokio;
mod errors;
use crate::errors::fatal::InitError;
use exn::{self, Exn};
use tsuyoi;

#[tokio::main]
async fn main() -> Result<(), Exn<InitError>> {
    if let Err(e) = tsuyoi::run().await {
        eprint!("Error: {}", e);
    }
    Ok(())
}
