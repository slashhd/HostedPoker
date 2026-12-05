#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
output=${1:-backend/target/packages}
target=x86_64-unknown-linux-musl
manifest=backend/Cargo.toml

npm --prefix frontend run build
export CC_x86_64_unknown_linux_musl=${CC_x86_64_unknown_linux_musl:-musl-gcc}
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=${CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER:-musl-gcc}
cargo build --locked --release --manifest-path "$manifest" --features portable-release --target "$target"

mkdir -p -- "$output"
output=$(cd -- "$output" && pwd)
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT

version=$(python3 - "$stage" "$target" "$manifest" <<'PY'
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

stage, target, manifest = Path(sys.argv[1]), sys.argv[2], sys.argv[3]
options = ["--locked", "--manifest-path", manifest]
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", *options, "--format-version", "1", "--filter-platform", target,
]))
backend = next(crate for crate in metadata["packages"] if crate["id"] == metadata["resolve"]["root"])
version = backend["version"]
if version != json.loads(Path("frontend/package.json").read_text())["version"]:
    raise SystemExit("Backend and frontend versions differ")

binary = Path(metadata["target_directory"]) / target / "release" / "openholdem-backend"
shutil.copy2(binary, stage / "openholdem")
licenses = stage / "licenses"
licenses.mkdir()
dependencies = subprocess.check_output([
    "cargo", "tree", *options, "--target", target, "--edges", "normal,build",
    "--prefix", "none", "--format", "{p}",
], text=True)
included = set(re.findall(r"^\S+ v\S+", dependencies, re.MULTILINE))
index = []
for crate in sorted(metadata["packages"], key=lambda item: (item["name"], item["version"])):
    name = crate["name"]
    release = crate["version"]
    if not crate["source"] or f"{name} v{release}" not in included:
        continue
    directory = Path(crate["manifest_path"]).parent
    notices = {path for path in directory.iterdir() if re.match(
        r"^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT|UNLICENSE)", path.name, re.IGNORECASE
    )}
    if crate["license_file"]:
        notices.add(directory / crate["license_file"])
    if not notices and release == "12.0.1" and name in {"ts-rs", "ts-rs-macros"}:
        notices.add(Path("scripts/licenses/ts-rs-12.0.1-LICENSE.txt"))
    if not notices:
        raise SystemExit(f"Missing license text for {name} {release}")
    destination = licenses / f"{name}-{release}"
    destination.mkdir()
    for path in notices:
        if path.is_dir():
            shutil.copytree(path, destination / path.name)
        else:
            shutil.copy2(path, destination / path.name)
    index.append(f"{name} {release} [{crate['license']}] {crate['repository'] or ''}")
(licenses / "backend.txt").write_text("\n".join(index) + "\n", encoding="utf-8")
print(version)
PY
)

mkdir -- "$stage/web" "$stage/deploy"
cp -r -- frontend/dist/index.html frontend/dist/assets "$stage/web/"
cp -- frontend/dist/.vite/license.md "$stage/licenses/frontend.md"
cp -- deploy/linux/openholdem.service deploy/linux/Caddyfile "$stage/deploy/"
cp -- deploy/linux/README.md "$stage/README.md"
archive="OpenHoldem-v${version}-linux-x64.tar.gz"
if [[ -e "$output/$archive" ]]; then
    printf 'Package already exists at %s\n' "$output/$archive" >&2
    exit 1
fi
tar -czf "$output/$archive" -C "$stage" .
(cd -- "$output" && sha256sum -- "$archive" > "$archive.sha256")
printf '%s\n' "$output/$archive" "$output/$archive.sha256"
