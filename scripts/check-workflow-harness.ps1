$ErrorActionPreference = "Stop"

function Test-ReviewedObserver {
    param([IO.FileInfo] $Workflow)
    # Source evidence only: this exact P8 implementation owns the 12-minute
    # timeout, read-only token and central-source-only checkout. It is not run here.
    $root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
    $caller = Join-Path $root ".github/workflows/merge-conflict-reconcile.yml"
    if ($Workflow.FullName -cne $caller) { return $false }
    $expected = @{
        $caller = "dd7a3c925314a5f9ad4f33601e1b7963678e1dd56d84819a61847c69418ae530"
        (Join-Path $root ".github/policy-evidence/merge-conflict-p8-reusable.yml") = "6d88a693cd681cbe03b426679deb68c1b780948c87e8467931eca636a46c90a4"
    }
    try {
        foreach ($path in $expected.Keys) {
            $item = Get-Item -LiteralPath $path -Force
            if ($item -isnot [IO.FileInfo]) { return $false }
            $current = $item
            while ($null -ne $current -and $current.FullName -cne $root) {
                if (($current.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { return $false }
                $current = if ($current -is [IO.FileInfo]) { $current.Directory } else { $current.Parent }
            }
            $stream = [IO.File]::OpenRead($path)
            try {
                $buffer = [byte[]]::new(65537)
                $count = 0
                while ($count -lt $buffer.Length) {
                    $read = $stream.Read($buffer, $count, $buffer.Length - $count)
                    if ($read -eq 0) { break }
                    $count += $read
                }
                if ($count -eq 0 -or $count -gt 65536) { return $false }
                $bytes = [byte[]]$buffer[0..($count - 1)]
                $digest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
                if ($digest -cne $expected[$path]) { return $false }
            } finally {
                $stream.Dispose()
            }
        }
        return $true
    } catch {
        return $false
    }
}

$workflows = Get-ChildItem "$PSScriptRoot\..\.github\workflows" -Filter *.yml
if ($workflows.Count -eq 0) { throw "No workflows found." }

foreach ($workflow in $workflows) {
    $reviewedObserver = Test-ReviewedObserver $workflow
    if ($workflow.Name -eq "merge-conflict-reconcile.yml" -and -not $reviewedObserver) {
        throw "$($workflow.Name) differs from the reviewed P8 observer contract."
    }
    $content = Get-Content -Raw $workflow.FullName
    if ($content -notmatch '(?m)^permissions:\s*$') { throw "$($workflow.Name) lacks top-level permissions." }
    if ($content -notmatch '(?m)^concurrency:\s*$') { throw "$($workflow.Name) lacks top-level concurrency." }
    if ($content -notmatch '(?m)^\s+timeout-minutes:\s+\d+' -and -not $reviewedObserver) { throw "$($workflow.Name) lacks a job timeout." }
    if ($content -match 'persist-credentials:\s*true') { throw "$($workflow.Name) persists checkout credentials." }
    foreach ($match in [regex]::Matches($content, 'uses:\s*[^\s@]+@([^\s#]+)')) {
        if ($match.Groups[1].Value -notmatch '^[0-9a-f]{40}$') {
            throw "$($workflow.Name) has an unpinned action: $($match.Value)"
        }
    }
}

Write-Output "Workflow harness passed for $($workflows.Count) workflow(s)."
