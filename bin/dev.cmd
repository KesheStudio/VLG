@echo off
setlocal enabledelayedexpansion

chcp 65001 >nul
title VLG One-Click Dev

for /F "tokens=1,2 delims=#" %%a in ('"prompt #$H#$E# & echo on & for %%b in (1) do rem"') do (
  set "ESC=%%b"
)
set "CYAN=%ESC%[36m"
set "RED=%ESC%[31m"
set "GREEN=%ESC%[32m"
set "YELLOW=%ESC%[33m"
set "RESET=%ESC%[0m"

set "CMD_PID="
for /f "tokens=*" %%a in ('powershell -NoProfile -Command "(Get-CimInstance Win32_Process -Filter ('ProcessId=' + $PID)).ParentProcessId" 2^>nul') do (
    set "CMD_PID=%%a"
)

set "GUARD_TITLE="
if not defined CMD_PID (
    set "GUARD_TITLE=VLG_Dev_%RANDOM%_%RANDOM%"
    title !GUARD_TITLE!
)

set "APP_DATA_DIR=%APPDATA%\cn.czgrzx.vlg"
set "GUARD_PS1=%TEMP%\vlg_guard_%RANDOM%_%RANDOM%.ps1"

(
  echo $ErrorActionPreference = 'SilentlyContinue'
  echo $cmdPid = '%CMD_PID%'
  echo $title  = '%GUARD_TITLE%'
  echo $target = '%APP_DATA_DIR%'
  echo while ^($true^) {
  echo   Start-Sleep -Seconds 1
  echo   $alive = $false
  echo   if ^($cmdPid -match '^[0-9]+$'^) {
  echo     if ^(Get-Process -Id ^[int^]$cmdPid -ErrorAction SilentlyContinue^) { $alive = $true }
  echo   } elseif ^($title^) {
  echo     $p = Get-Process -Name cmd -ErrorAction SilentlyContinue ^| Where-Object { $_.MainWindowTitle -like "*$title*" }
  echo     if ^($p^) { $alive = $true }
  echo   }
  echo   if ^(-not $alive^) { break }
  echo }
  echo Start-Sleep -Seconds 2
  echo Remove-Item -LiteralPath $target -Recurse -Force -ErrorAction SilentlyContinue
  echo Start-Sleep -Seconds 2
  echo Remove-Item -LiteralPath $target -Recurse -Force -ErrorAction SilentlyContinue
  echo Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
) > "%GUARD_PS1%"

powershell -NoProfile -Command "Start-Process -FilePath powershell -ArgumentList @('-NoProfile','-ExecutionPolicy','Bypass','-WindowStyle','Hidden','-File','%GUARD_PS1%') -WindowStyle Hidden" >nul 2>&1

set "ROOT=%~dp0.."
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"

set "TARGET=%~1"
set "DEVICE=%~2"

set "CODE=0"
set "MODE="
set "INTERACTIVE=0"
set "SDK_PATH="
set "ADB_PATH="

if "%TARGET%"=="" goto :InteractiveMenu
if /i "%TARGET%"=="-h" goto :ShowUsage
if /i "%TARGET%"=="--help" goto :ShowUsage
if /i "%TARGET%"=="help" goto :ShowUsage
if /i "%TARGET%"=="desktop" goto :TargetDone
if /i "%TARGET%"=="android" goto :TargetDone

echo %RED%[ERROR] Unknown parameter: %TARGET%%RESET%
echo.
goto :ShowUsage

:InteractiveMenu
set "INTERACTIVE=1"
echo   VLG One-Click Dev
echo   1. Desktop Dev - Windows app, Default
echo   2. Android Dev - Requires online device or emulator
echo.
set /p choice="Enter number and press Enter (Default = 1): "
if "!choice!"=="" set "choice=1"

if "!choice!"=="1" (
    set "TARGET=desktop"
    goto :TargetDone
)

if "!choice!"=="2" (
    set "TARGET=android"
    set /p DEVICE="Enter device ID or emulator name (Default = auto select): "
    goto :TargetDone
)

echo %RED%[ERROR] Invalid choice: !choice!%RESET%
if "%INTERACTIVE%"=="1" pause
exit /b 1

:TargetDone
if /i "%TARGET%"=="android" (
    set "MODE=android"
) else (
    set "MODE=desktop"
)

echo.
if "%MODE%"=="desktop" (
    echo Task: Desktop Dev
) else (
    echo Task: Android Dev
)
echo Project Directory: %ROOT%
echo Note: Script will compile packer, encrypt resources, then start dev mode.
echo.

call :WriteStep "[Check] Base environment: make / npm / cargo"
where make >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo %RED%[ERROR] make not found.%RESET%
    echo   Please install MSYS2 from https://www.msys2.org/ and run:
    echo     pacman -S --needed make
    echo   Add C:\msys64\ucrt64\bin to PATH, restart terminal and try again.
    set "CODE=1"
)
where npm >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo %RED%[ERROR] npm not found. Install Node.js LTS from https://nodejs.org/%RESET%
    set "CODE=1"
)
where cargo >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo %RED%[ERROR] cargo not found. Install Rust from https://rustup.rs/%RESET%
    set "CODE=1"
)
if %CODE%==0 echo   OK

if %CODE%==0 if "%MODE%"=="android" (
    echo [Check] Android environment: SDK / NDK / JDK / Devices / Symlink

    if defined ANDROID_HOME (
        set "SDK_PATH=%ANDROID_HOME%"
    ) else if defined ANDROID_SDK_ROOT (
        set "SDK_PATH=%ANDROID_SDK_ROOT%"
    ) else (
        set "SDK_PATH=%LOCALAPPDATA%\Android\Sdk"
    )

    if not exist "!SDK_PATH!" (
        echo %RED%[ERROR] Android SDK not found.%RESET%
        echo   Install Android Studio or set ANDROID_HOME env variable.
        set "CODE=1"
    ) else (
        set "NDK_PATH=!SDK_PATH!\ndk\27.2.12479018"
        if not exist "!NDK_PATH!" (
            echo %RED%[ERROR] NDK 27.2.12479018 not found at: !NDK_PATH!%RESET%
            echo   Open Android Studio -^> SDK Manager -^> SDK Tools
            echo   Ensure "NDK (Side by side)" version 27.2.12479018 is installed.
            set "CODE=1"
        )

        set "ADB_PATH=!SDK_PATH!\platform-tools\adb.exe"
        if not exist "!ADB_PATH!" (
            echo %RED%[ERROR] adb not found at: !ADB_PATH!%RESET%
            echo   Install Android SDK Platform-Tools from SDK Manager.
            set "CODE=1"
        )
    )

    if defined JAVA_HOME (
        if not exist "%JAVA_HOME%\bin\java.exe" (
            echo %RED%[ERROR] bin\java.exe not found in JAVA_HOME: %JAVA_HOME%%RESET%
            echo   Please install JDK 21 and set JAVA_HOME correctly.
            set "CODE=1"
        )
    ) else (
        where java >nul 2>&1
        if !ERRORLEVEL! neq 0 (
            echo %RED%[ERROR] java not found. Install JDK 21 and set JAVA_HOME.%RESET%
            set "CODE=1"
        )
    )

    if !CODE!==0 (
        set "HAS_DEVICE=0"
        for /f "skip=1 tokens=2" %%A in ('"!ADB_PATH!" devices 2^>nul') do (
            if "%%A"=="device" set "HAS_DEVICE=1"
        )

        if !HAS_DEVICE! equ 0 (
            echo %RED%[ERROR] No online Android devices found.%RESET%
            set "EMU_PATH=!SDK_PATH!\emulator\emulator.exe"
            if exist "!EMU_PATH!" (
                echo   Available emulators:
                for /f "tokens=*" %%B in ('"!EMU_PATH!" -list-avds 2^>nul') do (
                    if not "%%B"=="" echo     %%B
                )
                echo   Start one: ^"!EMU_PATH!^" -avd ^<name^>
            ) else (
                echo   No emulators found. Create one in Android Studio Device Manager.
            )
            echo   Or connect a phone: Enable USB debugging, allow auth, then run:
            echo     ^"!ADB_PATH!^" devices
            set "CODE=1"
        )
    )

    if !CODE!==0 (
        set "PROBE=%TEMP%\vlg-link-test-%RANDOM%"
        mklink /d "!PROBE!" "%TEMP%" >nul 2>&1
        if !ERRORLEVEL! equ 0 (
            rd "!PROBE!"
            echo   Symlink permission: OK
        ) else (
            echo %YELLOW%[Warning] Failed to create test symlink.%RESET%
            echo   Tauri requires symlinks for .so packaging. If build fails with
            echo   "Creation symbolic link is not allowed", follow README 9.3
            echo   or run this script as Administrator.
        )
    )
)

if %CODE% neq 0 goto :Fail

call :WriteStep "[1/3] Compiling resource packer in bin\resEncryption..."
pushd "%ROOT%\bin\resEncryption"
call make crypto
if %ERRORLEVEL% neq 0 (
    echo %RED%[ERROR] Packer compilation failed.%RESET%
    echo   Requires make, g++ C++17, OpenSSL, and pkg-config.
    echo   For Windows, use MSYS2 and run:
    echo     pacman -S --needed make mingw-w64-ucrt-x86_64-gcc mingw-w64-ucrt-x86_64-openssl mingw-w64-ucrt-x86_64-pkg-config
    set "CODE=1"
)
popd
if %CODE% neq 0 goto :Fail

call :WriteStep "[2/3] Packing resources and syncing templates..."
pushd "%ROOT%\bin\resEncryption"
call make pack
if %ERRORLEVEL% neq 0 (
    echo %RED%[ERROR] Resource packing failed.%RESET%
    echo   Common causes: missing dirs in res-dev, OpenSSL mismatch, file locked.
    echo   See bin\resEncryption\README.md for details.
    set "CODE=1"
)
popd
if %CODE% neq 0 goto :Fail

pushd "%ROOT%"
if "%MODE%"=="desktop" (
    call :WriteStep "[3/3] Starting Desktop Dev Mode (Vite port 6085)..."
    echo   App window will appear upon success. Close window or Ctrl+C to exit.
    call npm run tauri dev
    set "CODE=!ERRORLEVEL!"
    call :CleanupAppData
) else (
    if "!DEVICE!"=="" (
        call :WriteStep "[3/3] Starting Android Dev Mode (Auto-select device)..."
        call npm run tauri android dev
        set "CODE=!ERRORLEVEL!"
        call :CleanupAppData
    ) else (
        call :WriteStep "[3/3] Starting Android Dev Mode (Device: !DEVICE!)..."
        call npm run tauri android dev !DEVICE!
        set "CODE=!ERRORLEVEL!"
        call :CleanupAppData
    )
)
popd

if %CODE% neq 0 (
    echo.
    if "%MODE%"=="desktop" (
        echo %RED%[ERROR] Desktop dev startup failed, exit code !CODE!.%RESET%
        echo   1. Missing resources/decryption failed: check steps 1 and 2.
        echo   2. Port occupied: close apps using port 6085.
        echo   3. Missing WebView2: install WebView2 Runtime from Microsoft.
    ) else (
        echo %RED%[ERROR] Android dev failed, exit code !CODE!.%RESET%
        echo   1. "Creation symbolic link is not allowed": no symlink permission.
        echo      Follow README 9.3 or run as Administrator.
        echo   2. Device not found: start emulator or connect phone with USB debugging.
        echo   3. Missing NDK/JDK: install as prompted in [Check] stage.
    )
)

:Fail
if %CODE% neq 0 (
    echo.
    echo %RED%[FAILED] Execution failed, exit code %CODE%. Fix issues and retry.%RESET%
)

if "%INTERACTIVE%"=="1" (
    echo.
    pause
)

exit /b %CODE%

:WriteStep
echo.
echo %CYAN%%~1%RESET%
goto :eof

:CleanupAppData
if exist "%APP_DATA_DIR%" (
    rd /s /q "%APP_DATA_DIR%" 2>nul
    if exist "%APP_DATA_DIR%" (
        timeout /t 2 /nobreak >nul
        rd /s /q "%APP_DATA_DIR%" 2>nul
    )
)
goto :eof

:ShowUsage
echo Usage:
echo   dev.cmd                    Interactive menu
echo   dev.cmd desktop            Desktop dev
echo   dev.cmd android            Android dev - auto select device
echo   dev.cmd android ^<target^>   Specify device ID or emulator name
exit /b 0