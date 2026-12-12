<#
.SYNOPSIS
    Headless screenshot harness for Carriage Run.

.DESCRIPTION
    Thin wrapper around the shared macroquad-toolkit capture script. Builds the
    debug exe and drives it through the env-var capture hook (CARRIAGE_CAPTURE_*)
    provided by macroquad_toolkit::capture in src/main.rs.

.EXAMPLE
    ./scripts/capture_ui.ps1 -AllScreens -WindowWidth 1920 -WindowHeight 1080
    ./scripts/capture_ui.ps1 -Scenes gameplay,map -Frames 150
#>
param(
    [string[]]$Scenes = @("gameplay", "map"),
    [switch]$AllScreens,
    [int]$Frames = 150,
    [int]$WindowWidth = 0,
    [int]$WindowHeight = 0,
    [string]$OutputDir = "docs\verification",
    [string]$ProcessReportPath,
    [switch]$SkipBuild,
    [switch]$Release,
    [switch]$Fullscreen
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"

if ($AllScreens) {
    $Scenes = @(
        "title", "map_start", "map", "map_late", "map_three_routes_last", "loadout", "loadout_full",
        "camp_menu", "shop", "guards",
        "carriages", "cosmetics", "upgrades", "settings", "codex", "codexguards", "codexhazards",
        "credits", "gameplay", "bandit_gameplay", "courier_gameplay", "princess",
        "prisoner_gameplay", "prisoner_breakout", "boss_gameplay", "expedition_gameplay",
        "bonebridge_gameplay", "bonebridge_crypt_gameplay", "pause", "shared_pause",
        "settings_controls", "options_gameplay", "options_saves",
        "mission_settings", "results", "results_large", "demo_end", "outfitter", "records", "journey",
        "journey_event", "journey_reward", "journey_win", "journey_loss", "confirm",
        "confirm_chassis", "confirm_replay", "confirm_abandon", "recovery"
    )
}

& $shared -GameDir $gameDir -Prefix "CARRIAGE" -Scenes $Scenes -Frames $Frames `
    -WindowWidth $WindowWidth -WindowHeight $WindowHeight -OutputDir $OutputDir `
    -ProcessReportPath $ProcessReportPath -SkipBuild:$SkipBuild -Release:$Release `
    -Fullscreen:$Fullscreen
