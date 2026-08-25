pub mod crypto;
pub mod error;
pub mod models;
pub mod telemetry;

pub use error::{PlatformError, Result};
pub use models::*;

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_models_serialization() {
        let task = ScraperTask {
            task_id: Uuid::new_v4(),
            target_url: "https://example.com".into(),
            parser_type: ParserType::NativeHttp,
            priority: TaskPriority::High,
            max_cpu_percent: 70,
            max_memory_mb: 256,
            timeout_seconds: 30,
            custom_headers: None,
            created_at: chrono::Utc::now(),
        };

        let serialized = serde_json::to_string(&task).expect("Serialization failed");
        assert!(serialized.contains("https://example.com"));

        let deserialized: ScraperTask =
            serde_json::from_str(&serialized).expect("Deserialization failed");
        assert_eq!(task.task_id, deserialized.task_id);
    }

    #[test]
    fn test_crypto_token_verification() {
        let secret = "super-secret-cluster-passphrase";
        let token = crypto::generate_node_token("node-01", secret);
        assert!(crypto::verify_token(&token, &token).is_ok());
        assert!(crypto::verify_token(&token, "wrong-token").is_err());
    }
}
