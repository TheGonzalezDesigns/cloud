#!/bin/bash

# Install script for the cloud tool

set -e

echo "🔧 Building cloud tool..."
cargo build --release

echo "📋 Installing to ~/.local/bin..."
mkdir -p ~/.local/bin
cp target/release/cloud ~/.local/bin/

echo "🔍 Checking if ~/.local/bin is in PATH..."
if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
    echo "⚠️  ~/.local/bin is not in your PATH"
    echo "Add this to your shell config (.bashrc, .zshrc, etc.):"
    echo "export PATH=\"\$HOME/.local/bin:\$PATH\""
    echo ""
fi

echo "✅ Cloud tool installed successfully!"
echo ""
echo "🌟 Usage:"
echo "  export GEMINI_API_KEY=your_api_key_here"
echo "  cloud \"description of conversation\""
echo ""
echo "📖 Examples:"
echo "  cloud \"rust project setup\""
echo "  cloud \"crypto trading bot discussion\""
echo "  cloud --all \"that conversation about MCP servers\""
echo ""
echo "For help: cloud --help"