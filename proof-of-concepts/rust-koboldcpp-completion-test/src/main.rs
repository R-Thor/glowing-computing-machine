mod traits;
mod request;
mod response;
mod client;

use client::KoboldClient;
use request::GenerateRequest;

fn main() {
    let client = KoboldClient::new("http://host.containers.internal:20001");

    let req = GenerateRequest::new("Say hello from KoboldCpp.", 50);

    match client.generate(&req) {
        Ok(parsed) => {
            println!("PROMPT:\n{}\n", req.prompt);

            match parsed.first_text() {
                Some(text) => println!("MODEL RESPONSE:\n{text}\n"),
                None => println!("No text found in response."),
            }
        }
        Err(err) => eprintln!("Request failed: {err}"),
    }
}
