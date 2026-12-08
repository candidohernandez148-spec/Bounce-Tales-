$ErrorActionPreference = "Continue"
$Package = "com.candidohernandez.bouncetales"

if (-not (Get-Command adb -ErrorAction SilentlyContinue)) {
    Write-Host "No encuentro adb. Instala Android Platform Tools y agrega adb.exe al PATH." -ForegroundColor Red
    Read-Host "Presiona Enter para salir"
    exit 1
}

$Devices = & adb devices
if (($Devices -join [Environment]::NewLine) -notmatch "\sdevice(\s|$)") {
    Write-Host "No hay un telefono autorizado. Conecta el Samsung, activa Depuracion USB y acepta el permiso." -ForegroundColor Yellow
    $Devices | ForEach-Object { Write-Host $_ }
    Read-Host "Presiona Enter para salir"
    exit 1
}

$Desktop = [Environment]::GetFolderPath("Desktop")
$Stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$ReportPath = Join-Path $Desktop ("BounceTales-reporte-" + $Stamp + ".txt")
$LogPath = Join-Path $env:TEMP ("BounceTales-logcat-" + $Stamp + ".txt")
$ErrPath = Join-Path $env:TEMP ("BounceTales-adb-" + $Stamp + ".err")
$Capture = $null

try {
    Write-Host "Iniciando captura continua ANTES de abrir el juego..."
    # Captura en vivo: los registros sobreviven aunque Android mate el proceso del juego.
    $Capture = Start-Process -FilePath "adb" -ArgumentList @("logcat", "-b", "all", "-v", "threadtime") -PassThru -WindowStyle Hidden -RedirectStandardOutput $LogPath -RedirectStandardError $ErrPath
    Start-Sleep -Seconds 2

    $Lines = [System.Collections.Generic.List[string]]::new()
    $Lines.Add("BOUNCE TALES - INFORME TEMPORAL DE DIAGNOSTICO")
    $Lines.Add("Fecha: $(Get-Date -Format o)")
    $Lines.Add("Paquete: $Package")
    $Lines.Add("Metodo: captura continua iniciada antes de abrir el juego")
    $Lines.Add("")
    $Lines.Add("=== DISPOSITIVO ===")
    $Lines.Add(("Fabricante: " + ((& adb shell getprop ro.product.manufacturer 2>&1) -join " ")))
    $Lines.Add(("Modelo: " + ((& adb shell getprop ro.product.model 2>&1) -join " ")))
    $Lines.Add(("Android: " + ((& adb shell getprop ro.build.version.release 2>&1) -join " ")))
    $Lines.Add(("API: " + ((& adb shell getprop ro.build.version.sdk 2>&1) -join " ")))
    $Lines.Add("")
    $Lines.Add("=== ESTADO DEL PAQUETE ANTES DE ABRIR ===")
    $Lines.Add(((& adb shell dumpsys package $Package 2>&1) | Out-String))
    $Lines.Add("")
    $Lines.Add("=== INTENTO DE APERTURA ===")
    $Lines.Add(((& adb shell monkey -p $Package 1 2>&1) | Out-String))

    Write-Host "Esperando el resultado del arranque (hasta 20 segundos)..."
    $SeenPid = $false
    for ($i = 0; $i -lt 20; $i++) {
        $Pid = ((& adb shell pidof $Package 2>$null) -join "").Trim()
        if ($Pid) { $SeenPid = $true; break }
        Start-Sleep -Seconds 1
    }
    if ($SeenPid) {
        $Lines.Add("El proceso del juego llego a iniciarse. PID: $Pid")
        Write-Host "Proceso detectado. Si el juego se cierra, deja terminar la captura." -ForegroundColor Yellow
        Start-Sleep -Seconds 10
    } else {
        $Lines.Add("No se detecto un PID activo del juego despues del intento de apertura.")
        Start-Sleep -Seconds 5
    }

    $Lines.Add("")
    $Lines.Add("=== ACTIVIDAD ANDROID DESPUES DEL INTENTO ===")
    $Lines.Add(((& adb shell dumpsys activity activities 2>&1) | Out-String))
    $Lines.Add("")
    $Lines.Add("=== LOGCAT COMPLETO CAPTURADO EN VIVO ===")
    if (Test-Path $LogPath) {
        $Lines.Add((Get-Content -Raw -Path $LogPath))
    } else {
        $Lines.Add("No se genero el archivo de captura logcat.")
    }
    if (Test-Path $ErrPath) {
        $AdbErrors = Get-Content -Raw -Path $ErrPath
        if ($AdbErrors) {
            $Lines.Add("")
            $Lines.Add("=== ERRORES DEL PROCESO ADB ===")
            $Lines.Add($AdbErrors)
        }
    }

    $Lines | Set-Content -Path $ReportPath -Encoding UTF8
    try {
        Get-Content -Raw -Path $ReportPath | Set-Clipboard
        Write-Host ""
        Write-Host "INFORME COPIADO AL PORTAPAPELES." -ForegroundColor Green
    } catch {
        Write-Host "No pude copiar automaticamente; el archivo se guardo en el Escritorio." -ForegroundColor Yellow
    }
    Write-Host "Archivo: $ReportPath"
    Write-Host "Pega aqui el informe completo con Ctrl+V."
}
finally {
    if ($Capture -and -not $Capture.HasExited) {
        Stop-Process -Id $Capture.Id -Force -ErrorAction SilentlyContinue
    }
    Remove-Item $LogPath, $ErrPath -Force -ErrorAction SilentlyContinue
}

Read-Host "Presiona Enter para cerrar"
