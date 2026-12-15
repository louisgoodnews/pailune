# Runs the same checks as CI, in the same order. Use before committing.
# Works in Windows PowerShell 5.1 and in PowerShell 7 and later.
#
# Usage (from the repository root):
#     powershell -ExecutionPolicy Bypass -File scripts/check.ps1
# or, with PowerShell 7:
#     pwsh scripts/check.ps1

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

Set-Location -LiteralPath (Join-Path $PSScriptRoot '..')

# Windows often has a `python` launcher without `python3`, and `python3` may be a Store stub that
# fails when run. Pick the first candidate that actually runs. $env:PYTHON overrides the search.
function Resolve-Python {
    if ($env:PYTHON) { return $env:PYTHON }
    foreach ($candidate in 'python3', 'python') {
        # -All returns every executable of that name on PATH. Test each one on its own, so
        # $command.Source is a single path, not several joined together.
        $commands = Get-Command $candidate -CommandType Application -All -ErrorAction SilentlyContinue
        foreach ($command in $commands) {
            # The Store stub writes an error and stops with a terminating error under
            # $ErrorActionPreference = 'Stop'. Treat that as "does not run" and try the next one.
            $works = $false
            try {
                & $command.Source -c 'import sys' *> $null
                $works = ($LASTEXITCODE -eq 0)
            } catch {
                $works = $false
            }
            if ($works) { return $command.Source }
        }
    }
    throw 'Python 3 was not found. Install it, or set $env:PYTHON to the interpreter.'
}

# Runs one step and stops at the first failing command. A native command's failure does not
# stop a PowerShell script on its own, so the exit code is checked here.
function Invoke-Step {
    param([Parameter(Mandatory)][scriptblock]$Command, [Parameter(Mandatory)][string]$Label)
    Write-Host "==> $Label" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed with exit code ${LASTEXITCODE}: $Label"
    }
}

$python = Resolve-Python

Invoke-Step -Label 'cargo fmt' { cargo fmt --all -- --check }
Invoke-Step -Label 'cargo clippy' { cargo clippy --workspace --all-targets --all-features -- -D warnings }
Invoke-Step -Label 'cargo test' { cargo test --workspace --all-features }

Invoke-Step -Label 'planning check' { & $python scripts/planning/planning.py check }
Invoke-Step -Label 'planning unit tests' { & $python -m unittest discover -s scripts/planning -p 'test_*.py' }

Invoke-Step -Label 'source check' { & $python scripts/source/check_source.py }
Invoke-Step -Label 'nesting check' { & $python scripts/source/check_nesting.py }
Invoke-Step -Label 'stateful method check' { & $python scripts/source/check_mut_self.py }
Invoke-Step -Label 'source unit tests' { & $python -m unittest discover -s scripts/source -p 'test_*.py' }

Invoke-Step -Label 'agent script lint' { & $python scripts/agents/forum.py lint }
Invoke-Step -Label 'agent script unit tests' { & $python -m unittest discover -s scripts/agents -p 'test_*.py' }

Write-Host 'All checks passed.' -ForegroundColor Green
