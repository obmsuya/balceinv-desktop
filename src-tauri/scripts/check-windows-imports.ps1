param(
    [Parameter(Mandatory = $true)]
    [string] $ExecutablePath
)

$ErrorActionPreference = 'Stop'

$visualStudioLocator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$dumpbinPath = & $visualStudioLocator -latest -products * -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1
if (-not $dumpbinPath) {
    throw 'dumpbin.exe was not found. Install the MSVC build tools.'
}

$importLines = & $dumpbinPath /nologo /imports $ExecutablePath
if ($LASTEXITCODE -ne 0) {
    throw "dumpbin could not read $ExecutablePath"
}

$functionsByLibrary = [ordered]@{}
$currentLibrary = $null
foreach ($importLine in $importLines) {
    if ($importLine -match '^\s{4}(\S+\.dll)\s*$') {
        $currentLibrary = $Matches[1].ToLowerInvariant()
        if (-not $functionsByLibrary.Contains($currentLibrary)) {
            $functionsByLibrary[$currentLibrary] = [System.Collections.Generic.List[string]]::new()
        }
        continue
    }
    if ($currentLibrary -and $importLine -match '^\s+[0-9A-Fa-f]+\s+(\w+)\s*$') {
        $functionsByLibrary[$currentLibrary].Add($Matches[1])
    }
}

$waitFunctionNames = 'WaitOnAddress', 'WakeByAddressSingle', 'WakeByAddressAll'
Write-Output "Where $ExecutablePath gets its thread-wait functions:"
foreach ($library in $functionsByLibrary.Keys) {
    $waitFunctionsHere = $functionsByLibrary[$library] | Where-Object { $waitFunctionNames -contains $_ }
    if ($waitFunctionsHere) {
        Write-Output "  $library : $($waitFunctionsHere -join ', ')"
    }
}

if ($functionsByLibrary.Contains('vertdll.dll')) {
    Write-Output "app.exe imports from vertdll.dll: $($functionsByLibrary['vertdll.dll'] -join ', ')"
    Write-Output 'vertdll.dll only works inside VBS enclaves; in a normal process these calls crash with 0xC0000005 (see rust-lang/rust#165915).'
    exit 1
}
Write-Output 'No imports from vertdll.dll.'
