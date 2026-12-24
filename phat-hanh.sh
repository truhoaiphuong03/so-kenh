#!/bin/bash
# Phát hành bản đang ở HEAD: ./phat-hanh.sh "ghi chú cho người dùng"
# CHI_MAC=1 ./phat-hanh.sh "…": chỉ phát hành cho Mac khi GitHub Actions không chạy được (tự chạy đủ bài kiểm trên máy trước); PC chưa thấy bản này.
# Bộ cài Windows lấy từ lượt GitHub Actions ĐẠT của đúng HEAD; ký cả hai bằng khoá trên máy này.
set -euo pipefail
cd "$(dirname "$0")"; . ./moi-truong.sh
GHI="${1:?thiếu ghi chú}"; R=truhoaiphuong03/so-kenh; P=truhoaiphuong03/so-kenh-phat-hanh; KHOA="$HOME/Projects/so-kenh-khoa/cap-nhat.key"; MAC="${CHI_MAC:-}"
[ -z "$(git status --porcelain -uno)" ] || { echo "Còn thay đổi chưa lưu"; exit 1; }
V=$(python3 -c 'import json;print(json.load(open("app/src-tauri/tauri.conf.json"))["version"])'); H=$(git rev-parse HEAD)
if [ -z "$MAC" ]; then
I=$(gh run list -R $R -L 20 --json databaseId,headSha,conclusion --jq "[.[]|select(.headSha==\"$H\" and .conclusion==\"success\")][0].databaseId // empty")
[ -n "$I" ] || { echo "GitHub Actions chưa đạt cho $H"; exit 1; }
fi
if gh release view "v$V" -R $P >/dev/null 2>&1; then echo "Bản $V đã phát hành, hãy tăng số bản"; exit 1; fi
D="$PWD/tam/phat-hanh-$V"; rm -rf "$D"; mkdir -p "$D/ra"
./dong-goi-mac.sh "$D/So Kenh.app"
if LC_ALL=C grep -a -q "$HOME" "$D/So Kenh.app/Contents/MacOS/so-kenh"; then echo "Bộ cài còn chứa đường dẫn riêng"; exit 1; fi
COPYFILE_DISABLE=1 tar czf "$D/ra/So-Kenh-$V-mac.app.tar.gz" -C "$D" "So Kenh.app"
[ -n "$MAC" ] || { gh run download "$I" -R $R -n so-kenh-windows -D "$D/win"; mv "$D/win/So Kenh_${V}_x64-setup.exe" "$D/ra/So-Kenh-$V-windows.exe"; }
for f in "$D"/ra/So-Kenh-*; do (cd app && npx tauri signer sign -p "" -f "$KHOA" "$f" >/dev/null 2>&1); [ -s "$f.sig" ] || { echo "Ký hỏng $f"; exit 1; }; done
V="$V" GHI="$GHI" D="$D/ra" P="$P" python3 - <<'PY'
import json,os,datetime
v,d,p=os.environ["V"],os.environ["D"],os.environ["P"]
def t(ten): return {"signature":open(f"{d}/{ten}.sig").read(),"url":f"https://github.com/{p}/releases/download/v{v}/{ten}"}
nen={"darwin-aarch64":t(f"So-Kenh-{v}-mac.app.tar.gz")}
if os.path.exists(f"{d}/So-Kenh-{v}-windows.exe"): nen["windows-x86_64"]=t(f"So-Kenh-{v}-windows.exe")
json.dump({"version":v,"notes":os.environ["GHI"],"pub_date":datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
 "platforms":nen},open(d+"/latest.json","w"),ensure_ascii=False)
PY
# Đăng nháp trước, đủ tệp mới mở ra, để app không bao giờ thấy bản thiếu tệp.
gh release create "v$V" -R $P --draft --title "Sổ Kênh $V" --notes "$GHI" "$D"/ra/So-Kenh-"$V"-mac.app.tar.gz $([ -n "$MAC" ] || echo "$D/ra/So-Kenh-$V-windows.exe") "$D/ra/latest.json" >/dev/null
gh release edit "v$V" -R $P --draft=false --latest >/dev/null
echo "ĐÃ PHÁT HÀNH $V${MAC:+ (chỉ Mac)}"
