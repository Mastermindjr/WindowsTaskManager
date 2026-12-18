@echo off
setlocal
echo Exit Argus completely before switching profiles.
echo 1. Basic
echo 2. Advanced monitoring
echo 3. Advanced administration
echo 4. Cancel
"%SystemRoot%\System32\choice.exe" /C 1234 /N /M "Profile [1-4]? "
if errorlevel 4 exit /b
if errorlevel 3 goto admin
if errorlevel 2 goto monitor
if errorlevel 1 start "" "%~dp0argus.exe" --profile=basic
exit /b
:monitor
start "" "%~dp0argus.exe" --profile=monitoring
exit /b
:admin
start "" "%~dp0argus.exe" --profile=administration
