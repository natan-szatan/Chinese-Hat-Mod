#!/usr/bin/env bash
# Spicetify installer for Linux and macOS
# Usage: curl -fsSL https://raw.githubusercontent.com/spicetify/cli/main/scripts/install.sh | sh

set -euo pipefail

REPO="spicetify/cli"
INSTALL_DIR="${SPICETIFY_DIR:-$HOME/.spicetify}"

echo "=== Spicetify Installer (Linux/macOS) ==="

# Detect architecture / OS.
OS="$(uname -s)"
ARCH="$(uname -m)"

case "${OS}-${ARCH}" in
  Linux-x86_64)  ASSET="spicetify-linux-x64.tar.gz" ;;
  Linux-aarch64|Linux-arm64) ASSET="spicetify-linux-arm64.tar.gz" ;;
  Darwin-x86_64) ASSET="spicetify-macos-x64.tar.gz" ;;
  Darwin-arm64)  ASSET="spicetify-macos-arm64.tar.gz" ;;
  *)
    echo "Unsupported platform: $OS-$ARCH" >&2
    exit 1
    ;;
esac

# Fetch latest release metadata.
echo "Fetching the latest release info..."
RELEASE_JSON="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" -H "User-Agent: spicetify-installer")"
VERSION="$(printf '%s' "$RELEASE_JSON" | grep -o '"tag_name": *"[^"]*"' | head -n1 | sed 's/.*: *"//;s/"$//')"
if [ -z "$VERSION" ]; then
  echo "Could not determine latest version." >&2
  exit 1
fi
echo "Latest version: $VERSION"

DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET}"

# Download and extract.
echo "Downloading ${ASSET}..."
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

curl -fSL "$DOWNLOAD_URL" -o "$TMP_DIR/$ASSET"
echo "Extracting..."
mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$ASSET" -C "$INSTALL_DIR"

# Ensure the binary is executable.
chmod +x "$INSTALL_DIR/spicetify" 2>/dev/null || true

# Add to PATH.
SHELL_RC=""
case "${SHELL:-}" in
  *zsh) SHELL_RC="$HOME/.zshrc" ;;
  *bash) SHELL_RC="$HOME/.bashrc" ;;
  *) SHELL_RC="$HOME/.profile" ;;
esac

if [ -n "$SHELL_RC" ] && ! grep -q "$INSTALL_DIR" "$SHELL_RC" 2>/dev/null; then
  echo "export PATH=\"$INSTALL_DIR:\$PATH\"" >> "$SHELL_RC"
  echo "Added '$INSTALL_DIR' to PATH in $SHELL_RC."
fi

echo
echo "Spicetify installed successfully!"
echo "Restart your shell, then run: spicetify --version"