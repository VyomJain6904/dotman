#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Cleaning up developer tool caches"

echo "Cleaning npm cache..."
rm -rf "$HOME/.npm/_cacache" || true

echo "Cleaning cargo registry..."
rm -rf "$HOME/.cargo/registry/cache" || true

echo "Cleaning go-build cache..."
rm -rf "$HOME/.cache/go-build" || true

echo "Cleaning pip cache..."
rm -rf "$HOME/.cache/pip" || true

echo "✓ Dev caches cleaned"
