param([string]$Blender = $env:BLENDER_EXE, [switch]$Seed)
$ErrorActionPreference = 'Stop'
if (-not $Blender) {
    $cmd = Get-Command blender.exe -ErrorAction SilentlyContinue
    if ($cmd) { $Blender = $cmd.Source }
    else {
        $Blender = Get-ChildItem "$env:ProgramFiles\Blender Foundation" -Filter blender.exe -Recurse -File -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
}
if (-not $Blender -or -not (Test-Path -LiteralPath $Blender)) {
    throw 'Blender not found; set BLENDER_EXE or pass -Blender.'
}
$arguments = @('--background', '--factory-startup', '--disable-autoexec', '--python-exit-code', '1', '--python', "$PSScriptRoot\pipeline.py", '--')
if ($Seed) { $arguments += '--seed' }
& $Blender @arguments
if ($LASTEXITCODE -ne 0) { throw "Blender export failed ($LASTEXITCODE)" }
foreach ($asset in @('lac_van_world','lac_van_mill')) {
    $worldArgs = @('--background', '--factory-startup', '--disable-autoexec', '--python-exit-code', '1', '--python', "$PSScriptRoot\world.py", '--', '--asset', $asset)
    if ($Seed) { $worldArgs += '--seed' }
    & $Blender @worldArgs
    if ($LASTEXITCODE -ne 0) { throw "Blender world export failed ($asset)" }
}
foreach ($asset in @('thien_co_hero','van_nhi')) {
    $charArgs = @('--background', '--factory-startup', '--disable-autoexec', '--python-exit-code', '1', '--python', "$PSScriptRoot\characters.py", '--', '--asset', $asset)
    if ($Seed) { $charArgs += '--seed' }
    & $Blender @charArgs
    if ($LASTEXITCODE -ne 0) { throw "Blender character export failed ($asset)" }
}
& node "$PSScriptRoot\verify.mjs"
if ($LASTEXITCODE -ne 0) { throw 'GLB validation failed' }