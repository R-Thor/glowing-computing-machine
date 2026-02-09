# Rust KoboldCpp SDK (WIP)

This project is a clean, modular Rust client for interacting with a KoboldCpp text‑generation server. It is structured like a real SDK, with traits, request/response types, and a client module separated into clear layers.

The goal is to provide a narratable, extensible architecture that can grow into a full AI‑model SDK.

---

## Project Structure

src/
  main.rs
  client/
    mod.rs
    kobold_client.rs
  traits/
    mod.rs
    to_model_request_json.rs
    from_model_response_json.rs
  request/
    mod.rs
    generate_request.rs
  response/
    mod.rs
    generate_response.rs

This layout mirrors the structure used by real Rust SDKs (AWS, OpenAI, Stripe, etc.).  
Each layer has a single responsibility:

- traits/ → interface layer  
- request/ → request types  
- response/ → response types  
- client/ → HTTP orchestration  
- main.rs → application entry point  

---

## How It Works

### Traits  
Two traits define the core capabilities:

- ToModelRequestJson → converts a request struct into JSON  
- FromModelResponseJson → extracts text from a model response  

These traits allow any request/response type to plug into the client without changing the client code.

### Request Types  
GenerateRequest holds the prompt and generation parameters and implements ToModelRequestJson.

### Response Types  
GenerateResponse parses the JSON returned by KoboldCpp and implements FromModelResponseJson.

### Client  
KoboldClient sends requests to the KoboldCpp API using minreq and returns parsed responses.

---

## Example Usage

The main.rs file demonstrates a complete request/response cycle:

- create a client  
- build a request  
- send it  
- parse the response  
- print the model output  

This gives you a minimal but functional end‑to‑end example.

---

## Requirements

- Rust (stable)  
- A running KoboldCpp server with the HTTP API enabled  
- The minreq crate for lightweight HTTP requests  
- The serde and serde_json crates for JSON handling  

---

## Running the Example

cargo run

The program will:

- send a prompt to KoboldCpp  
- print the raw JSON response  
- print the extracted model text  

---

## Extending the SDK

This architecture is designed to scale. You can add:

- chat request/response types  
- embedding request/response types  
- streaming support  
- async client (reqwest)  
- error enums (thiserror)  
- multiple backends (OpenAI, LM Studio, Ollama)  

Just create new modules under request/ and response/ and implement the two traits.

---

## Status

This is an early but functional version of a Rust SDK for KoboldCpp.  
The structure is stable and ready for expansion.
