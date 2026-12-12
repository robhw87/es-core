pub mod error;
pub use error::AppError;

#[cfg(test)]
mod tests {
    use super::AppError;
    use adapters::AppConfig;

    #[tokio::test]
    async fn setups() -> Result<(), AppError> {
        let config: AppConfig = AppConfig::new("../.env")?;
        println!("{:?}", config);
        Ok(())
    }
}
