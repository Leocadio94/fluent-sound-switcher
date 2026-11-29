# Renders the README banners from their SVGs. Needs Windows: the SVGs use Segoe UI, which
# GitHub's renderer lacks, so the README shows the PNGs.
$chrome = @(
    "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
    "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $chrome) { throw 'Edge or Chrome is required.' }

$dir = Resolve-Path (Join-Path $PSScriptRoot '..\assets\branding')
foreach ($svg in Get-ChildItem $dir -Filter 'banner-*.svg') {
    $png = [IO.Path]::ChangeExtension($svg.FullName, '.png')
    & $chrome --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 `
        --default-background-color=00000000 --window-size=1280,320 `
        "--screenshot=$png" ([Uri]$svg.FullName).AbsoluteUri | Out-Null
}
