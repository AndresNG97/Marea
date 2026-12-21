# Builds the zip that goes into a GitHub release: dist\Marea-windows-x64.zip
# It compiles in its own folder, so Marea can stay open meanwhile.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$dist = Join-Path $root 'dist'
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }

# Static runtime: works on computers without the Visual C++ redistributable.
# Remapped paths: the programs do not carry the folders of whoever compiled them.
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-Ctarget-feature=+crt-static'
    "--remap-path-prefix=$env:USERPROFILE=home"   # the last match wins, so the general one goes first
    "--remap-path-prefix=$(rustc --print sysroot)=rust"
    "--remap-path-prefix=$cargoHome=cargo"
    "--remap-path-prefix=$root=marea"
) -join [char]0x1f
# The same for the C code of the TLS library.
$env:CFLAGS = "/d1trimfile:$env:USERPROFILE\"
$env:CARGO_TARGET_DIR = Join-Path $root 'target\package'

Push-Location $root
try {
    cargo build --release --locked -p marea -p marea_engine
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
} finally { Pop-Location }

$folder = Join-Path $dist 'Marea'
New-Item -ItemType Directory -Force $folder | Out-Null
foreach ($file in 'marea.exe', 'marea-engine.exe') {
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR "release\$file") $folder -Force
}
# Nothing about the person or the computer that compiled it may travel inside.
foreach ($file in Get-ChildItem $folder -File) {
    $bytes = [IO.File]::ReadAllBytes($file.FullName)
    foreach ($encoding in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) {
        $text = $encoding.GetString($bytes)
        foreach ($private in "\$env:USERNAME\", "/$env:USERNAME/", $env:COMPUTERNAME) {
            if ($text.IndexOf($private, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$($file.Name) contains '$private'" }
        }
    }
}

$zip = Join-Path $dist 'Marea-windows-x64.zip'
# Not Compress-Archive: it writes backslashes, which other unzippers do not understand.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$stream = [IO.File]::Create($zip)
$archive = [IO.Compression.ZipArchive]::new($stream, [IO.Compression.ZipArchiveMode]::Create)
foreach ($file in Get-ChildItem $folder -File) {
    [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, "Marea/$($file.Name)") | Out-Null
}
$archive.Dispose()
$stream.Dispose()
Get-FileHash $zip -Algorithm SHA256 | Format-List Hash, Path
