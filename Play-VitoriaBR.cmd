@echo off
setlocal EnableExtensions DisableDelayedExpansion
if not "%~1"=="" if /i not "%~1"=="pareto-residency" (
  echo Usage: Play-VitoriaBR.cmd pareto-residency 1>&2
  exit /b 2
)
if not defined VITORIABR_GAME_DIR set "VITORIABR_GAME_DIR=%~dp0..\NVIDIA.Xbox.v1.0.2.1"
if not exist "%VITORIABR_GAME_DIR%\game_scarlett_master.exe" (
  echo Set VITORIABR_GAME_DIR to your own dump folder containing game_scarlett_master.exe. 1>&2
  exit /b 2
)
set "runner=%~dp0vitoriabr-3d-rtx-pareto-residency.exe"
if not exist "%runner%" set "runner=%~dp0target\release\vitoriabr.exe"
if not exist "%runner%" (
  echo Extract the Windows release or run cargo build --release --locked -p vitoriabr. 1>&2
  exit /b 2
)
if not defined VITORIABR_AMBIENT_AIR set "VITORIABR_AMBIENT_AIR=1.5"
if not defined VITORIABR_CACHE_DIR if defined VITORIABR_HOME set "VITORIABR_CACHE_DIR=%VITORIABR_HOME%\cache-pareto"
if not defined VITORIABR_CACHE_DIR set "VITORIABR_CACHE_DIR=%LOCALAPPDATA%\VitoriaBR\cache-pareto"
if not defined VITORIABR_TEXTURE_NO_WAIT set "VITORIABR_TEXTURE_NO_WAIT=1"
if not defined VITORIABR_RELAY set "VITORIABR_RELAY=2"
if not defined VITORIABR_WIDE_BACK set "VITORIABR_WIDE_BACK=1"
if not defined VITORIABR_CARD_REHASH_RUNS set "VITORIABR_CARD_REHASH_RUNS=1"
if not defined VITORIABR_JOIN_COPIES set "VITORIABR_JOIN_COPIES=1"
if not defined VITORIABR_INDIRECT_WINDOW set "VITORIABR_INDIRECT_WINDOW=1"
if not defined VITORIABR_RELAY_COPY set "VITORIABR_RELAY_COPY=1"
if not defined VITORIABR_CARD_STEPS set "VITORIABR_CARD_STEPS=2"
if not defined VITORIABR_INDIRECT_BATCH set "VITORIABR_INDIRECT_BATCH=2"
if not defined VITORIABR_MAP_THREADS set "VITORIABR_MAP_THREADS=1"
if not defined VITORIABR_CARD_AWAKE set "VITORIABR_CARD_AWAKE=0"
if not defined VITORIABR_SHOW_AFTER set "VITORIABR_SHOW_AFTER=1"
if not defined VITORIABR_AMBIENT set "VITORIABR_AMBIENT=0.8"
if not defined VITORIABR_THIN set "VITORIABR_THIN=1"
if not defined VITORIABR_JOIN_PARTS set "VITORIABR_JOIN_PARTS=8"
if not defined VITORIABR_UPLOAD_AHEAD set "VITORIABR_UPLOAD_AHEAD=1"
if not defined VITORIABR_LEVELS_ON_DEMAND set "VITORIABR_LEVELS_ON_DEMAND=1"
if not defined VITORIABR_CARD_BUFFERS_MIN_KB set "VITORIABR_CARD_BUFFERS_MIN_KB=64"
if not defined VITORIABR_LOG if not defined RUST_LOG set "VITORIABR_LOG=warn"
"%runner%" run "%VITORIABR_GAME_DIR%\game_scarlett_master.exe" --console series-s --execute
exit /b %errorlevel%
