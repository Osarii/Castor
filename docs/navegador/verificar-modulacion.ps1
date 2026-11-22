param([int]$MaxLineas = 950)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$paths = & git -C $repo ls-files --cached --others --exclude-standard -- navegador docs/navegador .github/workflows/navegador-host.yml
if ($LASTEXITCODE -ne 0) { throw 'No se pudo enumerar el workspace' }

$extensions = @('.rs', '.slint', '.toml', '.md', '.ps1', '.txt', '.json', '.yml', '.yaml')
$violations = @()
foreach ($relative in $paths) {
    if ($relative -eq 'navegador/Cargo.lock') { continue } # Formato único generado por Cargo.
    $full = Join-Path $repo $relative
    if (-not (Test-Path -LiteralPath $full -PathType Leaf)) { continue }
    if ([IO.Path]::GetExtension($full) -notin $extensions) { continue }
    $lines = [IO.File]::ReadAllLines($full).Length
    if ($lines -gt $MaxLineas) {
        $violations += "$relative ($lines líneas)"
    }
}
if ($violations.Count -gt 0) {
    throw "Archivos sobre $MaxLineas líneas: $($violations -join ', ')"
}
Write-Output "Modulación correcta: ningún archivo escrito a mano supera $MaxLineas líneas."
