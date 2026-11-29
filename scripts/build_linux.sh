#!/usr/bin/env bash
# Builds Sp9ceVerb on Linux (CLAP, LV2 and VST3) through OpenPluginSDK's Linux
# packager (stripped, path-remapped, verified).
#   scripts/build_linux.sh              build dist/linux/Sp9ceVerb.{clap,lv2,vst3}
#   scripts/build_linux.sh --install    also copy into ~/.clap, ~/.lv2 and ~/.vst3
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=scripts/sdk_env.sh
. "$ROOT/scripts/sdk_env.sh"

INSTALL=0
FORMATS="clap,lv2,vst3"
OUT="$ROOT/dist/linux"
WORK="$ROOT/plugin/target/linux-build"

while [ $# -gt 0 ]; do
  case "$1" in
    --install) INSTALL=1; shift ;;
    --formats) FORMATS="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    --work-dir) WORK="$2"; shift 2 ;;
    *) echo "unknown option: $1" >&2; exit 1 ;;
  esac
done

find_vst3() {
  if [ -n "${VST3_SDK:-}" ] && [ -f "$VST3_SDK/public.sdk/source/main/linuxmain.cpp" ]; then
    (cd "$VST3_SDK" && pwd); return 0
  fi
  for base in "$ROOT/.." "$ROOT/../.." "$ROOT/../Dependencies" "$ROOT/../../Dependencies" "$ROOT/../SDKs" "$ROOT/../../SDKs" "$HOME/Dependencies" "$HOME/SDKs"; do
    for rel in vst3sdk clap-wrapper/build/cpm/vst3sdk; do
      [ -f "$base/$rel/public.sdk/source/main/linuxmain.cpp" ] && { (cd "$base/$rel" && pwd); return 0; }
    done
  done
  return 1
}

VST3_ARGS=()
case ",$FORMATS," in
  *,vst3,*)
    VST3_SDK="$(find_vst3)" || { echo "VST3 SDK not found; set VST3_SDK" >&2; exit 1; }
    VST3_ARGS=(--vst3-sdk "$VST3_SDK")
    ;;
esac

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/plugin/Cargo.toml" | head -1)"
mkdir -p "$OUT" "$WORK/.cargo"
OUT="$(cd "$OUT" && pwd)"
WORK="$(cd "$WORK" && pwd)"

# Cargo reads .cargo/config.toml from the working directory, supplying the SDK
# patches without modifying any file in the repository.
cat > "$WORK/.cargo/config.toml" <<EOF
[patch.crates-io]
openplugin = { path = '$SDK_DIR/crates/openplugin' }
goodlookindri-shell = { path = '$DRI_DIR/shell' }
EOF

(
  cd "$WORK"
  "$SDK_DIR/scripts/build_plugin_linux.sh" \
    --manifest-path "$ROOT/plugin/Cargo.toml" \
    --name Sp9ceVerb \
    --version "$VERSION" \
    --manufacturer OpenGrid \
    --ttl-bin sp9ceverb-lv2-ttl \
    --editor --tail --strip \
    --formats "$FORMATS" \
    "${VST3_ARGS[@]}" \
    --out "$OUT" \
    --work-dir "$WORK"
)

if [ -f "$OUT/Sp9ceVerb.lv2/Sp9ceVerb.so" ]; then
  if ! nm -D --defined-only "$OUT/Sp9ceVerb.lv2/Sp9ceVerb.so" | awk '{print $NF}' | grep -qx lv2ui_descriptor; then
    echo "missing export: Sp9ceVerb.lv2/Sp9ceVerb.so does not define lv2ui_descriptor" >&2
    exit 1
  fi
fi

if [ "$INSTALL" = 1 ]; then
  if [ -f "$OUT/Sp9ceVerb.clap" ]; then
    mkdir -p "$HOME/.clap"
    cp "$OUT/Sp9ceVerb.clap" "$HOME/.clap/"
    echo "installed $HOME/.clap/Sp9ceVerb.clap"
  fi
  if [ -d "$OUT/Sp9ceVerb.vst3" ]; then
    mkdir -p "$HOME/.vst3"
    rm -rf "$HOME/.vst3/Sp9ceVerb.vst3"
    cp -R "$OUT/Sp9ceVerb.vst3" "$HOME/.vst3/"
    echo "installed $HOME/.vst3/Sp9ceVerb.vst3"
  fi
  if [ -d "$OUT/Sp9ceVerb.lv2" ]; then
    mkdir -p "$HOME/.lv2"
    rm -rf "$HOME/.lv2/Sp9ceVerb.lv2"
    cp -R "$OUT/Sp9ceVerb.lv2" "$HOME/.lv2/"
    echo "installed $HOME/.lv2/Sp9ceVerb.lv2"
  fi
fi
