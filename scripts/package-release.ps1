param(
  [Parameter(Mandatory = $false)][string]$Binary = "target/release/whale.exe",
  [Parameter(Mandatory = $false)][string]$Target = "x86_64-pc-windows-msvc",
  [Parameter(Mandatory = $false)][string]$OutputDir = "dist"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

$VersionMatch = Select-String -Path "crates/codegen/xai-grok-pager-bin/Cargo.toml" -Pattern '^version = "([^"]+)"' | Select-Object -First 1
$Version = if ($env:WHALE_VERSION) {
  $env:WHALE_VERSION
} elseif ($VersionMatch) {
  $VersionMatch.Matches[0].Groups[1].Value
} else {
  $null
}
if (-not $Version) { throw "Could not resolve Whale version" }
if (-not (Test-Path -PathType Leaf $Binary)) { throw "Release binary is missing: $Binary" }

$Package = "whale-$Version-$Target"
$Staging = Join-Path ([System.IO.Path]::GetTempPath()) ("whale-package-" + [guid]::NewGuid())
$Root = Join-Path $Staging $Package
$BinDir = Join-Path $Root "bin"
$CompletionDir = Join-Path $Root "completions"
$DocsDir = Join-Path $Root "docs"
$PreviousWhaleHome = $env:WHALE_HOME

try {
  New-Item -ItemType Directory -Force $BinDir, $CompletionDir, $DocsDir, $OutputDir | Out-Null
  Copy-Item $Binary (Join-Path $BinDir "whale.exe")
  Copy-Item README.md, LICENSE, THIRD-PARTY-NOTICES, CHANGELOG.md, SECURITY.md $Root
  Copy-Item docs/INSTALL.md, docs/SECURITY-MODEL.md, docs/ARCHITECTURE.md $DocsDir

  foreach ($Shell in @("bash", "zsh", "fish", "powershell", "elvish")) {
    & $Binary completions $Shell | Out-File -Encoding utf8 (Join-Path $CompletionDir "whale.$Shell")
    if ($LASTEXITCODE -ne 0) { throw "Completion generation failed for $Shell" }
  }
  & $Binary --help | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Packaged --help smoke failed" }
  & $Binary version --json | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Packaged version smoke failed" }
  $env:WHALE_HOME = Join-Path $Staging "home"
  & $Binary models | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Packaged model catalog smoke failed" }
  $env:WHALE_BINARY = (Resolve-Path $Binary).Path
  & bash scripts/check-product-boundary.sh
  if ($LASTEXITCODE -ne 0) { throw "Product boundary check failed" }

  $Archive = Join-Path $OutputDir "$Package.zip"
  Compress-Archive -Path $Root -DestinationPath $Archive -Force
  $VerifyRoot = Join-Path $Staging "verify"
  Expand-Archive -Path $Archive -DestinationPath $VerifyRoot
  $ExtractedBinary = Join-Path $VerifyRoot "$Package/bin/whale.exe"
  if (-not (Test-Path -PathType Leaf $ExtractedBinary)) { throw "Archive is missing whale.exe" }
  & $ExtractedBinary --help | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Extracted --help smoke failed" }
  & $ExtractedBinary version --json | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Extracted version smoke failed" }
  $Hash = (Get-FileHash -Algorithm SHA256 $Archive).Hash.ToLowerInvariant()
  "$Hash  $(Split-Path -Leaf $Archive)" | Out-File -Encoding ascii "$Archive.sha256"
  Write-Output $Archive
}
finally {
  $env:WHALE_HOME = $PreviousWhaleHome
  Remove-Item Env:WHALE_BINARY -ErrorAction SilentlyContinue
  if (Test-Path $Staging) { Remove-Item -Recurse -Force $Staging }
}
