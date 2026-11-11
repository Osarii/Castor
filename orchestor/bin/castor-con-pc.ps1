[CmdletBinding()]
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$ArgumentosCastor
)

$ErrorActionPreference = 'Stop'
$baseDir = Split-Path -Parent $PSScriptRoot

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    $cargoPath = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (-not (Test-Path -LiteralPath $cargoPath)) {
        throw 'No se encontró cargo en PATH ni en %USERPROFILE%\.cargo\bin.'
    }
    $cargoExe = $cargoPath
} else {
    $cargoExe = $cargo.Source
}

Push-Location $baseDir
try {
    $url = (& $cargoExe run --quiet -p fiber --bin castor-ollama-url).Trim()
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($url)) {
        throw 'No hay una URL de Ollama válida en el entorno ni en config.json.'
    }

    $env:CASTOR_OLLAMA = $url
    $castorBin = if ($env:CASTOR_BIN) { $env:CASTOR_BIN } else { 'castor-servidor' }
    & $castorBin @ArgumentosCastor
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
