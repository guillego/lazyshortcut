API_SPEC := "https://developer.shortcut.com/api/rest/v3/shortcut.swagger.json"
OUTPUT_DIR := "shortcut_api"
PACKAGE_NAME := "shortcut_api"
API_VERSION := "v3"

# Default recipe
default:
    @just --list

# Generate Rust API client from OpenAPI spec
generate-api:
    @echo "Generating Rust API client from Shortcut OpenAPI spec..."
    @mkdir -p {{OUTPUT_DIR}}
    openapi-generator-cli generate \
        -i {{API_SPEC}} \
        -g rust \
        -o {{OUTPUT_DIR}} \
        --package-name {{PACKAGE_NAME}} \
        --additional-properties=packageVersion={{API_VERSION}} \
        --additional-properties=useSingleRequestParameter=true \
        --additional-properties=supportAsync=true

# Clean generated API code
clean-api:
    @echo "Cleaning generated API code..."
    @rm -rf {{OUTPUT_DIR}}

# Build the project
build:
    cargo build -p lazysc

# Run the project
run:
    cargo run -p lazysc

# Run clippy
clippy:
    cargo clippy --fix --allow-dirty --allow-staged

# Format the code
format:
    cargo fmt --verbose --all

# Install the lazysc binary
install:
    cargo install --path lazysc

# Run tests
test:
    cargo test 