#!/usr/bin/env sh
# Orbiter Harness one-line installer for macOS & Linux
# Installs the portable `orbiter-harness` binary + `orbiter` / `orb` CLI commands into ~/.local/bin
# Usage: curl -fsSL https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.sh | sh

set -eu

REPO="ZeroSkere/orbiter-harness"
BIN_DIR="${HOME}/.local/bin"
mkdir -p "$BIN_DIR"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin) OS_TAG="macos" ;;
  Linux)  OS_TAG="linux" ;;
  *)
    echo "Unsupported OS: $OS (use install.ps1 on Windows)"
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64) ARCH_TAG="x64" ;;
  arm64|aarch64) ARCH_TAG="arm64" ;;
  *) ARCH_TAG="$ARCH" ;;
esac

ASSET="orbiter-harness-${OS_TAG}-${ARCH_TAG}"
URL="https://github.com/${REPO}/releases/latest/download/${ASSET}"
DEST="${BIN_DIR}/orbiter-harness"

printf "\n  ORBITER HARNESS — Installing for %s (%s)...\n" "$OS_TAG" "$ARCH_TAG"

if curl -fsSL "$URL" -o "$DEST" 2>/dev/null; then
  chmod +x "$DEST"
  printf "  [1/3] Downloaded prebuilt binary to %s\n" "$DEST"
else
  printf "  [1/3] Prebuilt binary for %s-%s not in latest release; building from source via cargo...\n" "$OS_TAG" "$ARCH_TAG"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "  ERROR: Rust/cargo is required to build from source. Install from https://rustup.rs and re-run."
    exit 1
  fi
  cargo install --git "https://github.com/${REPO}.git" --bin orbiter-harness --locked --force
  CARGO_BIN="${CARGO_HOME:-$HOME/.cargo}/bin/orbiter-harness"
  if [ -f "$CARGO_BIN" ]; then
    cp "$CARGO_BIN" "$DEST"
    chmod +x "$DEST"
  fi
fi

printf "  [2/3] Creating global CLI wrappers (orbiter, orb)...\n"
cat > "${BIN_DIR}/orbiter" <<'EOF'
#!/usr/bin/env sh
if [ "$#" -eq 0 ]; then
  exec "$(dirname "$0")/orbiter-harness" cli --agent
else
  exec "$(dirname "$0")/orbiter-harness" "$@"
fi
EOF
chmod +x "${BIN_DIR}/orbiter"
cp "${BIN_DIR}/orbiter" "${BIN_DIR}/orb"
chmod +x "${BIN_DIR}/orb"

printf "  [3/3] Checking PATH...\n"
case ":${PATH}:" in
  *":${BIN_DIR}:"*) ;;
  *)
    for RC in "${HOME}/.zshrc" "${HOME}/.bashrc" "${HOME}/.profile"; do
      if [ -f "$RC" ] && ! grep -q "$BIN_DIR" "$RC" 2>/dev/null; then
        printf '\nexport PATH="%s:$PATH"\n' "$BIN_DIR" >> "$RC"
      fi
    done
    printf "  Added %s to your shell profile. Restart your shell or run: export PATH=\"%s:\$PATH\"\n" "$BIN_DIR" "$BIN_DIR"
    ;;
esac

printf "\n  Installed! Run:\n"
printf "    orbiter                                       # Launch Autonomous Coding-Agent CLI\n"
printf "    orbiter loop \"fix tests\" --until \"cargo test\"  # Persistent loop until verified\n"
printf "    orbiter web --open                            # Open Harness UI in browser\n\n"
