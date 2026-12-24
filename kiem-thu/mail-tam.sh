#!/bin/bash
# Thử đọc mail tạm trên trang thật: ./kiem-thu/mail-tam.sh ten@fviainboxes.com [giây]. Hộp đó phải có sẵn thư mã GIẢ.
set -euo pipefail
cd "$(dirname "$0")/.."; . ./moi-truong.sh
(cd app && npm run build >/dev/null)
export TAURI_CONFIG='{"identifier":"click.hoaiphuong.sokenh.thu"}'
cargo build -p so-kenh --features tu-thu,tauri/custom-protocol 2>&1 | grep -E "^error|warning: unused" || true
G="${2:-40}"; R=$(mktemp "${TMPDIR:-/tmp}/tam.XXXX")
SK_THU_TAM="$1" SK_THU_GIAY="$G" ./target/debug/so-kenh > "$R" 2>&1 & P=$!
# App treo thì vẫn dừng.
for _ in $(seq $((G + 15))); do kill -0 $P 2>/dev/null || break; sleep 1; done
kill $P 2>/dev/null && echo "TREO, đã dừng"; grep TAM "$R" | uniq | tail -5; rm -f "$R"
