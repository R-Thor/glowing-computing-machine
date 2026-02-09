use serde_json::Value;

pub trait ToModelRequestJson {
    fn to_json(&self) -> Value;
}
