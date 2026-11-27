param(
    [string]$Exe = (Join-Path $PSScriptRoot '..\..\prototipo\src-tauri\target\release\quimera.exe'),
    [string]$Salida = (Join-Path $PSScriptRoot 'mediciones-base-windows.json'),
    [string]$PerfilRaiz = (Join-Path $PSScriptRoot '..\..\work\p01-webview'),
    [int]$Repeticiones = 5,
    [int]$EsperaSegundos = 60
)

$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path -LiteralPath $Exe).Path
$nucleos = (Get-CimInstance Win32_Processor | Measure-Object NumberOfLogicalProcessors -Sum).Sum
$resultados = @()

function Obtener-Arbol([int]$raiz) {
    $todos = @(Get-CimInstance Win32_Process)
    $ids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($raiz)
    do {
        $previo = $ids.Count
        foreach ($p in $todos) {
            if ($ids.Contains([int]$p.ParentProcessId)) { [void]$ids.Add([int]$p.ProcessId) }
        }
    } while ($ids.Count -gt $previo)
    return @($todos | Where-Object { $ids.Contains([int]$_.ProcessId) })
}

function Muestra([int]$raiz) {
    $arbol = @(Obtener-Arbol $raiz)
    $partes = @($arbol | ForEach-Object {
        $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
        if ($p) {
            [pscustomobject]@{
                pid = $p.Id
                padre = $_.ParentProcessId
                nombre = $p.ProcessName
                private_bytes = [int64]$p.PrivateMemorySize64
                working_set_bytes = [int64]$p.WorkingSet64
                cpu_segundos = [double]$p.CPU
                hilos = [int]$p.Threads.Count
            }
        }
    })
    return [pscustomobject]@{
        fecha_utc = (Get-Date).ToUniversalTime().ToString('o')
        partes = $partes
        private_bytes_suma = [int64](($partes | Measure-Object private_bytes -Sum).Sum)
        working_set_bytes_suma = [int64](($partes | Measure-Object working_set_bytes -Sum).Sum)
        cpu_segundos_suma = [double](($partes | Measure-Object cpu_segundos -Sum).Sum)
        hilos_suma = [int](($partes | Measure-Object hilos -Sum).Sum)
    }
}

for ($i = 1; $i -le $Repeticiones; $i++) {
    $inicio = Get-Date
    $perfil = Join-Path $PerfilRaiz "corrida-$i"
    New-Item -ItemType Directory -Path $perfil -Force | Out-Null
    $perfilAnterior = $env:WEBVIEW2_USER_DATA_FOLDER
    try {
        $env:WEBVIEW2_USER_DATA_FOLDER = (Resolve-Path -LiteralPath $perfil).Path
        $proceso = Start-Process -FilePath $Exe -PassThru
    } finally {
        $env:WEBVIEW2_USER_DATA_FOLDER = $perfilAnterior
    }
    try {
        $ventanaMs = $null
        $limite = $inicio.AddSeconds(30)
        do {
            Start-Sleep -Milliseconds 100
            $proceso.Refresh()
            if ($proceso.MainWindowHandle -ne 0) {
                $ventanaMs = [math]::Round(((Get-Date) - $inicio).TotalMilliseconds)
                break
            }
        } while (-not $proceso.HasExited -and (Get-Date) -lt $limite)
        if (-not $ventanaMs) { throw "Repetición ${i}: no apareció una ventana en 30 s" }
        $restante = $inicio.AddSeconds($EsperaSegundos) - (Get-Date)
        if ($restante.TotalMilliseconds -gt 0) { Start-Sleep -Milliseconds $restante.TotalMilliseconds }
        $m1 = Muestra $proceso.Id
        if (-not @($m1.partes | Where-Object { $_.nombre -eq 'msedgewebview2' }).Count) {
            throw "Repetición ${i}: WebView2 no está en el árbol; medición inválida"
        }
        Start-Sleep -Seconds 10
        $m2 = Muestra $proceso.Id
        $cpu = [math]::Round(100 * ($m2.cpu_segundos_suma - $m1.cpu_segundos_suma) / (10 * $nucleos), 3)
        $resultados += [pscustomobject]@{
            repeticion = $i
            arranque_ventana_ms = $ventanaMs
            cpu_reposo_porcentaje_total_10s = $cpu
            muestra_60s = $m1
            muestra_70s = $m2
        }
    } finally {
        $arbol = @(Obtener-Arbol $proceso.Id)
        foreach ($p in ($arbol | Sort-Object ProcessId -Descending)) {
            Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
        }
        Start-Sleep -Seconds 2
    }
}

$salidaDatos = [pscustomobject]@{
    exe = $Exe
    sha256 = (Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash
    commit = (git -C (Join-Path $PSScriptRoot '..\..') rev-parse HEAD)
    so = (Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,OSArchitecture)
    cpu = @(Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors)
    ram_bytes = [int64]((Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum)
    repeticiones = $resultados
}
$salidaDatos | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $Salida -Encoding utf8
Write-Output $Salida
