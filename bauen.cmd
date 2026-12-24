@echo off
rem Baut Atomwerk komplett: Datenwerkzeug -> Kern-Tests -> wasm nach web\ -> Starter (Atomwerk.exe)
setlocal
cd /d "%~dp0"
echo [1/5] Nuklidtabelle erzeugen
cargo run -q -p werkzeug --release || goto fehler
echo [2/5] Kern-Tests
cargo test -p kern --release || goto fehler
echo [3/5] wasm bauen
cargo build -p atomwerk_wasm --release --target wasm32-unknown-unknown || goto fehler
copy /y target\wasm32-unknown-unknown\release\atomwerk_wasm.wasm web\atomwerk.wasm >nul || goto fehler
echo [4/5] Starter bauen (bettet web\ ein)
cargo build -p starter --release || goto fehler
echo [5/5] fertig: target\release\Atomwerk.exe
copy /y target\release\Atomwerk.exe Atomwerk.exe >nul
goto ende
:fehler
echo FEHLER: Bau abgebrochen.
exit /b 1
:ende
endlocal
