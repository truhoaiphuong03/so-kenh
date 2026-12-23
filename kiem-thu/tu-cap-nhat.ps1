# Thử tự cập nhật trên Windows (chỉ chạy ở GitHub Actions: script cài app thật vào máy).
# Khoá THỬ tạo mới mỗi lần, không liên quan khoá phát hành.
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Chỉ chạy trên GitHub Actions' }
$goc = Split-Path $PSScriptRoot; Set-Location "$goc/app"
$T = Join-Path $env:RUNNER_TEMP 'sk'; New-Item -ItemType Directory "$T/sv" -Force | Out-Null
$cong = 38123
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = 'thu'
npx tauri signer generate -p thu -w "$T/k" --ci | Out-Null
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$T/k" -Raw
$pub = (Get-Content "$T/k.pub" -Raw).Trim()
foreach ($v in '0.0.1', '0.0.2') {
  @{ version = $v; identifier = 'click.hoaiphuong.sokenh.thu'; plugins = @{ updater = @{ pubkey = $pub; endpoints = @("http://127.0.0.1:$cong/latest.json"); dangerousInsecureTransportProtocol = $true } } } | ConvertTo-Json -Depth 6 | Set-Content "$T/$v.json"
  npx tauri build --debug --bundles nsis --features tu-thu --config "$T/$v.json"
  if ($LASTEXITCODE) { throw "build $v hỏng" }
  Copy-Item "$goc/target/debug/bundle/nsis/*_${v}_*" $T
}
$cai1 = Get-Item "$T/*_0.0.1_*-setup.exe"; $cai2 = Get-Item "$T/*_0.0.2_*-setup.exe"
@{ version = '0.0.2'; platforms = @{ 'windows-x86_64' = @{ signature = (Get-Content "$cai2.sig" -Raw).Trim(); url = "http://127.0.0.1:$cong/ban.exe" } } } | ConvertTo-Json -Depth 5 | Set-Content "$T/sv/latest.json"
$sv = Start-Process python -ArgumentList '-m', 'http.server', $cong, '--bind', '127.0.0.1', '-d', "$T/sv" -PassThru -WindowStyle Hidden
Start-Sleep 2
Start-Process $cai1 '/S' -Wait
$exe = "$env:LOCALAPPDATA/So Kenh/so-kenh.exe"
function Ban { (Get-Item $exe).VersionInfo.ProductVersion }
function Chay($ten) {
  $p = Start-Process $exe -PassThru -RedirectStandardOutput "$T/ra.txt" -RedirectStandardError "$T/loi.txt"
  if (-not $p.WaitForExit(60000)) { $p.Kill(); throw "$ten treo" }
  Write-Host "== $ten"; Get-Content "$T/ra.txt", "$T/loi.txt"
}
if ((Ban) -ne '0.0.1') { throw "cài đầu sai bản: $(Ban)" }
Copy-Item $cai2 "$T/sv/ban.exe"; Add-Content "$T/sv/ban.exe" 'x' -NoNewline
Chay 'tệp bị sửa'
if (-not (Select-String -Path "$T/ra.txt" -Pattern 'signature' -Quiet)) { throw 'không thấy lỗi chữ ký' }
Start-Sleep 5; if ((Ban) -ne '0.0.1') { throw 'tệp bị sửa vẫn được cài' }
Copy-Item $cai2 "$T/sv/ban.exe" -Force
Chay 'tệp đúng'
for ($i = 0; $i -lt 60 -and (Ban) -ne '0.0.2'; $i++) { Start-Sleep 1 }
Write-Host "bản trên đĩa: $(Ban)"
if ((Ban) -ne '0.0.2') { throw 'không lên được 0.0.2' }
Start-Sleep 3; Chay 'mở lại bản mới'
if (-not (Select-String -Path "$T/ra.txt" -Pattern 'BAN 0.0.2 KET-QUA Ok\(false\)' -Quiet)) { throw 'bản mới chạy không đúng' }
Stop-Process $sv; Write-Host 'ĐẠT: tự cập nhật Windows'
