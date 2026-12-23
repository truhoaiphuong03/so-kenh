#!/bin/bash
# Tạo ban-thu/So Kenh.app để Owner mở thử trên máy này (ký tạm, không phát hành).
set -euo pipefail
cd "$(dirname "$0")"; . ./moi-truong.sh
(cd app && npm run build >/dev/null)
# Bỏ tên thư mục riêng của máy khỏi bộ cài, vì bộ cài được đăng công khai.
export RUSTFLAGS="--remap-path-prefix=$HOME=/nguon"
cargo build --release -p so-kenh --features tauri/custom-protocol
V=$(python3 -c 'import json;print(json.load(open("app/src-tauri/tauri.conf.json"))["version"])')
A="${1:-ban-thu/So Kenh.app}"; rm -rf "$A"; mkdir -p "$A/Contents/MacOS" "$A/Contents/Resources"
cp target/release/so-kenh "$A/Contents/MacOS/"; cp app/src-tauri/icons/icon.icns "$A/Contents/Resources/"
cat > "$A/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>so-kenh</string><key>CFBundleIdentifier</key><string>click.hoaiphuong.sokenh</string><key>CFBundleName</key><string>Sổ Kênh</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>$V</string><key>CFBundleVersion</key><string>$V</string><key>CFBundleIconFile</key><string>icon.icns</string><key>NSHighResolutionCapable</key><true/></dict></plist>
P
codesign -s - --force "$A" 2>/dev/null; codesign --verify --strict "$A"; du -sh "$A"
