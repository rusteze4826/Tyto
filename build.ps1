# Builds what is here: Tyto, the visualizer on its own, or both. Needs Rust (stable, x86_64-pc-windows-gnu); nothing else.
#   .\build.ps1            the finished programs, in the folder "out"
#   .\build.ps1 -Diag      the same, and Tyto-Test-Setup.exe, which keeps a log, tests itself and writes a report
#   .\build.ps1 -Fast      a quick build with the checking tools in it, left in the build folder
#   .\build.ps1 -Test      runs the tests
param([switch]$Fast, [switch]$Test, [switch]$Diag)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
# Outside OneDrive, which would upload every one of the thousands of files a build makes.
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$env:TEMP\tyto-build" }
$cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe"
$tools = "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
$env:PATH = "$tools;$env:PATH"
$ErrorActionPreference = 'Continue'
$common = '--manifest-path', "$here\Cargo.toml", '--message-format', 'short'
& "$here\shader.ps1"
if ($Test) { & $cargo test --profile fast --features shots --workspace --manifest-path "$here\Cargo.toml"; exit $LASTEXITCODE }
# Where it was built is nobody's business, and would otherwise stand in the finished program.
if (-not $Fast) { $env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$here=tyto" -join [char]0x1f }
if ($Fast) { & $cargo build --profile fast --features shots @common } else { & $cargo build --release @common }
if ($LASTEXITCODE) { exit $LASTEXITCODE }

# Icon, version and manifest go in afterwards, with Windows' own call for it.
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Text; using System.Runtime.InteropServices;
public static class Res {
  [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr BeginUpdateResource(string file, bool clear);
  [DllImport("kernel32", SetLastError = true)] static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, int size);
  [DllImport("kernel32", SetLastError = true)] static extern bool EndUpdateResource(IntPtr h, bool discard);
  static void Block(BinaryWriter w, string key, ushort type, Action value, int count) {
    long at = w.BaseStream.Position;
    w.Write((ushort)0); w.Write((ushort)count); w.Write(type); w.Write(Encoding.Unicode.GetBytes(key + "\0")); Pad(w);
    value();
    long end = w.BaseStream.Position; w.BaseStream.Position = at; w.Write((ushort)(end - at)); w.BaseStream.Position = end; Pad(w);
  }
  static void Pad(BinaryWriter w) { while (w.BaseStream.Position % 4 != 0) w.Write((byte)0); }
  static byte[] Version(string name, string text) {
    var p4 = Array.ConvertAll(text.Split('.'), uint.Parse); uint hi = p4[0] << 16 | p4[1], lo = p4[2] << 16;
    var m = new MemoryStream(); var w = new BinaryWriter(m);
    Block(w, "VS_VERSION_INFO", 0, () => {
      foreach (uint x in new uint[] { 0xFEEF04BD, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0 }) w.Write(x);
      Block(w, "StringFileInfo", 1, () => Block(w, "040904B0", 1, () => {
        foreach (var p in new[] { new[] { "CompanyName", "Tyto" }, new[] { "FileDescription", name }, new[] { "ProductName", name }, new[] { "InternalName", name }, new[] { "LegalCopyright", "MIT licence" }, new[] { "FileVersion", text }, new[] { "ProductVersion", text } })
          Block(w, p[0], 1, () => w.Write(Encoding.Unicode.GetBytes(p[1] + "\0")), p[1].Length + 1);
      }, 0), 0);
      Block(w, "VarFileInfo", 1, () => Block(w, "Translation", 0, () => w.Write(0x04B00409), 4), 0);
    }, 52);
    return m.ToArray();
  }
  public static void Add(string exe, string[] icons, string manifest, string name, string text) {
    IntPtr h = BeginUpdateResource(exe, false);
    if (h == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    bool ok = true; ushort one = 0;
    // The first is the program's own, the others are for the tray: names::Mood has the same numbers.
    for (int k = 0; k < icons.Length; k++) {
      byte[] b = File.ReadAllBytes(icons[k]); int n = BitConverter.ToUInt16(b, 4);
      var group = new MemoryStream(); var g = new BinaryWriter(group); g.Write(b, 0, 6);
      for (int i = 0; i < n; i++) {
        int e = 6 + 16 * i, size = BitConverter.ToInt32(b, e + 8), at = BitConverter.ToInt32(b, e + 12);
        var data = new byte[size]; Array.Copy(b, at, data, 0, size); one++;
        ok &= UpdateResource(h, (IntPtr)3, (IntPtr)one, 0, data, size);
        g.Write(b, e, 12); g.Write(one);
      }
      ok &= UpdateResource(h, (IntPtr)14, (IntPtr)(k + 1), 0, group.ToArray(), (int)group.Length);
    }
    var v = Version(name, text); var x = Encoding.UTF8.GetBytes(manifest);
    ok &= UpdateResource(h, (IntPtr)16, (IntPtr)1, 0, v, v.Length);
    ok &= UpdateResource(h, (IntPtr)24, (IntPtr)1, 0, x, x.Length);
    if (!EndUpdateResource(h, !ok) || !ok) throw new System.ComponentModel.Win32Exception();
  }
}
'@
# Runs as whoever starts it; Windows only asks when a change needs an administrator.
$manifest = @'
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility>
  <dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="amd64" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
</assembly>
'@
# What a program is called and which version it is stands in its app.rs, and nowhere else.
$parts = foreach ($f in "$here\src\app.rs", "$here\src\solo\app.rs") {
    if (Test-Path $f) {
        $t = [IO.File]::ReadAllText($f)
        $word = { param($n) [regex]::Match($t, "const ${n}: &str = `"([^`"]*)`"").Groups[1].Value }
        @{ Name = & $word NAME; Version = & $word VERSION; File = (& $word FILE).Replace(' ', '-'); Setup = & $word SETUP; Icon = & $word ICON }
    }
}
function Complete-Exe([string]$From, [string]$To, $Part) {
    if ($From -ne $To) { Copy-Item $From $To -Force }
    $icons = [string[]]($Part.Icon, 'good', 'bad', 'desk', 'both' | ForEach-Object { "$here\icons\$_.ico" })
    [Res]::Add($To, $icons, $manifest, $Part.Name, $Part.Version)
}
if ($Fast) { foreach ($p in $parts) { $f = "$env:CARGO_TARGET_DIR\fast\$($p.File)"; Complete-Exe $f $f $p }; exit 0 }
$out = "$here\out"
New-Item -ItemType Directory -Force $out | Out-Null
foreach ($p in $parts) { Complete-Exe "$env:CARGO_TARGET_DIR\release\$($p.File)" "$out\$($p.Setup)" $p }
if ($Diag -and (Test-Path "$here\src\report.rs")) {
    & $cargo build --release --features diag --bin Tyto @common
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    Complete-Exe "$env:CARGO_TARGET_DIR\release\Tyto.exe" "$out\Tyto-Test-Setup.exe" $parts[0]
}
Get-ChildItem $out -Filter *.exe | ForEach-Object { "$($_.Name)  $([math]::Round($_.Length / 1KB)) KB" }