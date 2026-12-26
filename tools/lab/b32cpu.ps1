param(
    [Parameter(Mandatory)] [string] $Destination,
    [ValidateRange(1, 120)] [int] $Seconds = 15
)
$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $Destination) { throw 'Choose a fresh output file' }
$names = 'interrupts/sec','dpcs queued/sec','% interrupt time','% dpc time'
$paths = $names | ForEach-Object { "\Processor(*)\$_" }
$second = 0
$rows = foreach ($sample in (Get-Counter -Counter $paths -SampleInterval 1 -MaxSamples $Seconds)) {
    $second++
    foreach ($group in ($sample.CounterSamples | Group-Object -Property InstanceName)) {
        if ($group.Name -eq '_total') { continue }
        $readings = @{}
        foreach ($item in $group.Group) {
            if ($item.Status -notin 0,1) { throw 'Invalid counter status' }
            $key = $item.Path.Substring($item.Path.LastIndexOf('\') + 1)
            if ($key -notin $names -or $readings.ContainsKey($key)) { throw 'Unexpected counter' }
            $readings[$key] = $item.CookedValue.ToString('F6', [Globalization.CultureInfo]::InvariantCulture)
        }
        if ($readings.Count -ne 4) { throw 'Incomplete sample' }
        [pscustomobject]@{
            second = $second
            cpu = [int]$group.Name
            interrupts_per_sec = $readings['interrupts/sec']
            dpcs_per_sec = $readings['dpcs queued/sec']
            interrupt_pct = $readings['% interrupt time']
            dpc_pct = $readings['% dpc time']
        }
    }
}
if ($second -ne $Seconds -or $rows.Count -ne $Seconds * [Environment]::ProcessorCount) {
    throw 'Incomplete processor sample'
}
$rows | Sort-Object second,cpu | Export-Csv -NoClobber -LiteralPath $Destination -Encoding utf8
