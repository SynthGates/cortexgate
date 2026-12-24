# --enable-permit forwards owner-confirmed preflight to the signed manager.
# Requires Windows OpenSSH and PowerShell 7
#Requires -Version 7
$ErrorActionPreference = 'Stop'
$base = $env:CORTEXGATE_RELEASE_URL
if (!$base) { $base = 'https://github.com/SynthGates/CortexGate/releases/download' }
$tag = $env:CORTEXGATE_TAG
if (!$tag) { $tag = 'v8.0.0' }
if ($base -notmatch '^https://' -and $base -notmatch '^http://127\.0\.0\.1:\d+(/[-A-Za-z0-9._/]*)?$') { throw 'Release URL requires HTTPS' }
if ($tag -notmatch '^v[0-9A-Za-z.-]+$') { throw 'Invalid version' }
$arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture
$target = switch ($arch) {
    'X64' { 'windows-x86_64' }
    'Arm64' { 'windows-aarch64' }
    default { throw 'Unsupported CPU' }
}
$tmp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString()))
try {
    foreach ($name in 'SHA256SUMS','SHA256SUMS.sig','cortexgate.exe') {
        Invoke-WebRequest -Uri "$base/$tag/$target-$name" -OutFile "$tmp/$name"
    }
    Set-Content -Encoding ascii "$tmp/signers" 'cortex-release ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIPCH4ql8KASgCBW7DgdWTZa072HuwD/gAcdFU//C4gba'
    $verify = Start-Process -Wait -PassThru -NoNewWindow -FilePath "$env:SystemRoot/System32/OpenSSH/ssh-keygen.exe" -WorkingDirectory $tmp.FullName -ArgumentList '-Y verify -q -I cortex-release -n cortexgate-release-v1 -f signers -s SHA256SUMS.sig' -RedirectStandardInput "$tmp/SHA256SUMS"
    if ($verify.ExitCode -ne 0) { throw 'Invalid Ed25519 signature' }
    $lines = Get-Content "$tmp/SHA256SUMS"
    if ($lines[0] -cne "cortexgate-release-v1 $tag $target") { throw 'Wrong release' }
    $rows = @($lines | Where-Object { $_ -cmatch '^[a-f0-9]{64}  cortexgate\.exe$' })
    if ($rows.Count -ne 1 -or (Get-FileHash "$tmp/cortexgate.exe" -Algorithm SHA256).Hash -ne $rows[0].Substring(0,64)) { throw 'Invalid SHA-256' }
    & "$tmp/cortexgate.exe" setup --url $base --tag $tag @args
    if ($LASTEXITCODE -ne 0) { throw 'Installation failed' }
} finally {
    Remove-Item -Recurse -Force -LiteralPath $tmp.FullName
}
