#!/usr/bin/env bash
set -e
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

echo "==> Installing All Cloud Security Tools"

# awscli - AWS CLI
if command -v aws &>/dev/null; then
    echo "○  awscli already installed"
else
    if command -v pacman &>/dev/null; then
        install_pkg aws-cli
    elif command -v dnf &>/dev/null; then
        install_pkg awscli
    else
        curl -sL "https://awscli.amazonaws.com/awscli-exe-linux-x86_64.zip" -o /tmp/awscliv2.zip
        unzip -qo /tmp/awscliv2.zip -d /tmp
        sudo /tmp/aws/install
        echo "✓ awscli installed"
    fi
fi

# pacu - AWS exploitation framework
pip3 install pacu 2>/dev/null || aur_pkg pacu 2>/dev/null || echo "⚠ pacu: manual install"

# prowler - cloud security assessment
pip3 install prowler 2>/dev/null || aur_pkg prowler 2>/dev/null || echo "⚠ prowler: manual install"

# trivy - container/IaC scanner
if command -v trivy &>/dev/null; then
    echo "○  trivy already installed"
else
    if command -v pacman &>/dev/null; then
        install_pkg trivy
    else
        curl -sfL https://raw.githubusercontent.com/aquasecurity/trivy/main/contrib/install.sh | sh -s -- -b /usr/local/bin
        echo "✓ trivy installed"
    fi
fi

echo "✓ All cloud security tools installed"
