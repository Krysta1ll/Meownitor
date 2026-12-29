#!/bin/bash
# Takes the engine of 字景 (meowpuut-vista, MIT, no dependencies) from Core's branch `next` as it is committed. engine/ is a copy: never edit it here.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; core="${1:?sync-engine.sh <checkout of Meowpuut-Core> [ref]}"; ref="${2:-next}"
new="$(mktemp -d)"; git -C "$core" archive "$ref" crates/meowpuut-vista/src crates/meowpuut-vista/assets | tar -x -C "$new"
mkdir -p "$here/engine"; rsync -a --delete "$new/crates/meowpuut-vista/src" "$new/crates/meowpuut-vista/assets" "$here/engine/"
printf '[package]\nname = "meowpuut-vista"\nversion = "0.0.0"\nedition = "2021"\nlicense = "MIT"\n' > "$here/engine/Cargo.toml"
git -C "$core" rev-parse "$ref" > "$here/engine/REVISION"; echo "engine at $(cat "$here/engine/REVISION")"
