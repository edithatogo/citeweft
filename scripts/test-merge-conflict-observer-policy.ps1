$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$callerPath = ".github/workflows/merge-conflict-reconcile.yml"
$sharedPath = ".github/policy-evidence/merge-conflict-p8-reusable.yml"
$good = [IO.File]::ReadAllText((Join-Path $root $callerPath))
$shared = [IO.File]::ReadAllText((Join-Path $root $sharedPath))
$pin = "815472862ddc38564816363f1d7d98a9a83306dd"
$pwsh = (Get-Process -Id $PID).Path
$utf8 = [Text.UTF8Encoding]::new($false)
$script:caseCount = 0

function Test-NativePolicyCase {
    param(
        [string] $Name,
        [string] $Caller,
        [AllowNull()][string] $Evidence,
        [bool] $ExpectPass,
        [string] $WorkflowName = "merge-conflict-reconcile.yml",
        [switch] $WithoutEvidence
    )
    $temporary = [IO.Directory]::CreateTempSubdirectory("citeweft-observer-policy-")
    try {
        $scripts = Join-Path $temporary.FullName "scripts"
        $workflows = Join-Path $temporary.FullName ".github/workflows"
        $evidenceDirectory = Join-Path $temporary.FullName ".github/policy-evidence"
        [void][IO.Directory]::CreateDirectory($scripts)
        [void][IO.Directory]::CreateDirectory($workflows)
        [void][IO.Directory]::CreateDirectory($evidenceDirectory)
        [IO.File]::Copy((Join-Path $PSScriptRoot "check-workflow-harness.ps1"), (Join-Path $scripts "check-workflow-harness.ps1"))
        [IO.File]::WriteAllText((Join-Path $workflows $WorkflowName), $Caller, $utf8)
        if (-not $WithoutEvidence) {
            [IO.File]::WriteAllText((Join-Path $evidenceDirectory "merge-conflict-p8-reusable.yml"), $Evidence, $utf8)
        }
        $start = [Diagnostics.ProcessStartInfo]::new($pwsh)
        $start.UseShellExecute = $false
        $start.RedirectStandardOutput = $true
        $start.RedirectStandardError = $true
        $start.WorkingDirectory = $temporary.FullName
        $start.Environment.Clear()
        foreach ($key in @("PATH", "HOME", "LANG", "TMPDIR")) {
            $value = [Environment]::GetEnvironmentVariable($key)
            if ($null -ne $value) { $start.Environment[$key] = $value }
        }
        $start.Environment["POWERSHELL_TELEMETRY_OPTOUT"] = "1"
        foreach ($argument in @("-NoLogo", "-NoProfile", "-NonInteractive", "-File", (Join-Path $scripts "check-workflow-harness.ps1"))) {
            $start.ArgumentList.Add($argument)
        }
        $process = [Diagnostics.Process]::Start($start)
        try {
            $stdout = $process.StandardOutput.ReadToEndAsync()
            $stderr = $process.StandardError.ReadToEndAsync()
            if (-not $process.WaitForExit(10000)) {
                $process.Kill($true)
                $process.WaitForExit()
                throw "$Name exceeded the native checker deadline."
            }
            $passed = $process.ExitCode -eq 0
            if ($passed -ne $ExpectPass) {
                throw "$Name produced unexpected native exit $($process.ExitCode): $($stdout.Result) $($stderr.Result)"
            }
            $script:caseCount += 1
            Write-Output "PASS $Name (native exit $($process.ExitCode))"
        } finally {
            $process.Dispose()
        }
    } finally {
        $temporary.Delete($true)
    }
}

Test-NativePolicyCase "exact reviewed caller" $good $shared $true
$variants = [ordered]@{
    "contents write" = $good.Replace("contents: read", "contents: write")
    "pull requests write" = $good.Replace("pull-requests: read", "pull-requests: write")
    "inherited secrets" = $good.Replace("    with:", "    secrets: inherit`n    with:")
    "steps" = $good.Replace("    with:", "    steps:`n      - run: echo unsafe`n    with:")
    "extra job" = $good + "`n  extra:`n    runs-on: ubuntu-latest`n    steps: []`n"
    "mutable pin" = $good.Replace($pin, "main")
    "noncentral source" = $good.Replace("edithatogo/repository-standards", "unreviewed/other")
    "input mismatch" = $good.Replace("standards_revision: $pin", "standards_revision: $('0' * 40)")
    "changed trigger" = $good.Replace("pull_request_target:", "pull_request:")
    "trigger and local timeout" = $good.Replace("pull_request_target:", "pull_request:").Replace("    with:", "    timeout-minutes: 12`n    with:")
    "local timeout" = $good.Replace("    with:", "    timeout-minutes: 12`n    with:")
    "changed schedule" = $good.Replace("23 3 * * *", "* * * * *")
    "changed concurrency" = $good.Replace("cancel-in-progress: false", "cancel-in-progress: true")
}
foreach ($variant in $variants.GetEnumerator()) {
    if ($variant.Value -ceq $good) { throw "$($variant.Key) did not change the fixture." }
    Test-NativePolicyCase $variant.Key $variant.Value $shared $false
}
Test-NativePolicyCase "missing shared source" $good $null $false -WithoutEvidence
Test-NativePolicyCase "empty shared source" $good "" $false
Test-NativePolicyCase "changed shared timeout" $good ($shared.Replace("timeout-minutes: 12", "timeout-minutes: 13")) $false
Test-NativePolicyCase "shared checkout credentials" $good ($shared.Replace("persist-credentials: false", "persist-credentials: true")) $false
Test-NativePolicyCase "oversized source" $good ($shared + ('x' * 65537)) $false
Test-NativePolicyCase "renamed caller" $good $shared $false -WorkflowName "other.yml"
$ordinary = "name: Native`non: push`npermissions:`n  contents: read`nconcurrency:`n  group: native`njobs:`n  check:`n    runs-on: ubuntu-latest`n    timeout-minutes: 2`n    steps:`n      - uses: actions/checkout@$($('a' * 40))`n"
Test-NativePolicyCase "ordinary bounded workflow" $ordinary $null $true -WorkflowName "native.yml" -WithoutEvidence
Test-NativePolicyCase "ordinary unbounded workflow" ($ordinary.Replace("    timeout-minutes: 2`n", "")) $null $false -WorkflowName "native.yml" -WithoutEvidence
Test-NativePolicyCase "ordinary mutable action" ($ordinary.Replace(('a' * 40), "main")) $null $false -WorkflowName "native.yml" -WithoutEvidence
Test-NativePolicyCase "ordinary persistent credentials" ($ordinary + "        with:`n          persist-credentials: true`n") $null $false -WorkflowName "native.yml" -WithoutEvidence
Write-Output "Observer policy regression passed: $script:caseCount native cases."
