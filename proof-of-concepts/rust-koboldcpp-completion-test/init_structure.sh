#!/usr/bin/env bash

# Create directories
mkdir -p src/client
mkdir -p src/traits
mkdir -p src/request
mkdir -p src/response

# Create empty files
touch src/main.rs

touch src/client/mod.rs
touch src/client/kobold_client.rs

touch src/traits/mod.rs
touch src/traits/to_model_request_json.rs
touch src/traits/from_model_response_json.rs

touch src/request/mod.rs
touch src/request/generate_request.rs

touch src/response/mod.rs
touch src/response/generate_response.rs

echo "Rust SDK folder structure created (mkdir + touch only)."

# #!/usr/bin/env bash
#
# # Create directories
# mkdir -p src/client
# mkdir -p src/traits
# mkdir -p src/request
# mkdir -p src/response
#
# # Create files with tee (empty or with module declarations)
#
# tee src/main.rs >/dev/null <<'EOF'
# mod traits;
# mod request;
# mod response;
# mod client;
#
# fn main() {
#     // entry point
# }
# EOF
#
# tee src/client/mod.rs >/dev/null <<'EOF'
# pub mod kobold_client;
# EOF
#
# tee src/client/kobold_client.rs >/dev/null <<'EOF'
# // client implementation goes here
# EOF
#
# tee src/traits/mod.rs >/dev/null <<'EOF'
# pub mod to_model_request_json;
# pub mod from_model_response_json;
#
# pub use to_model_request_json::ToModelRequestJson;
# pub use from_model_response_json::FromModelResponseJson;
# EOF
#
# tee src/traits/to_model_request_json.rs >/dev/null <<'EOF'
# // trait definition goes here
# EOF
#
# tee src/traits/from_model_response_json.rs >/dev/null <<'EOF'
# // trait definition goes here
# EOF
#
# tee src/request/mod.rs >/dev/null <<'EOF'
# pub mod generate_request;
#
# pub use generate_request::GenerateRequest;
# EOF
#
# tee src/request/generate_request.rs >/dev/null <<'EOF'
# // request struct goes here
# EOF
#
# tee src/response/mod.rs >/dev/null <<'EOF'
# pub mod generate_response;
#
# pub use generate_response::GenerateResponse;
# EOF
#
# tee src/response/generate_response.rs >/dev/null <<'EOF'
# // response struct goes here
# EOF
#
# echo "Rust SDK folder structure created with tee."
