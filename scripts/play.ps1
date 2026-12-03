# Starts the title with the settings this fork is played with (README.md, "How to run it").
# It runs as the Series S, at 1280x720.
#   scripts\play.ps1 -Exe <path of your own copy's executable>
# -Safe         without the newer, faster ways (the first thing to try when something is wrong)
# -RayTracing   the title's own ray-traced indirect light: lit interiors, about a third slower
# -Build        target\diag (the default, the build all measurements are of) or target\release
# -More         other settings: -More @{VITORIABR_PANEL='1'}
# Device-removed data keeps page faults only (VITORIABR_D3D12_DRED=faults): the runtime's breadcrumbs
# after every command (=light) cost an RTX 2080 Ti about 37 ms of card time a frame. For a device
# loss: -More @{VITORIABR_D3D12_DRED='light'}
# Run it from a normal window, not as administrator: the driver then keeps its shader cache elsewhere.
# These are the settings docs\findings.md was measured with. scripts\play-nvidia.ps1 and vitoriabr.exe play set
# more since (the heaps' records at the submit, write-combined copies left on the card, the texture pool's): to
# compare with those, pass them with -More.
param(
    [Parameter(Mandatory)][string]$Exe,
    [switch]$Safe,
    [switch]$RayTracing,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)
$settings = @{
    VITORIABR_TEXTURE_NO_WAIT = '1'; VITORIABR_RELAY = '2'; VITORIABR_WIDE_BACK = '1'; VITORIABR_CARD_REHASH_RUNS = '1'
    VITORIABR_JOIN_COPIES = '1'; VITORIABR_INDIRECT_WINDOW = '1'; VITORIABR_RELAY_COPY = '1'; VITORIABR_CARD_STEPS = '2'
    VITORIABR_INDIRECT_BATCH = '2'; VITORIABR_MAP_THREADS = '1'; VITORIABR_TITLE_PRIORITIES = '0'; VITORIABR_CARD_AWAKE = '0'
    VITORIABR_SHOW_AFTER = '1'; VITORIABR_AMBIENT = '0.8'; VITORIABR_D3D12_DRED = 'faults'; VITORIABR_SKIP_PIPELINES = 'none'
    VITORIABR_DISPLAY_MODE = '1280x720'
}
if ($Safe) {
    $settings.VITORIABR_UNDER_WIDE = '0'; $settings.VITORIABR_LAND_ECHO = '0'
} else {
    $settings.VITORIABR_THIN = '1'; $settings.VITORIABR_JOIN_PARTS = '8'; $settings.VITORIABR_UPLOAD_AHEAD = '1'
}
if ($RayTracing) { $settings.VITORIABR_BVH_BUILDER = '1' }
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }

$vitoriabr = Join-Path $PSScriptRoot "..\target\$Build\vitoriabr.exe"
if (-not (Test-Path $vitoriabr)) { Write-Host "No $vitoriabr. Build it first (README.md)."; exit 1 }
if (-not (Test-Path $Exe)) { Write-Host "No $Exe."; exit 1 }
# (Other settings left over in this window go; where your files are, and which card, stay: the launcher's KEPT,
# apps\vitoriabr\src\play.rs. Without VITORIABR_HOME here the files went to %LOCALAPPDATA%, #751.)
$paths = 'VITORIABR_MENU_PAD', 'VITORIABR_HOME', 'VITORIABR_ADAPTER', 'VITORIABR_CONFIG', 'VITORIABR_GAME_DIR', 'VITORIABR_CACHE_DIR', 'VITORIABR_DATA_DIR', 'VITORIABR_STREAMLINE_DIR', 'VITORIABR_FIDELITYFX_DIR', 'VITORIABR_LOG'
Get-ChildItem Env:VITORIABR_* | Where-Object { $_.Name -notin $paths } | ForEach-Object { Remove-Item "Env:$($_.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }
$Exe = (Resolve-Path $Exe).Path
Push-Location (Join-Path $PSScriptRoot '..')   # vitoriabr.toml is looked for here
try { & $vitoriabr run $Exe --console series-s --execute } finally { Pop-Location }
exit $LASTEXITCODE
