@echo off
chcp 65001 >nul
title Bounce Tales - Diagnostico temporal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0Diagnostico-BounceTales.ps1"
