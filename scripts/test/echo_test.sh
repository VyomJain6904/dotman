#!/usr/bin/env bash
echo "==> Starting linset test script"
sleep 0.3
echo "==> Step 1: checking system"
uname -a
sleep 0.3
echo "==> Step 2: listing home"
ls -la ~ | head -5
sleep 0.3
echo "==> Step 3: checking shell"
echo "Shell: $SHELL"
echo "User:  $(whoami)"
sleep 0.3
echo "✓ Test completed successfully"
