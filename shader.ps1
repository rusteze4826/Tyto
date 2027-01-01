# Turns src\light.hlsl into what the graphics chip reads, with the compiler that is part of Windows. build.ps1 calls it.
#   -From 255   only what comes after the first 255 programs, for when nothing before them was touched
#   -Only 3,7   only these programs
param([switch]$Force, [int]$From = 0, [int[]]$Only = @())
$ErrorActionPreference = 'Stop'
$text = "$PSScriptRoot\src\light.hlsl"
$to = "$PSScriptRoot\src\light.bin"
$stamp = (Get-Item -LiteralPath $text).LastWriteTimeUtc
if (-not $Force -and (Test-Path -LiteralPath $to) -and (Get-Item -LiteralPath $to).LastWriteTimeUtc -ge $stamp) { exit 0 }
Add-Type -TypeDefinition @'
using System; using System.IO; using System.Runtime.InteropServices;
public static class Hlsl {
  [ComImport, Guid("8BA5FB08-5195-40E2-AC58-0D989C3A0102"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] interface IBlob { [PreserveSig] IntPtr Data(); [PreserveSig] IntPtr Size(); }
  [DllImport("d3dcompiler_47.dll")] static extern int D3DCompile(byte[] src, IntPtr n, [MarshalAs(UnmanagedType.LPStr)] string name, IntPtr defs, IntPtr inc, [MarshalAs(UnmanagedType.LPStr)] string entry, [MarshalAs(UnmanagedType.LPStr)] string target, uint flags, uint more, out IBlob code, out IBlob errors);
  [DllImport("d3dcompiler_47.dll")] static extern int D3DStripShader(byte[] code, IntPtr n, uint what, out IBlob less);
  [DllImport("cabinet.dll", SetLastError = true)] static extern bool CreateCompressor(uint how, IntPtr memory, out IntPtr c);
  [DllImport("cabinet.dll", SetLastError = true)] static extern bool Compress(IntPtr c, byte[] from, IntPtr n, byte[] to, IntPtr room, out IntPtr used);
  [DllImport("cabinet.dll")] static extern bool CloseCompressor(IntPtr c);
  // A quarter of the size, and unpacked in a moment when it is first needed. 5 is LZMS.
  static byte[] Pack(byte[] b) {
    IntPtr c, used; if (!CreateCompressor(5, IntPtr.Zero, out c)) throw new Exception("no compressor");
    var to = new byte[b.Length + 4096]; bool ok = Compress(c, b, (IntPtr)b.Length, to, (IntPtr)to.Length, out used); CloseCompressor(c);
    if (!ok) throw new Exception("could not be packed"); Array.Resize(ref to, (int)used); return to;
  }
  static byte[] Read(IBlob b) { var a = new byte[(int)b.Size()]; Marshal.Copy(b.Data(), a, 0, a.Length); return a; }
  static byte[] Make(string from, string entry, string target) {
    var src = File.ReadAllBytes(from); IBlob code, err;
    int r = D3DCompile(src, (IntPtr)src.Length, "light.hlsl", IntPtr.Zero, IntPtr.Zero, entry, target, 0x8000, 0, out code, out err); // optimise as far as it goes
    string say = err == null ? "" : System.Text.Encoding.ASCII.GetString(Read(err)).TrimEnd('\0', '\n');
    if (r < 0) throw new Exception(say);
    // Names and notes for people who look for faults are of no use to the chip.
    var all = Read(code); IBlob less; return D3DStripShader(all, (IntPtr)all.Length, 7, out less) < 0 ? all : Read(less);
  }
  // The first is for the corners, the others are the looks, the bar and what smooths edges. Each has its length before it, as it
  // is and packed.
  public static string All(string from, int looks, string to, int first, int[] only) {
    if (only.Length > 0) first = looks;
    string say;
    // What is there already, packed as it is.
    var kept = new byte[looks + 1][]; var size = new int[looks + 1];
    if (first > 0) using (var r = new BinaryReader(File.OpenRead(to))) for (int i = 0; i <= first && r.BaseStream.Position < r.BaseStream.Length; i++) { size[i] = r.ReadInt32(); kept[i] = r.ReadBytes(r.ReadInt32()); }
    foreach (int i in only) kept[i + 1] = null;
    using (var w = new BinaryWriter(File.Create(to + ".new"))) {
      // Several at a time, but never so many that nothing else gets a turn.
      var all = new byte[looks + 1][]; var how = new System.Threading.Tasks.ParallelOptions { MaxDegreeOfParallelism = Math.Max(1, Environment.ProcessorCount / 2) };
      try { System.Threading.Tasks.Parallel.For(-1, looks, how, i => { if (kept[i + 1] == null) all[i + 1] = i < 0 ? Make(from, "vs", "vs_5_0") : Make(from, "p" + i, "ps_5_0"); }); } catch (AggregateException e) { throw e.InnerException; }
      long whole = 0; for (int i = 0; i <= looks; i++) { var p = kept[i] ?? Pack(all[i]); int n = kept[i] == null ? all[i].Length : size[i]; whole += n; w.Write(n); w.Write(p.Length); w.Write(p); }
      say = "light.bin: " + w.BaseStream.Position + " bytes for " + looks + " programs of " + whole;
    }
    File.Delete(to); File.Move(to + ".new", to); return say;
  }
}
'@
# The last program there is says how many there are.
$many = [int]([regex]::Matches([IO.File]::ReadAllText($text), 'float4 p(\d+)\(') | Select-Object -Last 1).Groups[1].Value + 1
try { [Hlsl]::All($text, $many, $to, $From, $Only) } catch { if (Test-Path -LiteralPath "$to.new") { Remove-Item -LiteralPath "$to.new" }; throw }
