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
$ReportPath = Join-Path $Desktop ("BounceTales-reporte-" + (Get-Date -Format "yyyyMMdd-HHmmss") + ".txt")
Write-Host "Preparando captura de diagnostico..."
& adb logcat -c
$Lines = [System.Collections.Generic.List[string]]::new()
$Lines.Add("BOUNCE TALES - INFORME TEMPORAL DE DIAGNOSTICO")
$Lines.Add("Fecha: $(Get-Date -Format o)")
$Lines.Add("Paquete: $Package")
$Lines.Add("")
$Lines.Add("=== DISPOSITIVO ===")
$Lines.Add(("Fabricante: " + ((& adb shell getprop ro.product.manufacturer 2>&1) -join " ")))
$Lines.Add(("Modelo: " + ((& adb shell getprop ro.product.model 2>&1) -join " ")))
$Lines.Add(("Android: " + ((& adb shell getprop ro.build.version.release 2>&1) -join " ")))
$Lines.Add(("API: " + ((& adb shell getprop ro.build.version.sdk 2>&1) -join " ")))
$Lines.Add("")
$Lines.Add("=== ESTADO DEL PAQUETE ===")
$Lines.Add(((& adb shell dumpsys package $Package 2>&1) | Out-String))
$Lines.Add("")
$Lines.Add("=== APERTURA DE LA APLICACION ===")
$Lines.Add(((& adb shell monkey -p $Package 1 2>&1) | Out-String))
Start-Sleep -Seconds 5
$Lines.Add("")
$Lines.Add("=== LOGCAT RECIENTE: ULTIMAS 6000 LINEAS, TODOS LOS BUFFERS ===")
$Log = & adb logcat -d -b all -v threadtime -t 6000 2>&1
$Lines.Add(($Log | Out-String))
$Lines | Set-Content -Path $ReportPath -Encoding UTF8
try {
    Get-Content -Raw -Path $ReportPath | Set-Clipboard
    Write-Host ""
    Write-Host "INFORME COPIADO AL PORTAPAPELES." -ForegroundColor Green
} catch {
    Write-Host "No pude copiar automaticamente; el archivo se guardo en el Escritorio." -ForegroundColor Yellow
}
Write-Host "Archivo: $ReportPath"
Write-Host "Vuelve aqui y pega el informe completo (Ctrl+V)."
Read-Host "Presiona Enter para cerrar"
