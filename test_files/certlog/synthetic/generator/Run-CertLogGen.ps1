# Copyright (C) 2026 Shirofune Security Co., Ltd.
#
# Unless explicitly acquired and licensed from Licensor under another license, the contents of this
# file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
# allowed by the RPL, and You may not copy or use this file in either source code or executable
# form, except in compliance with the terms and conditions of the RPL.
#
# All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
# OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
# INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
# PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
# and limitations under the RPL.

# Writes the synthetic AD CS database with Windows' own ESE and recovers a copy with esentutl.
#
# Usage (Windows PowerShell 5.1; administrator rights are not needed), with CertLogGen.cs and
# rows.txt in <Root>:
#   powershell -NoProfile -ExecutionPolicy Bypass -File Run-CertLogGen.ps1 [-Root C:\Temp\certlog-claude]
#
# Leaves under <Root>:
#   dirty\      the database, logs, checkpoint and reserve logs as the killed generator left them
#   recovered\  a copy of dirty\ on which `esentutl /r edb` ran: the database with phase 2 applied
#   meta\       esentutl /mh of both databases, /ml of the logs and /mk of the checkpoint
#   bundle.zip  all three folders

param([string]$Root = 'C:\Temp\certlog-claude')

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# ESE extends files with SetFileValidData when the process holds SeManageVolumePrivilege, which
# leaves stale disk content in their unwritten part. Remove it from this process's token (the
# generator and esentutl inherit the token), so files are zero-filled.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class CertLogPriv {
    [StructLayout(LayoutKind.Sequential)] struct LUID { public uint Lo; public int Hi; }
    [StructLayout(LayoutKind.Sequential)] struct TOKEN_PRIVILEGES { public uint Count; public LUID Luid; public uint Attr; }
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool LookupPrivilegeValueW(string system, string name, out LUID luid);
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool AdjustTokenPrivileges(IntPtr token, bool disableAll, ref TOKEN_PRIVILEGES state, uint len, IntPtr prev, IntPtr retLen);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    public static int Remove(string name) {
        IntPtr token;
        if (!OpenProcessToken(GetCurrentProcess(), 0x28, out token)) return Marshal.GetLastWin32Error();
        LUID luid;
        if (!LookupPrivilegeValueW(null, name, out luid)) return Marshal.GetLastWin32Error();
        TOKEN_PRIVILEGES tp = new TOKEN_PRIVILEGES();
        tp.Count = 1; tp.Luid = luid; tp.Attr = 4;
        if (!AdjustTokenPrivileges(token, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero)) return Marshal.GetLastWin32Error();
        return Marshal.GetLastWin32Error();
    }
}
'@
$priv = [CertLogPriv]::Remove('SeManageVolumePrivilege')
if ($priv -ne 0 -and $priv -ne 1300) { throw "could not remove SeManageVolumePrivilege: $priv" }

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$exe = Join-Path $Root 'CertLogGen.exe'
& $csc /nologo /optimize+ /platform:x64 "/out:$exe" (Join-Path $Root 'CertLogGen.cs')
if ($LASTEXITCODE -ne 0) { throw "csc failed with exit code $LASTEXITCODE" }

$dirty = Join-Path $Root 'dirty'
$rec = Join-Path $Root 'recovered'
$meta = Join-Path $Root 'meta'
$temp = Join-Path $Root 'temp'
foreach ($d in $dirty, $rec, $meta, $temp) {
    if (Test-Path $d) { Remove-Item $d -Recurse -Force }
    New-Item -ItemType Directory -Force $d | Out-Null
}

$p = Start-Process -FilePath $exe -ArgumentList "`"$(Join-Path $Root 'rows.txt')`" `"$dirty`" `"$temp`"" `
    -NoNewWindow -Wait -PassThru -RedirectStandardOutput (Join-Path $meta 'generator.txt') `
    -RedirectStandardError (Join-Path $meta 'generator-stderr.txt')
"generator exit code: $($p.ExitCode)"
Get-ChildItem $dirty -File | ForEach-Object { $_.IsReadOnly = $true }

function Save-Tool([string]$arguments, [string]$cwd, [string]$name) {
    $out = Join-Path $meta $name
    $p = Start-Process -FilePath 'esentutl.exe' -ArgumentList $arguments -WorkingDirectory $cwd `
        -NoNewWindow -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError "$out.stderr"
    "esentutl $arguments -> $($p.ExitCode)"
}

Save-Tool '/mh EXAMPLE-CA.edb' $dirty 'dirty-mh.txt'
Save-Tool '/ml edb.log' $dirty 'dirty-ml.txt'
Save-Tool '/mk edb.chk' $dirty 'dirty-mk.txt'
Copy-Item (Join-Path $dirty '*') $rec
Get-ChildItem $rec -File | ForEach-Object { $_.IsReadOnly = $false }
Save-Tool '/r edb /l"." /s"." /d"." /o' $rec 'recover.txt'
Save-Tool '/mh EXAMPLE-CA.edb' $rec 'recovered-mh.txt'
Get-FileHash (Join-Path $dirty '*'), (Join-Path $rec 'EXAMPLE-CA.edb') -Algorithm SHA256 |
    ForEach-Object { "$($_.Hash.ToLower())  $([IO.Path]::GetFileName([IO.Path]::GetDirectoryName($_.Path)))/$([IO.Path]::GetFileName($_.Path))" } |
    Set-Content (Join-Path $meta 'sha256.txt') -Encoding ascii

$zip = Join-Path $Root 'bundle.zip'
if (Test-Path $zip) { Remove-Item $zip -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$stage = Join-Path $Root 'stage'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $dirty, $meta -Destination $stage -Recurse
New-Item -ItemType Directory (Join-Path $stage 'recovered') | Out-Null
Copy-Item (Join-Path $rec 'EXAMPLE-CA.edb') (Join-Path $stage 'recovered')
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip)
"bundle: $((Get-Item $zip).Length) bytes"
