$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$csc = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if (!(Test-Path $csc)) { throw 'Microsoft .NET Framework 4.x C# compiler not found' }
& $csc /nologo /codepage:65001 /target:exe /platform:x64 /optimize+ /out:CoreTests.exe /reference:System.Drawing.dll /reference:System.Web.Extensions.dll src\PetCore.cs src\Tests.cs src\PackCatalog.cs
if($LASTEXITCODE -ne 0){throw 'test build failed'}
& .\CoreTests.exe
if($LASTEXITCODE -ne 0){throw 'tests failed'}
& $csc /nologo /codepage:65001 /target:winexe /platform:x64 /optimize+ /out:Mochi.exe /reference:System.Drawing.dll /reference:System.Windows.Forms.dll /reference:System.Web.Extensions.dll src\PetCore.cs src\Desktop.cs src\VolumeProbe.cs src\PackCatalog.cs
if($LASTEXITCODE -ne 0){throw 'desktop build failed'}
$p=Start-Process -FilePath .\Mochi.exe -ArgumentList '--selftest' -Wait -PassThru -WindowStyle Hidden
if($p.ExitCode -ne 0){throw 'asset selftest failed'}
Get-Content runtime-selftest.txt
