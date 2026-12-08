# Builds the Microsoft Store package (MSIX). No certificate needed: Microsoft signs it.
# The identity below is public; it comes from Partner Center > BEKHOL > Product identity.
param(
  [string]$IdentityName = "CyrilCS.BEKHOL",
  [string]$Publisher = "CN=F52A2EB2-D9C5-4A65-BBE4-27BCBE20CED9",
  [string]$PublisherDisplayName = "CyrilCS",
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
$tauri = Split-Path $PSScriptRoot
$release = Join-Path $tauri "target\release"
$out = Join-Path $release "bundle\msix"
$stage = Join-Path $out "stage"

if (-not $SkipBuild) {
  Push-Location (Split-Path $tauri)
  try { npm run tauri build -- --no-bundle; if ($LASTEXITCODE) { throw "Build failed" } } finally { Pop-Location }
}

if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $stage "Assets") | Out-Null
Copy-Item (Join-Path $release "bekhol.exe") $stage

# Logos, resized from the app icon.
Add-Type -AssemblyName System.Drawing
$icon = [Drawing.Image]::FromFile((Join-Path $tauri "icons\icon.png"))
foreach ($logo in @{ StoreLogo = 50; Square44x44Logo = 44; Square150x150Logo = 150 }.GetEnumerator()) {
  $bmp = New-Object Drawing.Bitmap $logo.Value, $logo.Value
  $g = [Drawing.Graphics]::FromImage($bmp)
  $g.InterpolationMode = "HighQualityBicubic"
  $g.PixelOffsetMode = "HighQuality"
  $g.DrawImage($icon, 0, 0, $logo.Value, $logo.Value)
  $g.Dispose()
  $bmp.Save((Join-Path $stage "Assets\$($logo.Key).png"), [Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}
$icon.Dispose()

# The Store refuses versions starting with 0 and reserves the fourth number (must be 0).
# So the major number is always shifted by one: 0.1.1 -> 1.1.1.0, 1.0.0 -> 2.0.0.0.
$version = (Get-Content (Join-Path $tauri "tauri.conf.json") -Raw -Encoding UTF8 | ConvertFrom-Json).version
$v = [version]$version
$storeVersion = "$($v.Major + 1).$($v.Minor).$($v.Build).0"
$xml = Get-Content (Join-Path $PSScriptRoot "AppxManifest.xml") -Raw -Encoding UTF8
$values = @{ IDENTITY_NAME = $IdentityName; PUBLISHER = $Publisher; PUBLISHER_DISPLAY_NAME = $PublisherDisplayName; VERSION = $storeVersion }
foreach ($k in $values.Keys) { $xml = $xml.Replace("{{$k}}", [Security.SecurityElement]::Escape($values[$k])) }
[IO.File]::WriteAllText((Join-Path $stage "AppxManifest.xml"), $xml)

$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $makeappx) { throw "makeappx.exe not found: install the Windows SDK" }
$msix = Join-Path $out "BEKHOL_${version}_x64.msix"
& $makeappx.FullName pack /o /d $stage /p $msix
if ($LASTEXITCODE) { throw "makeappx failed" }
Write-Host "Package: $msix"
