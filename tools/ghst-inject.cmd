@echo off
rem GHST Trainer injector for a launcher with no mods folder (the Original CNF build of LARP, in
rem %LOCALAPPDATA%\CNF-Larp). Start the game through Americas Launcher, then run this; or run this first and it
rem waits for larp.exe. It loads ghst-trainer.dll from this folder into the game.
rem Another launcher: ghst-inject.cmd <its exe name>.
rem Method: worldsmith by worldsmithh (Trainer VI, tools/cnf-larp-inject.cmd), GPL-3.0-or-later. Re-implemented.
title GHST Trainer injector
set "P=%~1"
if "%P%"=="" set "P=larp"
set "PS=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if exist "%SystemRoot%\Sysnative\WindowsPowerShell\v1.0\powershell.exe" set "PS=%SystemRoot%\Sysnative\WindowsPowerShell\v1.0\powershell.exe"
"%PS%" -NoProfile -ExecutionPolicy Bypass -File "%~dp0ghst-inject.ps1" -Process "%P%"
pause
