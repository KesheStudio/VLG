@echo off
setlocal enabledelayedexpansion
chcp 65001 >nul
title VLG One-Click Build

for /F "tokens=1,2 delims=#" %%a in ('"prompt #$H#$E# & echo on & for %%b in (1) do rem"') do (
  set "ESC=%%b"
)
set "CYAN=%ESC%[36m"
set "RED=%ESC%[31m"
set "GREEN=%ESC%[32m"
set "YELLOW=%ESC%[33m"
set "RESET=%ESC%[0m"

set "ROOT=%~dp0.."
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"

set "TARGET=%~1"
set "ABI=%~2"
if "%ABI%"=="" set "ABI=aarch64"

set "CODE=0"
set "MODE="
set "INTERACTIVE=0"
set "SDK_PATH="

if "%TARGET%"=="" goto :InteractiveMenu
if /i "%TARGET%"=="-h" goto :ShowUsage
if /i "%TARGET%"=="--help" goto :ShowUsage
if /i "%TARGET%"=="help" goto :ShowUsage
if /i "%TARGET%"=="desktop" goto :ParseTargetDone
if /i "%TARGET%"=="android" goto :ParseTargetDone

echo %RED%[ERROR] Unknown parameter: %TARGET%%RESET%
echo.
goto :ShowUsage

:InteractiveMenu
set "INTERACTIVE=1"
echo   VLG One-Click Build
echo   1. Desktop Installer - Windows, Default
echo   2. Android APK - Requires Android SDK
echo.
set /p choice="Enter number and press Enter (Default = 1): "
if "!choice!"=="" set "choice=1"

if "!choice!"=="1" (
    set "TARGET=desktop"
    goto :ParseTargetDone
)

if "!choice!"=="2" (
    set "TARGET=android"
    echo   Target Architecture:
    echo     aarch64  - Real device - Most phones
    echo     armv7    - Older phones
    echo     x86_64   - Android Studio Emulator
    echo     i686     - 32-bit Emulator
    set /p inputAbi="Enter ABI (Default = aarch64): "
    if not "!inputAbi!"=="" set "ABI=!inputAbi!"
    goto :ParseTargetDone
)

echo %RED%[ERROR] Invalid choice: !choice!%RESET%
if "%INTERACTIVE%"=="1" pause
exit /b 1

:ParseTargetDone
if /i "%TARGET%"=="android" (
    set "MODE=android"
    if /i "%ABI%"=="aarch64" (
        set "ABI_DIR=arm64-v8a"
        set "ABI_TRIPLE=aarch64-linux-android"
        goto :AbiDone
    )
    if /i "%ABI%"=="armv7" (
        set "ABI_DIR=armeabi-v7a"
        set "ABI_TRIPLE=armv7-linux-androideabi"
        goto :AbiDone
    )
    if /i "%ABI%"=="i686" (
        set "ABI_DIR=x86"
        set "ABI_TRIPLE=i686-linux-android"
        goto :AbiDone
    )
    if /i "%ABI%"=="x86_64" (
        set "ABI_DIR=x86_64"
        set "ABI_TRIPLE=x86_64-linux-android"
        goto :AbiDone
    )
    
    echo %RED%[ERROR] Unsupported ABI: %ABI%%RESET%
    echo   Available values: aarch64, armv7, i686, x86_64
    if "%INTERACTIVE%"=="1" pause
    exit /b 1
)

set "MODE=desktop"

:AbiDone
echo.
if "%MODE%"=="desktop" (
    echo Task: Desktop Build - Windows Installer
) else (
    echo Task: Android Build APK, ABI=%ABI%
)
echo Project Directory: %ROOT%
echo Note: Script will compile packer, encrypt resources, sync templates, then call Tauri.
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
    echo [Check] Android environment: SDK / NDK / JDK / Symlink
    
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
    call :WriteStep "[3/3] Building Desktop Installer..."
    call npm run tauri build
    set "CODE=!ERRORLEVEL!"
    echo.
    if !CODE! equ 0 (
        echo %GREEN%[DONE] Desktop build complete.%RESET%
        echo   Output: %ROOT%\src-tauri\target\release\bundle
        echo   Note: msi\ for MSI, nsis\ for EXE installer.
    ) else (
        echo %RED%[ERROR] Desktop build failed, exit code !CODE!.%RESET%
        echo   1. Missing resources/decryption failed: check steps 1 and 2.
        echo   2. Missing WebView2/system components: install as prompted.
        echo   3. File locked: close running apps or antivirus and retry.
    )
) else (
    call :WriteStep "[3/3] Building Android APK, ABI: %ABI%..."
    call npm run tauri android build -- --target %ABI% --apk
    set "CODE=!ERRORLEVEL!"
    echo.
    if !CODE! equ 0 (
        echo %GREEN%[DONE] Android build complete.%RESET%
        echo   Output: %ROOT%\src-tauri\gen\android\app\build\outputs\apk
        echo   Check "Finished 1 APK at" in logs for the exact path.
        echo   Install to device: ^"!SDK_PATH!\platform-tools\adb.exe^" install -r ^<apk_file^>
    ) else (
        echo %RED%[ERROR] Android build failed, exit code !CODE!.%RESET%
        echo   Check log for the following cases:
        echo     1. "Creation symbolic link is not allowed" or "Access Denied"
        echo        -- No symlink permission. Alternative README 9.3:
        echo           cd bin/resEncryption ^&^& make pack ^&^& cd ../..
        echo           npm run tauri android build -- --debug --target %ABI% --apk
        echo           Copy-Item "%ROOT%\src-tauri\target\%ABI_TRIPLE%\debug\libvlg_lib.so" "%ROOT%\src-tauri\gen\android\app\src\main\jniLibs\%ABI_DIR%\" -Force
        echo           Then package with gradlew or run as Administrator.
        echo     2. Missing NDK 27.2.12479018 or JDK 21 -- see Check above.
        echo     3. Signing failed -- check src-tauri\gen\android\keystore.properties
        echo     4. Gradle download failed -- check network/proxy and retry.
    )
)
popd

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

:ShowUsage
echo Usage:
echo   build.cmd                    Interactive menu
echo   build.cmd desktop            Desktop build - MSI / NSIS
echo   build.cmd android            Android build - default aarch64
echo   build.cmd android x86_64     Specify ABI: aarch64/armv7/i686/x86_64
exit /b 0