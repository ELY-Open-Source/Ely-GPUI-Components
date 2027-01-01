#!/usr/bin/env bash
# An x86_64 Linux machine without root or Docker, from empty to a passed gate inside AlmaLinux 8.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ "$(uname -s)-$(uname -m)" != Linux-x86_64 ] || [ "$(id -u)" = 0 ] || ! unshare --user --map-root-user true; then
  echo "machine-linux.sh: only for x86_64 Linux, as a plain user who may make user namespaces" >&2
  exit 1
fi
channel=1.100.1
# huacnlee/cargo 0.103.0-6, built here: its release binary needs glibc 2.34.
fork=50f80389b0479e134d39be6d42eb1a939731124b
image=8b469a3a78515e8a18ea8fc727e6a3679e1d0c5ba6f58d5b30be3d0d9b86cffe
root=$PWD/target/alma8
mkdir -p target
times=target/machine-linux.tsv
step='' started=''
now() { date -u +%FT%TZ; }
record() { [ -z "$step" ] || printf '%s\t%s\t%s\t%s\n' "$step" "$started" "$(now)" "$1" | tee -a "$times"; }
at() {
  record 0
  step=$1 started=$(now)
  echo "== $step $started"
}
trap 'record $?' EXIT

inside() { # root or user, command
  # shellcheck disable=SC2016
  unshare --user --map-root-user --mount --pid --fork bash -euo pipefail -c '
    root=$1 repo=$2 id=$3 who=$4; shift 4
    mkdir -p "$root$repo"
    mount -t proc proc "$root/proc"
    mount --rbind /dev "$root/dev"
    mount --bind /etc/resolv.conf "$root/etc/resolv.conf"
    mount --bind "$repo" "$root$repo"
    as=()
    [ "$who" = root ] || as=(--user --map-user="$id" --map-group="$id")
    exec unshare "${as[@]}" --root="$root" --wd="$repo" "$@"
  ' inside "$root" "$PWD" "$(id -u)" "$1" /usr/bin/env -i LANG=C.UTF-8 HOME=/home/ely \
    PATH=/opt/rh/gcc-toolset-15/root/usr/bin:/opt/cargo/bin:/usr/sbin:/usr/bin:/sbin:/bin \
    RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo RUSTUP_TOOLCHAIN="$channel" \
    CARGO_FORK_AUTO_UPDATE=0 CARGO_BUILD_JOBS=8 "${@:2}"
}

at image
if [ ! -e "$root/.packages" ]; then
  # A root whose packages did not finish is dropped whole, so a rerun starts as the first run did.
  unshare --user --map-root-user rm -rf "$root"
  mkdir "$root"
  python3 -I - "$image" "$root" <<'PY'
import hashlib, json, subprocess, sys, urllib.request

index, root = sys.argv[1:]
repository = "library/almalinux"
kinds = "application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json, " \
    "application/vnd.docker.distribution.manifest.list.v2+json, application/vnd.docker.distribution.manifest.v2+json"
with urllib.request.urlopen(
    f"https://auth.docker.io/token?service=registry.docker.io&scope=repository:{repository}:pull"
) as reply:
    token = json.load(reply)["token"]


def fetch(kind, digest):
    request = urllib.request.Request(
        f"https://registry-1.docker.io/v2/{repository}/{kind}/sha256:{digest}", headers={"Accept": kinds}
    )
    request.add_unredirected_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(request) as reply:
        data = reply.read()
    if hashlib.sha256(data).hexdigest() != digest:
        sys.exit(f"{kind} {digest}: the hash differs")
    return data


machine = next(
    entry["digest"] for entry in json.loads(fetch("manifests", index))["manifests"]
    if entry["platform"]["architecture"] == "amd64"
)
for layer in json.loads(fetch("manifests", machine.removeprefix("sha256:")))["layers"]:
    data = fetch("blobs", layer["digest"].removeprefix("sha256:"))
    unpacked = subprocess.run(["tar", "--no-same-owner", "-xpzf", "-", "-C", root], input=data)
    if unpacked.returncode:
        sys.exit(unpacked.returncode)
PY
  touch "$root/etc/resolv.conf"
fi

at packages
if [ ! -e "$root/.packages" ]; then
  # One group is mapped, so every group a package names is that one.
  inside root bash -euo pipefail -c '
    sed -i -E "s/^([^:]+:[^:]*):[0-9]+:/\1:0:/" /etc/group
    echo "ssh_keys:x:0:" >>/etc/group
    mapfile -t pins <scripts/machine-linux.rpms
    dnf install -y --enablerepo=powertools "${pins[@]}"
    rpm -qa --qf "%{NAME}-%{EPOCHNUM}:%{VERSION}-%{RELEASE}.%{ARCH}\n" >/tmp/installed
    sed -i /^gpg-pubkey-/d /tmp/installed
    LC_ALL=C sort -o /tmp/installed /tmp/installed
    diff scripts/machine-linux.rpms /tmp/installed
    alternatives --set python3 /usr/bin/python3.11
    mkdir -p /home/ely
    echo "ely:x:$1:$1::/home/ely:/bin/bash" >>/etc/passwd
    echo "ely:x:$1:" >>/etc/group
    touch /.packages
  ' packages "$(id -u)"
fi

at rust
inside user bash -euo pipefail -c '
  # A cut-off rustup-init leaves rustup without the rest of its names.
  whole() { for name in rustup rustc rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver; do [[ -x $CARGO_HOME/bin/$name ]] || return 1; done; }
  if ! whole; then
    curl -fsSL -o /tmp/rustup-init https://static.rust-lang.org/rustup/archive/1.29.2/x86_64-unknown-linux-gnu/rustup-init
    echo "5be191e8c70a5007074254cb74d78dbfdd25cd5a61c27de7b8e5410122ec24f4  /tmp/rustup-init" | sha256sum -c -
    chmod +x /tmp/rustup-init
    /tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain none
  fi
  rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal -c rustfmt,clippy -t wasm32-unknown-unknown --no-self-update
'

at cargo
inside user bash -euo pipefail -c '
  # The pinned fork, or one of a later day.
  fits() { [[ $(cargo --version) =~ \(([0-9a-f]{7,})\ ([0-9-]{10})\).*huacnlee/cargo ]] && [[ $1 == "${BASH_REMATCH[1]}"* || ${BASH_REMATCH[2]} > 2026-12-25 ]]; }
  if ! fits "$1"; then
    rustup set auto-self-update disable
    rustup toolchain install 1.100.0 --profile minimal --no-self-update
    CARGO_HOME=/tmp/fork-home rustup run 1.100.0 cargo install --locked --features all-static --root /tmp/fork \
      --git https://github.com/huacnlee/cargo --rev "$1" cargo
    rustup toolchain uninstall 1.100.0
    # Renamed in, so a cut leaves the old one or the new.
    cp /tmp/fork/bin/cargo "$CARGO_HOME/bin/cargo.new"
    mv -f "$CARGO_HOME/bin/cargo.new" "$CARGO_HOME/bin/cargo"
    fits "$1"
  fi
  rm -rf /tmp/fork /tmp/fork-home
' cargo "$fork"

at gate
# No Vulkan driver here: Alma's lavapipe draws black, llvmpipe over OpenGL draws.
inside user xvfb-run -a -s "-screen 0 1600x1200x24" cargo verify
