@echo off
rem TestKit plugin launcher (Windows): find the installed engine binary.
if defined TESTKIT_BIN (
  "%TESTKIT_BIN%" %*
  exit /b %ERRORLEVEL%
)
if exist "%USERPROFILE%\.cargo\bin\testkit.exe" (
  "%USERPROFILE%\.cargo\bin\testkit.exe" %*
  exit /b %ERRORLEVEL%
)
where testkit.exe >nul 2>nul
if %ERRORLEVEL%==0 (
  testkit.exe %*
  exit /b %ERRORLEVEL%
)
echo testkit engine not found. Install it first: 1>&2
echo   git clone https://github.com/akakafavour/testkit && cd testkit && cargo install --force --path crates/testkit-cli 1>&2
exit /b 127
