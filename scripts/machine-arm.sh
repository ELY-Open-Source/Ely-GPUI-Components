#!/usr/bin/env bash
# A Debian or Ubuntu arm64 machine, from empty to a passed gate.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ "$(uname -s)-$(uname -m)" != Linux-aarch64 ] || ! command -v apt-get >/dev/null || ! sudo -n true; then
  echo "machine-arm.sh: only for arm64 Debian or Ubuntu with passwordless sudo" >&2
  exit 1
fi
channel=1.100.1
fork=0.103.0-5
export PATH=$HOME/.cargo/bin:$PATH LANG=C.UTF-8 RUSTUP_TOOLCHAIN=$channel CARGO_FORK_AUTO_UPDATE=0
# Sixteen links at once ran a 31 GB machine out of memory.
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-8}
mkdir -p target
times=target/machine-arm.tsv
step='' started=''
now() { date -u +%FT%TZ; }
record() { [ -z "$step" ] || printf '%s\t%s\t%s\t%s\n' "$step" "$started" "$(now)" "$1" | tee -a "$times"; }
at() {
  record 0
  step=$1 started=$(now)
  echo "== $step $started"
}
trap 'record $?' EXIT
download() { # sha256, address, file
  curl -fsSL --retry 3 -o "$3" "$2"
  echo "$1  $3" | sha256sum -c -
}

at packages
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q build-essential pkg-config git curl python3 \
  libxkbcommon-x11-dev libfontconfig-dev xvfb mesa-vulkan-drivers

at rust
if ! command -v rustup >/dev/null; then
  download a9c168dbea81a84671c6b7a5c1795cb0eb699020110d107ddfca427bd797e697 \
    https://static.rust-lang.org/rustup/archive/1.29.2/aarch64-unknown-linux-gnu/rustup-init target/rustup-init
  chmod +x target/rustup-init
  target/rustup-init -y --profile minimal --default-toolchain none
fi
rustup toolchain install "$channel" --profile minimal -c rustfmt,clippy -t wasm32-unknown-unknown --no-self-update

at cargo
forked() { [[ $(cargo --version) == *"huacnlee/cargo $fork,"* ]]; }
if ! forked; then
  download 28b6538bcccbd5bd2599fe255028a8d30695810066bf9af5e9a96af0c72c4e53 "https://github.com/huacnlee/cargo/releases/download/v$fork/cargo-$fork-aarch64-unknown-linux-gnu.tar.gz" target/cargo.tar.gz
  tar -xzf target/cargo.tar.gz -C target cargo
  rustup set auto-self-update disable
  mv target/cargo "$HOME/.cargo/bin/cargo"
  forked
fi

at gate
unset WAYLAND_DISPLAY
VK_ICD_FILENAMES=$(compgen -G '/usr/share/vulkan/icd.d/lvp_icd*.json')
export VK_ICD_FILENAMES
xvfb-run -a -s "-screen 0 1600x1200x24" cargo verify
