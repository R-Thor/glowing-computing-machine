use serde::Deserialize;
use crate::traits::FromModelResponseJson;

#[derive(Debug, Deserialize)]
pub struct GenerateResult {
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct GenerateResponse {
    pub results: Vec<GenerateResult>,
}

impl GenerateResponse {
    pub fn from_raw(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

impl FromModelResponseJson for GenerateResponse {
    fn first_text(&self) -> Option<&str> {
        self.results.first().map(|r| r.text.as_str())
    }
}
