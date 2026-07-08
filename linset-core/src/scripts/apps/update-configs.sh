#!/bin/bash
source "$(dirname "$0")/../common.sh"
echo "==> Preparing to sync configs..."
# The main app.rs handles the actual configuration symlinking
# because it reads config_src and config_dst from the entry definitions.
# This script just serves as a placeholder for the menu action.
echo "✓ Configurations will be applied in the next step"
