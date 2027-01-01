#!/usr/bin/env bash
# A Debian 12 arm64 machine, from empty to a passed gate.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ "$(uname -s)-$(uname -m)" != Linux-aarch64 ] || ! grep -q "^VERSION_CODENAME=bookworm$" /etc/os-release || ! sudo -n true; then
  echo "machine-arm.sh: only for arm64 Debian 12 with passwordless sudo" >&2
  exit 1
fi
channel=1.100.1
fork=0.103.0-6
snapshot=20261225T000000Z
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
export PATH=$CARGO_HOME/bin:$PATH LANG=C.UTF-8 RUSTUP_TOOLCHAIN=$channel CARGO_FORK_AUTO_UPDATE=0
# Sixteen links at once ran a 31 GB machine out of memory.
export CARGO_BUILD_JOBS=8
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
  curl -fsSL -o "$3" "$2"
  echo "$1  $3" | sha256sum -c -
}

at packages
# Debian's archive as it stood that day: it is signed, and every version in it stays.
sudo rm -rf target/apt
mkdir -p target/apt/lists/partial
for suite in "debian/$snapshot bookworm" "debian-security/$snapshot bookworm-security"; do
  echo "deb [check-valid-until=no signed-by=/usr/share/keyrings/debian-archive-keyring.gpg] http://snapshot.debian.org/archive/$suite main"
done >target/apt/debian.list
apt=(sudo DEBIAN_FRONTEND=noninteractive apt-get -q -o "Dir::Etc::SourceList=$PWD/target/apt/debian.list" -o Dir::Etc::SourceParts=/dev/null
  -o "Dir::State::Lists=$PWD/target/apt/lists")
"${apt[@]}" -o APT::Update::Error-Mode=any update
"${apt[@]}" install -y build-essential=12.9 pkg-config=1.8.1-1 git=1:2.39.5-0+deb12u3 curl=7.88.1-10+deb12u15 \
  python3=3.11.2-1+b1 libxkbcommon-x11-dev=1.5.0-1 libfontconfig-dev=2.14.1-4 xvfb=2:21.1.7-3+deb12u13 \
  libegl1=1.6.0-1 libgl1-mesa-dri=22.3.6-1+deb12u2
sudo rm -rf target/apt

at rust
# A cut-off rustup-init leaves rustup without the rest of its names.
whole() { for name in rustup rustc rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver; do [[ -x $CARGO_HOME/bin/$name ]] || return 1; done; }
other=$(command -v rustup || true)
if [[ -n $other && $other != "$CARGO_HOME/bin/rustup" ]]; then
  echo "machine-arm.sh: $other is not in $CARGO_HOME/bin; set CARGO_HOME to its folder's parent, or remove it" >&2
  exit 1
fi
if ! whole; then
  download a9c168dbea81a84671c6b7a5c1795cb0eb699020110d107ddfca427bd797e697 \
    https://static.rust-lang.org/rustup/archive/1.29.2/aarch64-unknown-linux-gnu/rustup-init target/rustup-init
  chmod +x target/rustup-init
  target/rustup-init -y --profile minimal --default-toolchain none
fi
rustup toolchain install "$channel" --profile minimal -c rustfmt,clippy -t wasm32-unknown-unknown --no-self-update

at cargo
# The pinned fork, or one of a later day.
fits() { [[ $(cargo --version) =~ \(([0-9a-f]{7,})\ ([0-9-]{10})\).*huacnlee/cargo ]] && [[ 50f80389b0479e134d39be6d42eb1a939731124b == "${BASH_REMATCH[1]}"* || ${BASH_REMATCH[2]} > 2026-12-25 ]]; }
if ! fits; then
  download 2b3d75ad820ff5968b0a817e7973ab2d94338662b6231d1746abf0edb4d53766 "https://github.com/huacnlee/cargo/releases/download/v$fork/cargo-$fork-aarch64-unknown-linux-gnu.tar.gz" target/cargo.tar.gz
  tar -xzf target/cargo.tar.gz -C target cargo
  rustup set auto-self-update disable
  # Renamed in, so a cut leaves the old one or the new.
  cp target/cargo "$CARGO_HOME/bin/cargo.new"
  mv -f "$CARGO_HOME/bin/cargo.new" "$CARGO_HOME/bin/cargo"
  fits
fi

at gate
unset WAYLAND_DISPLAY
# No Vulkan driver: Debian 12's lavapipe draws black, llvmpipe over OpenGL draws.
export VK_ICD_FILENAMES=/nonexistent.json
xvfb-run -a -s "-screen 0 1600x1200x24" cargo verify
