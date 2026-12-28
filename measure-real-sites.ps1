# Opens 10 real sites in the browser, then measures memory awake and after "Sleep now".
# Uses a throw-away profile (MB_PROFILE_DIR), so no real browser data is touched.
#   powershell -ExecutionPolicy Bypass -File measure-real-sites.ps1 -Repo <repo> -Binary <exe> -OutDir <folder> -Label baseline
param(
    [Parameter(Mandatory = $true)][string]$Repo,
    [Parameter(Mandatory = $true)][string]$Binary,
    [Parameter(Mandatory = $true)][string]$OutDir,
    [string]$Label = "baseline",
    [int]$AwakeSeconds = 180,   # the plan compares memory 3 minutes after the last tab opens
    [int]$SleepSeconds = 20
)
$ErrorActionPreference = "Stop"
$Binary = (Resolve-Path $Binary).Path
New-Item -ItemType Directory -Force $OutDir | Out-Null

$Sites = @(
    "https://en.wikipedia.org/wiki/Coffee",
    "https://github.com/rust-lang/rust",
    "https://www.youtube.com/",
    "https://www.bbc.com/news",
    "https://www.nasa.gov/",
    "https://www.microsoft.com/en-us/windows",
    "https://developer.mozilla.org/en-US/docs/Web/JavaScript",
    "https://pubmed.ncbi.nlm.nih.gov/?term=sleep",
    "https://www.ansa.it/",
    "https://www.theguardian.com/international"
)

# Reuse the project's own window helpers.
Add-Type -AssemblyName System.Drawing
$source = Get-Content (Join-Path $Repo "benchmarks\phase3_bench.ps1") -Raw
$block = [regex]::Match($source, '(?s)Add-Type @"\r?\n(.*?)\r?\n"@').Groups[1].Value
if (-not $block) { throw "window helpers not found in phase3_bench.ps1" }
Add-Type $block
Add-Type 'using System; using System.Runtime.InteropServices; public static class Kneko { [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h); }'
[WinBench3]::MakeDpiAware()

# The browser writes its open tabs here within about 3 seconds of a change.
function Read-Session {
    try { [IO.File]::ReadAllText("$home_\config\session.json") | ConvertFrom-Json } catch { $null }
}

function Assert-Window($hwnd) {
    if ([Kneko]::IsIconic($hwnd)) { throw "INVALID RUN: the test window was minimised" }
}

function Get-Tree([int]$Root) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
    $found = @($Root)
    do {
        $kids = @($all | Where-Object { $found -contains $_.ParentProcessId -and $found -notcontains $_.ProcessId } | ForEach-Object { $_.ProcessId })
        $found += $kids
    } while ($kids.Count)
    $found
}

function Get-Memory([int]$Root) {
    $ids = Get-Tree $Root
    $perf = @(Get-CimInstance Win32_PerfRawData_PerfProc_Process | Where-Object { $ids -contains [int]$_.IDProcess })
    [pscustomobject]@{
        processes              = $perf.Count
        private_working_set_mb = [math]::Round((($perf | Measure-Object WorkingSetPrivate -Sum).Sum) / 1MB, 1)
        commit_mb              = [math]::Round((($perf | Measure-Object PrivateBytes -Sum).Sum) / 1MB, 1)
        browser_itself_mb      = [math]::Round((($perf | Where-Object { [int]$_.IDProcess -eq $Root } | Measure-Object WorkingSetPrivate -Sum).Sum) / 1MB, 1)
        system_available_mb    = [math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB)
    }
}

function Save-Picture($hwnd, [string]$Path) {
    $r = New-Object WinBench3+RECT
    if (-not [WinBench3]::GetWindowRect($hwnd, [ref]$r)) { return }
    $bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
    $g = [System.Drawing.Graphics]::FromImage($bmp); $hdc = $g.GetHdc()
    try { [void][WinBench3]::PrintWindow($hwnd, $hdc, 2) } finally { $g.ReleaseHdc($hdc); $g.Dispose() }
    $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
}

$home_ = Join-Path $env:TEMP ("kneko-measure-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force "$home_\config" | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)
$config = @{
    onboardingCompleted = $true
    appearance  = @{ showMemoryIndicator = $true; layout = "standard"; density = "comfortable" }
    performance = @{ restoreTabs = $true }
    updates     = @{ autoCheck = $false; autoInstall = $false }
}
[IO.File]::WriteAllText("$home_\config\config.json", ($config | ConvertTo-Json -Depth 6), $utf8)

$env:MB_PROFILE_DIR = $home_
$before = Get-CimInstance Win32_OperatingSystem
$p = Start-Process -FilePath $Binary -ArgumentList $Sites[0] -PassThru
try {
    $hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt 100 -and $hwnd -eq [IntPtr]::Zero; $i++) { Start-Sleep -Milliseconds 200; $hwnd = [WinBench3]::FindMainWindow([uint32]$p.Id) }
    if ($hwnd -eq [IntPtr]::Zero) { throw "the browser window did not appear" }
    Start-Sleep -Seconds 6
    $lw = [WinBench3]::ClientLogicalWidth($hwnd)
    Save-Picture $hwnd "$OutDir\$Label-site-01.png"
    for ($k = 2; $k -le $Sites.Count; $k++) {
        Assert-Window $hwnd
        # A second launch hands its address to the running copy, which opens it in a new tab.
        [void](Start-Process -FilePath $Binary -ArgumentList $Sites[$k - 1] -PassThru).WaitForExit(5000)
        $title = ""
        for ($n = 0; $n -lt 60 -and -not $title; $n++) {
            Start-Sleep -Milliseconds 250
            $s = Read-Session
            if ($s -and $s.activeIndex -eq ($k - 1) -and @($s.tabs).Count -eq $k) { $title = $s.tabs[$k - 1].title }
        }
        if (-not $title) { throw "INVALID RUN: site $k did not open: $($Sites[$k - 1])" }
        Start-Sleep -Seconds 2
        Save-Picture $hwnd ("$OutDir\$Label-site-{0:00}.png" -f $k)
        Write-Host ("site {0}: {1}" -f $k, $title)
    }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $awake = @()
    foreach ($at in @(30, 90, $AwakeSeconds)) {
        $wait = $at - $clock.Elapsed.TotalSeconds
        if ($wait -gt 0) { Start-Sleep -Seconds $wait }
        Assert-Window $hwnd
        $m = Get-Memory $p.Id
        $m | Add-Member seconds_after_last_tab $at
        $awake += $m
        Write-Host ("awake {0}s: private {1} MB, commit {2} MB, {3} processes" -f $at, $m.private_working_set_mb, $m.commit_mb, $m.processes)
    }
    [WinBench3]::ClickTopBarLogical($hwnd, $lw - 169.0, 22.0)   # the "Sleep now" pill
    Start-Sleep -Seconds $SleepSeconds
    $asleep = Get-Memory $p.Id
    Save-Picture $hwnd "$OutDir\$Label-after-sleep.png"
    Assert-Window $hwnd
    if ($asleep.processes -ge $awake[-1].processes) { throw "INVALID RUN: Sleep now did not close any page processes" }
    Write-Host ("after Sleep now: private {0} MB, commit {1} MB, {2} processes" -f $asleep.private_working_set_mb, $asleep.commit_mb, $asleep.processes)
} finally {
    Get-Tree $p.Id | Sort-Object -Descending | ForEach-Object { Stop-Process -Id $_ -Force -ErrorAction SilentlyContinue }
}
Start-Sleep -Seconds 3
$after = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB
$result = [ordered]@{
    label = $Label; date = (Get-Date -Format "yyyy-MM-dd HH:mm:ss"); sites = $Sites
    available_before_mb = [math]::Round($before.FreePhysicalMemory / 1KB); available_after_close_mb = [math]::Round($after)
    awake = $awake; after_sleep_now = $asleep
}
[IO.File]::WriteAllText("$OutDir\$Label-real-sites.json", ($result | ConvertTo-Json -Depth 6), $utf8)
Write-Host "saved $OutDir\$Label-real-sites.json"
if ($home_ -like "$env:TEMP\kneko-measure-*") { Remove-Item -Recurse -Force $home_ -ErrorAction SilentlyContinue }
