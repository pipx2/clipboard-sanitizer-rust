#!/usr/bin/env bash
set -euo pipefail

echo "=============================="
echo "  Clipboard Sanitizer Build"
echo "=============================="

# Step 1: Update dependencies
echo ">> Updating crates.io index and dependencies..."
cargo update

# Step 2: Build project
echo ">> Building project..."
cargo build

# Step 3: Run tests
echo ">> Running all tests..."
cargo test

echo "=============================="
echo "  Build & Test Complete ✅"
echo "=============================="
