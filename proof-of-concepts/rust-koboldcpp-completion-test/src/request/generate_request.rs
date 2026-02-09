use serde_json::json;
use crate::traits::ToModelRequestJson;

pub struct GenerateRequest {
    pub prompt: String,
    pub max_length: u32,
}

impl GenerateRequest {
    pub fn new(prompt: &str, max_length: u32) -> Self {
        Self {
            prompt: prompt.to_string(),
            max_length,
        }
    }
}

impl ToModelRequestJson for GenerateRequest {
    fn to_json(&self) -> serde_json::Value {
        json!({
            "prompt": self.prompt,
            "max_length": self.max_length
        })
    }
}
