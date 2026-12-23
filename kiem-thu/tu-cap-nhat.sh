#!/bin/bash
# Thử tự cập nhật thật trên máy: bản 0.0.1 tự lên 0.0.2 qua máy chủ nội bộ; tệp bị sửa phải bị từ chối.
# Dùng khoá THỬ tạo mới mỗi lần, không liên quan khoá phát hành.
set -euo pipefail
cd "$(dirname "$0")/.."; . ./moi-truong.sh
T=$(mktemp -d "${TMPDIR:-/tmp}/sk-cn.XXXX"); T=$(cd "$T" && pwd -P); trap 'kill ${SV:-0} 2>/dev/null || true; rm -rf "$T"' EXIT
CONG=$((20000 + RANDOM % 20000)); cd app
export NO_PROXY=127.0.0.1 no_proxy=127.0.0.1 TAURI_SIGNING_PRIVATE_KEY_PASSWORD=thu APPLE_SIGNING_IDENTITY=-
npx tauri signer generate -p thu -w "$T/k" --ci >/dev/null 2>&1
export TAURI_SIGNING_PRIVATE_KEY="$(cat "$T/k")"
npm run build >/dev/null
for v in 0.0.1 0.0.2; do
  printf '{"version":"%s","identifier":"click.hoaiphuong.sokenh.thu","plugins":{"updater":{"pubkey":"%s","endpoints":["http://127.0.0.1:%s/latest.json"],"dangerousInsecureTransportProtocol":true}}}' $v "$(cat "$T/k.pub")" $CONG > "$T/$v.json"
  # Tự ghép .app thay cho "tauri build": lệnh đó cần FSEvents, không chạy được trong hộp cát của AI.
  (cd .. && TAURI_CONFIG="$(cat "$T/$v.json")" cargo build -p so-kenh --features tu-thu,tauri/custom-protocol) > "$T/$v.log" 2>&1 || { tail -30 "$T/$v.log"; exit 1; }
  G="$T/$v/So Kenh.app/Contents"; mkdir -p "$G/MacOS" "$G/Resources"
  cp ../target/debug/so-kenh "$G/MacOS/"; cp src-tauri/icons/icon.icns "$G/Resources/"
  printf '<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>so-kenh</string><key>CFBundleIdentifier</key><string>click.hoaiphuong.sokenh.thu</string><key>CFBundleName</key><string>So Kenh</string><key>CFBundlePackageType</key><string>APPL</string><key>CFBundleShortVersionString</key><string>%s</string><key>CFBundleIconFile</key><string>icon.icns</string></dict></plist>' $v > "$G/Info.plist"
  codesign -s - --force "$T/$v/So Kenh.app" 2>/dev/null
  COPYFILE_DISABLE=1 tar czf "$T/$v/So Kenh.app.tar.gz" -C "$T/$v" "So Kenh.app"
  npx tauri signer sign -p thu -k "$TAURI_SIGNING_PRIVATE_KEY" "$T/$v/So Kenh.app.tar.gz" > "$T/ky.log" 2>&1 || { tail -5 "$T/ky.log"; exit 1; }
done
mkdir "$T/sv" "$T/may"; cp -R "$T/0.0.1/So Kenh.app" "$T/may/"; cp "$T/0.0.2/So Kenh.app.tar.gz" "$T/sv/ban.tar.gz"
printf '{"version":"0.0.2","notes":"thu","platforms":{"darwin-aarch64":{"signature":"%s","url":"http://127.0.0.1:%s/ban.tar.gz"}}}' "$(cat "$T/0.0.2/So Kenh.app.tar.gz.sig")" $CONG > "$T/sv/latest.json"
python3 -m http.server $CONG --bind 127.0.0.1 -d "$T/sv" >/dev/null 2>&1 & SV=$!
sleep 1
export SK_THU_KHO="$T/kho.db"
A="$T/may/So Kenh.app"; ban() { /usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$A/Contents/Info.plist"; }
chay() { "$A/Contents/MacOS/so-kenh" 2>&1 & P=$!; (sleep 10; kill $P 2>/dev/null) & wait $P || echo "thoát $?"; }
cp "$T/sv/ban.tar.gz" "$T/that"; printf x >> "$T/sv/ban.tar.gz"
echo "== tệp bị sửa"; chay; echo "bản trên đĩa: $(ban)"; [ "$(ban)" = 0.0.1 ]
cp "$T/that" "$T/sv/ban.tar.gz"
echo "== tệp đúng"; chay | tee "$T/dung"; grep -q 'BAN 0.0.2 NHAN-KHOA true' "$T/dung"; echo "bản trên đĩa: $(ban)"; [ "$(ban)" = 0.0.2 ]
echo "== mở lại bản mới"; chay | tee "$T/cuoi"; grep -q 'BAN 0.0.2 DU-LIEU-TU Some("0.0.1")' "$T/cuoi"
echo "ĐẠT: tự cập nhật, dữ liệu còn nguyên, bản mới nhận được khoá"
