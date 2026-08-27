#!/usr/bin/env bash
# Spicetify update script for Linux/macOS
# Re-downloads the latest release and replaces the existing binary.
# Usage: ./scripts/update.sh  (or from anywhere: spicetify-update)

set -euo pipefail

REPO="spicetify/cli"
INSTALL_DIR="${SPICETIFY_DIR:-$HOME/.spicetify}"

echo "=== Spicetify Updater ==="

if [ ! -x "$INSTALL_DIR/spicetify" ]; then
  echo "Spicetify binary not found in $INSTALL_DIR. Run install.sh first." >&2
  exit 1
fi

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

RELEASE_JSON="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" -H "User-Agent: spicetify-installer")"
VERSION="$(printf '%s' "$RELEASE_JSON" | grep -o '"tag_name": *"[^"]*"' | head -n1 | sed 's/.*: *"//;s/"$//')"
CURRENT="$( "$INSTALL_DIR/spicetify" --version 2>/dev/null || echo "unknown" )"

echo "Current version : $CURRENT"
echo "Latest version  : $VERSION"

if [ "$CURRENT" = "$VERSION" ]; then
  echo "Already up to date."
  exit 0
fi

DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading ${ASSET}..."
curl -fSL "$DOWNLOAD_URL" -o "$TMP_DIR/$ASSET"
echo "Extracting..."
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"

# Replace binary.
if [ -f "$TMP_DIR/spicetify" ]; then
  mv "$TMP_DIR/spicetify" "$INSTALL_DIR/spicetify"
  chmod +x "$INSTALL_DIR/spicetify"
  echo "Updated to $VERSION."
else
  echo "Archive did not contain a 'spicetify' binary." >&2
  exit 1
fi

echo "Spicetify updated successfully!"