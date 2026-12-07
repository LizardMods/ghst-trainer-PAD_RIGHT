# GHST Trainer injector, for a launcher that has no mods folder, such as the Original CNF build of LARP
# (started by Americas Launcher, in %LOCALAPPDATA%\CNF-Larp). It waits for the game's process (larp.exe by
# default) and loads ghst-trainer.dll into it: a remote thread that calls kernel32's LoadLibraryW with the DLL's
# path, the way a mods folder would load it. GHST then finds the game image itself, so when this runs does not
# matter: start it before or after the game.
#
# The method (wait for larp.exe, OpenProcess, VirtualAllocEx + WriteProcessMemory of the UTF-16 path,
# CreateRemoteThread on LoadLibraryW) is worldsmith by worldsmithh's, from Trainer VI's
# tools/cnf-larp-inject.ps1 (https://github.com/worldsmithh/WorldSmithTrainerVI, GPL-3.0-or-later).
# Re-implemented for GHST; no worldsmith code is copied. See NOTICE.md.
#
#   ghst-inject.ps1 [-Process larp] [-Dll <path to ghst-trainer.dll>] [-Timeout <seconds, 0 = no limit>]
#
# Uses only Windows' own APIs (kernel32, psapi). Nothing is downloaded and nothing is sent anywhere.

param(
    [string]$Process = 'larp',
    [string]$Dll = (Join-Path $PSScriptRoot 'ghst-trainer.dll'),
    [int]$Timeout = 0
)

$ErrorActionPreference = 'Stop'

function Say([string]$text) { Write-Host "GHST: $text" }

if (-not (Test-Path -LiteralPath $Dll -PathType Leaf)) {
    Say "ghst-trainer.dll was not found at $Dll."
    Say 'Put ghst-inject.cmd, ghst-inject.ps1 and ghst-trainer.dll in the same folder, or pass -Dll <path>.'
    exit 2
}
$Dll = (Resolve-Path -LiteralPath $Dll).Path

# The DLL's machine type from its PE header (0x8664 = x64).
try {
    $fs = [System.IO.File]::OpenRead($Dll)
    $br = New-Object System.IO.BinaryReader($fs)
    $fs.Position = 0x3C
    $pe = $br.ReadInt32()
    $fs.Position = $pe + 4
    $machine = $br.ReadUInt16()
    $br.Close()
} catch {
    Say "$Dll could not be read as a program file."
    exit 2
}
if ($machine -ne 0x8664) {
    Say ("$Dll is not a 64-bit DLL (machine type 0x{0:X4}). Use the ghst-trainer.dll from the release." -f $machine)
    exit 4
}

$names = @(($Process -replace '\.exe$', ''))
if ($Process -eq 'larp') { $names += @('victory', 'darner') }

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class GhstInject
{
    const uint PROCESS_CREATE_THREAD = 0x0002;
    const uint PROCESS_VM_OPERATION = 0x0008;
    const uint PROCESS_VM_READ = 0x0010;
    const uint PROCESS_VM_WRITE = 0x0020;
    const uint PROCESS_QUERY_INFORMATION = 0x0400;
    const uint MEM_COMMIT = 0x1000;
    const uint MEM_RESERVE = 0x2000;
    const uint PAGE_READWRITE = 0x04;
    const uint LIST_MODULES_ALL = 0x03;

    [DllImport("kernel32", SetLastError = true)] static extern IntPtr OpenProcess(uint access, bool inherit, int pid);
    [DllImport("kernel32", SetLastError = true)] static extern IntPtr VirtualAllocEx(IntPtr p, IntPtr a, UIntPtr size, uint type, uint protect);
    [DllImport("kernel32", SetLastError = true)] static extern bool WriteProcessMemory(IntPtr p, IntPtr a, byte[] b, UIntPtr size, out UIntPtr written);
    [DllImport("kernel32", SetLastError = true)] static extern IntPtr CreateRemoteThread(IntPtr p, IntPtr attr, UIntPtr stack, IntPtr start, IntPtr arg, uint flags, IntPtr id);
    [DllImport("kernel32", SetLastError = true)] static extern uint WaitForSingleObject(IntPtr h, uint ms);
    [DllImport("kernel32", SetLastError = true)] static extern bool GetExitCodeThread(IntPtr h, out uint code);
    [DllImport("kernel32", SetLastError = true)] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32", CharSet = CharSet.Ansi, SetLastError = true)] static extern IntPtr GetProcAddress(IntPtr m, string name);
    [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr GetModuleHandleW(string name);
    [DllImport("kernel32", SetLastError = true)] static extern bool IsWow64Process(IntPtr p, out bool wow64);
    [DllImport("psapi", SetLastError = true)] static extern bool EnumProcessModulesEx(IntPtr p, [Out] IntPtr[] modules, int size, out int needed, uint filter);
    [DllImport("psapi", CharSet = CharSet.Unicode, SetLastError = true)] static extern uint GetModuleFileNameExW(IntPtr p, IntPtr module, StringBuilder name, int size);

    // 0 ok, 1 error, 2 already loaded, 3 access denied (not elevated), 4 wrong architecture.
    public static int Load(int pid, string dll, out string message)
    {
        message = "";
        uint access = PROCESS_CREATE_THREAD | PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_QUERY_INFORMATION;
        IntPtr p = OpenProcess(access, false, pid);
        if (p == IntPtr.Zero)
        {
            int e = Marshal.GetLastWin32Error();
            if (e == 5)
            {
                message = "Windows refused access to the game process (error 5). The game is probably running as administrator: right-click ghst-inject.cmd and choose \"Run as administrator\".";
                return 3;
            }
            message = "OpenProcess failed (Windows error " + e + ").";
            return 1;
        }
        try
        {
            bool targetWow64, selfWow64;
            if (IsWow64Process(p, out targetWow64) && IsWow64Process(new IntPtr(-1), out selfWow64) && targetWow64 != selfWow64)
            {
                message = "The game and this injector are not both 64-bit. Run ghst-inject.cmd with 64-bit Windows PowerShell.";
                return 4;
            }
            string file = System.IO.Path.GetFileName(dll);
            IntPtr[] mods = new IntPtr[1024];
            int needed;
            if (EnumProcessModulesEx(p, mods, mods.Length * IntPtr.Size, out needed, LIST_MODULES_ALL))
            {
                int n = Math.Min(mods.Length, needed / IntPtr.Size);
                for (int i = 0; i < n; i++)
                {
                    StringBuilder sb = new StringBuilder(1024);
                    if (GetModuleFileNameExW(p, mods[i], sb, sb.Capacity) > 0 &&
                        string.Equals(System.IO.Path.GetFileName(sb.ToString()), file, StringComparison.OrdinalIgnoreCase))
                    {
                        message = file + " is already loaded in the game (" + sb + "). Nothing was loaded again.";
                        return 2;
                    }
                }
            }
            byte[] path = Encoding.Unicode.GetBytes(dll + "\0");
            IntPtr mem = VirtualAllocEx(p, IntPtr.Zero, (UIntPtr)path.Length, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
            if (mem == IntPtr.Zero) { message = "VirtualAllocEx failed (Windows error " + Marshal.GetLastWin32Error() + ")."; return 1; }
            UIntPtr written;
            if (!WriteProcessMemory(p, mem, path, (UIntPtr)path.Length, out written)) { message = "WriteProcessMemory failed (Windows error " + Marshal.GetLastWin32Error() + ")."; return 1; }
            IntPtr loadLibrary = GetProcAddress(GetModuleHandleW("kernel32.dll"), "LoadLibraryW");
            if (loadLibrary == IntPtr.Zero) { message = "LoadLibraryW was not found in kernel32."; return 1; }
            IntPtr t = CreateRemoteThread(p, IntPtr.Zero, UIntPtr.Zero, loadLibrary, mem, 0, IntPtr.Zero);
            if (t == IntPtr.Zero) { message = "CreateRemoteThread failed (Windows error " + Marshal.GetLastWin32Error() + ")."; return 1; }
            uint wait = WaitForSingleObject(t, 15000);
            uint code;
            GetExitCodeThread(t, out code);
            CloseHandle(t);
            if (wait != 0) { message = "The game did not finish loading the DLL within 15 s."; return 1; }
            if (code == 0)
            {
                message = "LoadLibraryW failed in the game: the DLL was refused (blocked by Windows, wrong architecture, or a missing dependency).";
                return 1;
            }
            // The small path buffer is left in the game; freeing it while the game may still read it is not worth it.
            return 0;
        }
        finally { CloseHandle(p); }
    }
}
'@

Say "waiting for $($names -join '.exe, ').exe (start the game now; Ctrl+C to cancel)"
$started = Get-Date
$proc = $null
while ($null -eq $proc) {
    foreach ($n in $names) {
        $proc = Get-Process -Name $n -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($null -ne $proc) { break }
    }
    if ($null -ne $proc) { break }
    if ($Timeout -gt 0 -and ((Get-Date) - $started).TotalSeconds -ge $Timeout) {
        Say "gave up: $($names -join '.exe, ').exe did not start within $Timeout s."
        exit 5
    }
    Start-Sleep -Milliseconds 500
}
Start-Sleep -Seconds 2

$msg = ''
$code = [GhstInject]::Load($proc.Id, $Dll, [ref]$msg)
$name = "$($proc.ProcessName).exe ($($proc.Id))"
switch ($code) {
    0 {
        Say "loaded $Dll into $name."
        Say 'In the game, press F4 for the menu. The log is ghst-trainer.log beside the DLL; look for:'
        Say '  "ghst-trainer <version> loaded from ... into larp.exe"'
        Say '  "init: chose larp-image-... (LARP''s copy) as the game''s image ... hooked its call ..."'
        Say '  "init: ready: the game rows work now"'
    }
    2 { Say $msg }
    default { Say "could not load into ${name}: $msg" }
}
exit $code
