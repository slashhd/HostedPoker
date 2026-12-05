[CmdletBinding()]
param([string] $OutputDirectory = 'backend/target/packages')

$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$manifest = 'backend/Cargo.toml'

Push-Location -LiteralPath $repository
try {
    $metadataJson = & cargo metadata --locked --format-version 1 --manifest-path $manifest --filter-platform $target
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $metadata = ($metadataJson -join "`n") | ConvertFrom-Json
    $backend = $metadata.packages | Where-Object id -eq $metadata.resolve.root
    $frontend = Get-Content -LiteralPath 'frontend/package.json' -Raw | ConvertFrom-Json
    if ($backend.version -ne $frontend.version) { throw 'Backend and frontend versions differ.' }

    $output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
    $archiveName = "OpenHoldem-v$($backend.version)-windows-x64.zip"
    $archive = Join-Path $output $archiveName
    if (Test-Path -LiteralPath $archive) { throw "Package already exists at $archive" }

    & npm.cmd --prefix frontend run build
    if ($LASTEXITCODE -ne 0) { throw 'Frontend build failed.' }

    $savedFlags = $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS
    try {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
        & cargo build --locked --release --features portable-release --target $target --manifest-path $manifest
        if ($LASTEXITCODE -ne 0) { throw 'Windows release build failed.' }
    } finally {
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = $savedFlags
    }

    $targetDirectory = (Resolve-Path -LiteralPath $metadata.target_directory).Path
    $staging = Join-Path $targetDirectory ("windows-package-" + [Guid]::NewGuid().ToString('N'))
    $web = Join-Path $staging 'web'
    $licenses = Join-Path $staging 'licenses'
    New-Item -ItemType Directory -Path $web, $licenses, $output -Force | Out-Null
    try {
        $binary = Join-Path $targetDirectory "$target/release/openholdem-backend.exe"
        Copy-Item -LiteralPath $binary -Destination (Join-Path $staging 'openholdem.exe')
        Copy-Item -LiteralPath 'scripts/windows/Start OpenHoldem.cmd', 'scripts/windows/START-HERE.txt' -Destination $staging
        Copy-Item -LiteralPath 'frontend/dist/index.html', 'frontend/dist/assets' -Destination $web -Recurse
        Copy-Item -LiteralPath 'frontend/dist/.vite/license.md' -Destination (Join-Path $licenses 'frontend.md')

        $tree = & cargo tree --locked --manifest-path $manifest --target $target --edges normal,build --prefix none --format '{p}'
        if ($LASTEXITCODE -ne 0) { throw 'Cargo dependency listing failed.' }
        $included = @{}
        foreach ($line in $tree) {
            if ($line -match '^(\S+ v\S+)') { $included[$Matches[1]] = $true }
        }
        $notices = foreach ($crate in $metadata.packages | Sort-Object name, version) {
            if (-not $crate.source -or -not $included.ContainsKey("$($crate.name) v$($crate.version)")) { continue }
            $cratePath = Split-Path -Parent $crate.manifest_path
            $noticePath = Join-Path $licenses "$($crate.name)-$($crate.version)"
            $noticeFiles = @(Get-ChildItem -LiteralPath $cratePath | Where-Object {
                $_.Name -match '^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT|UNLICENSE)'
            })
            if ($crate.license_file) {
                $noticeFiles += Get-Item -LiteralPath (Join-Path $cratePath $crate.license_file)
            }
            if ($noticeFiles.Count -eq 0 -and $crate.name -in 'ts-rs', 'ts-rs-macros' -and $crate.version -eq '12.0.1') {
                $noticeFiles = @(Get-Item -LiteralPath 'scripts/licenses/ts-rs-12.0.1-LICENSE.txt')
            }
            if ($noticeFiles.Count -eq 0) { throw "Missing license text for $($crate.name) $($crate.version)." }
            New-Item -ItemType Directory -Path $noticePath | Out-Null
            $noticeFiles | Sort-Object FullName -Unique | ForEach-Object {
                Copy-Item -LiteralPath $_.FullName -Destination $noticePath -Recurse
            }
            "$($crate.name) $($crate.version) [$($crate.license)] $($crate.repository)"
        }
        $notices | Set-Content -LiteralPath (Join-Path $licenses 'backend.txt') -Encoding UTF8

        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::CreateFromDirectory($staging, $archive)
        $digest = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
        "$digest  $archiveName" | Set-Content -LiteralPath "$archive.sha256" -Encoding ASCII
        Write-Output $archive, "$archive.sha256"
    } finally {
        $resolvedStaging = (Resolve-Path -LiteralPath $staging).Path
        if ($resolvedStaging.StartsWith($targetDirectory + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
            Remove-Item -LiteralPath $resolvedStaging -Recurse -Force
        }
    }
} finally {
    Pop-Location
}
