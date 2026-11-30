@echo off
rem ASCII-only launcher for build.ps1.
rem cmd.exe may decode non-ASCII batch lines with the active code page and
rem corrupt them (seen under 936/65001), so all Chinese output lives in the
rem PowerShell script. This file must stay 100%% ASCII.
setlocal EnableExtensions
set "SCRIPT=%~dp0build.ps1"

if not exist "%SCRIPT%" (
    echo [ERROR] build.ps1 was not found next to this file.
    echo         Expected: "%SCRIPT%"
    pause
    exit /b 1
)

where powershell.exe >nul 2>&1
if errorlevel 1 (
    echo [ERROR] powershell.exe was not found.
    echo         Windows PowerShell 5.1 or later is required.
    pause
    exit /b 1
)

set "FIRST=%~1"
if /I "%FIRST%"=="-h" goto :show_usage
if /I "%FIRST%"=="--help" goto :show_usage
if /I "%FIRST%"=="/?" goto :show_usage

powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT%" %*
exit /b %ERRORLEVEL%

:show_usage
rem PowerShell treats -h/--help as parameter names, so pass the literal "help".
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT%" help
exit /b %ERRORLEVEL%
