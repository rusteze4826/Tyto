# Writes the note that says a release is genuine. Needs the private key, which only its owner has and which only works for
# the Windows account it was made with.
#   .\sign.ps1 -App 'Tyto' -Version 5.0.1 -Setup Tyto-Setup.exe -Out Tyto.update
param([Parameter(Mandatory)][string]$App, [Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][string]$Setup, [Parameter(Mandatory)][string]$Out, [string]$Key = "$env:USERPROFILE\.tyto-signing\key.bin")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Security, System.Core
$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Setup).Hash.ToLower()
$blob = [System.Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($Key), $null, 'CurrentUser')
$k = [System.Security.Cryptography.CngKey]::Import($blob, [System.Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
$e = New-Object System.Security.Cryptography.ECDsaCng $k
$e.HashAlgorithm = [System.Security.Cryptography.CngAlgorithm]::Sha256
$sig = [Convert]::ToBase64String($e.SignData([Text.Encoding]::UTF8.GetBytes("$App`n$Version`n$hash")))
[IO.File]::WriteAllText($Out, "$App`n$Version`n$hash`n$sig`n")
"$Out for $App $Version"
