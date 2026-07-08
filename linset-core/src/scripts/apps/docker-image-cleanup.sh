#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Cleaning up Docker images and volumes"

if command -v docker &> /dev/null; then
    docker system prune -af --volumes
    echo "✓ Docker cleaned"
else
    echo "Docker is not installed."
fi
