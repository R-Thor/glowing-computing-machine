use crate::request::GenerateRequest;
use crate::response::GenerateResponse;

pub struct KoboldClient {
    pub base_url: String,
}

impl KoboldClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
        }
    }

    pub fn generate(&self, req: &GenerateRequest) -> Result<GenerateResponse, String> {
        let url = format!("{}/api/v1/generate", self.base_url);

        let response = minreq::post(&url)
        .with_json(&req.to_json())
        .map_err(|e| e.to_string())?
        .send()
        .map_err(|e| e.to_string())?;

        let raw = response.as_str().map_err(|e| e.to_string())?.to_string();

        println!("RAW JSON RESPONSE:\n{raw}\n");

        GenerateResponse::from_raw(&raw).map_err(|e| e.to_string())
    }
}
