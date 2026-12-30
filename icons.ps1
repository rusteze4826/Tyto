# Draws Tyto's icons into icons\: the owl on its tile, and the owls for the tray. Green looks on calmly, red (something
# needs fixing) frowns, amber (the desktop or the file wheel needs fixing) has heavy lids, and with both the owl has a half of each.
#   .\icons.ps1            writes app.ico, music.ico (the visualizer), good.ico, bad.ico, desk.ico and both.ico
#   .\icons.ps1 -Sheet x   also paints all of them beside each other into the picture x
param([string]$Sheet)
$ErrorActionPreference = 'Stop'
if (-not ('Owl' -as [type])) {
    Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Collections.Generic; using System.Drawing; using System.Drawing.Drawing2D; using System.Drawing.Imaging; using System.IO;
public static class Owl {
  public static readonly int[] Sizes = { 16, 20, 24, 28, 32, 40, 48, 64, 256 };
  static Color C(int rgb) { return Color.FromArgb(255, Color.FromArgb(rgb)); }
  static GraphicsPath Round(float x, float y, float w, float h, float r) {
    var p = new GraphicsPath(); float d = 2 * r;
    p.AddArc(x, y, d, d, 180, 90); p.AddArc(x + w - d, y, d, d, 270, 90); p.AddArc(x + w - d, y + h - d, d, d, 0, 90); p.AddArc(x, y + h - d, d, d, 90, 90); p.CloseFigure();
    return p;
  }
  // The head on a field of 100 by 100: two ears, a brow that dips between them, a round chin.
  static GraphicsPath Head() {
    var p = new GraphicsPath();
    p.AddBezier(7, 5, 24, 12, 40, 20, 50, 33);
    p.AddBezier(50, 33, 60, 20, 76, 12, 93, 5);
    p.AddBezier(93, 5, 96, 22, 98, 38, 97, 54);
    p.AddBezier(97, 54, 96, 80, 75, 96, 50, 96);
    p.AddBezier(50, 96, 25, 96, 4, 80, 3, 54);
    p.AddBezier(3, 54, 2, 38, 4, 22, 7, 5);
    p.CloseFigure();
    return p;
  }
  // Everything of the face is a hole, so the bar behind shows through and it works on dark and on light.
  // `look`: how the left and the right eye look. 0 round, 1 frowning, 2 with heavy lids.
  static Region Face(int left, int right, int size) {
    bool tiny = size < 24;
    float r = tiny ? 19.5f : 19, cy = 55, dx = tiny ? 23 : 22.5f;
    var face = new Region(); face.MakeEmpty();
    for (int side = -1; side <= 1; side += 2) {
      float cx = 50 + side * dx; int look = side < 0 ? left : right;
      var eye = new GraphicsPath(); eye.AddEllipse(cx - r, cy - r, 2 * r, 2 * r);
      var one = new Region(eye);
      float q = tiny ? 8.5f : 9;
      var pupil = new GraphicsPath(); pupil.AddEllipse(cx - q - side * 2, cy - q + (look == 1 ? 5 : look == 2 ? 4 : 0), 2 * q, 2 * q);
      one.Exclude(pupil);
      if (look == 2) { var lid = new GraphicsPath(); lid.AddRectangle(new RectangleF(cx - 30, cy - 40, 60, 38)); one.Exclude(lid); }
      if (look == 1) {
        // The brow comes down towards the middle.
        var brow = new GraphicsPath();
        brow.AddPolygon(new[] { new PointF(cx + side * 30, cy - 40), new PointF(cx + side * 30, cy - 17), new PointF(cx - side * 30, cy + 3), new PointF(cx - side * 30, cy - 40) });
        one.Exclude(brow);
      }
      face.Union(one);
    }
    if (!tiny) {
      var beak = new GraphicsPath(); beak.AddPolygon(new[] { new PointF(50, 66), new PointF(57, 74), new PointF(50, 87), new PointF(43, 74) });
      face.Union(beak);
    }
    return face;
  }
  static void Paint(Graphics g, float x, float y, float s, int size, int look, int top, int bottom) { Paint(g, x, y, s, size, look, look, top, bottom, top, bottom); }
  static void Paint(Graphics g, float x, float y, float s, int size, int left, int right, int top, int bottom, int top2, int bottom2) {
    var old = g.Transform; g.TranslateTransform(x, y); g.ScaleTransform(s / 100, s / 100);
    var shape = new Region(Head()); shape.Exclude(Face(left, right, size));
    var half = shape.Clone(); half.Intersect(new RectangleF(50, -10, 60, 120)); shape.Exclude(new RectangleF(50, -10, 60, 120));
    using (var b = new LinearGradientBrush(new PointF(0, 0), new PointF(0, 100), C(top), C(bottom))) g.FillRegion(b, shape);
    using (var b = new LinearGradientBrush(new PointF(0, 0), new PointF(0, 100), C(top2), C(bottom2))) g.FillRegion(b, half);
    g.Transform = old;
  }
  // Regions have hard edges, so everything is drawn eight times as large and averaged.
  public static Bitmap Draw(string kind, int size) {
    int k = size >= 256 ? 4 : 8, n = size * k;
    using (var big = new Bitmap(n, n, PixelFormat.Format32bppPArgb)) {
      using (var g = Graphics.FromImage(big)) {
        g.SmoothingMode = SmoothingMode.AntiAlias;
        if (kind == "good") Paint(g, 0, 0, n, size, 0, 0x4ADE80, 0x16A34A);
        else if (kind == "bad") Paint(g, 0, 0, n, size, 1, 0xFF7A70, 0xDC2626);
        else if (kind == "desk") Paint(g, 0, 0, n, size, 2, 0xFFD54A, 0xE59A00);
        else if (kind == "both") Paint(g, 0, 0, n, size, 1, 2, 0xFF6A60, 0xD21F1F, 0xFFD54A, 0xE59A00);
        else if (kind == "music") {
          // The visualizer: the owl at night, over bars that dance.
          float m = size < 32 ? 0 : n * 0.035f, w = n - 2 * m;
          using (var t = Round(m, m, w, w, w * 0.27f)) {
            using (var b = new LinearGradientBrush(new PointF(0, m), new PointF(0, n - m + 1), C(0x3B2C6E), C(0x15102B))) g.FillPath(b, t);
            float[] tall = size < 32 ? new[] { 0.30f, 0.46f, 0.36f, 0.50f } : new[] { 0.20f, 0.36f, 0.27f, 0.44f, 0.31f, 0.38f, 0.22f };
            int[] tone = { 0xFF5C8A, 0xFF7E5F, 0xFFA45C, 0xFFC857, 0x7BE0AD, 0x4FC3F7, 0x8C7BFF };
            float cell = w * 0.80f / tall.Length, bar = cell * 0.62f, foot = m + w * 0.93f;
            if (size >= 24) {
            g.SetClip(t);
            for (int i = 0; i < tall.Length; i++) using (var p = Round(m + w * 0.10f + cell * i + (cell - bar) / 2, foot - w * tall[i], bar, w * tall[i], bar * 0.45f)) using (var b = new SolidBrush(C(tone[i * 7 / tall.Length]))) g.FillPath(b, p);
            g.ResetClip(); }
            if (size >= 40) using (var pen = new Pen(Color.FromArgb(56, 255, 255, 255), n * 0.012f)) { pen.Alignment = PenAlignment.Inset; g.DrawPath(pen, t); }
          }
          float s = w * (size < 24 ? 0.84f : size < 32 ? 0.66f : 0.56f);
          Paint(g, (n - s) / 2, m + w * (size < 24 ? 0.08f : size < 32 ? 0.03f : 0.09f), s, size, 0, 0xFFF4E6, 0xFFD2A0);
        }
        else {
          bool dark = kind == "app-dark"; float m = size < 32 ? 0 : n * 0.035f, w = n - 2 * m;
          using (var t = Round(m, m, w, w, w * 0.27f)) {
            using (var b = new LinearGradientBrush(new PointF(0, m), new PointF(0, n - m + 1), dark ? C(0x34302D) : C(0xFFA45C), dark ? C(0x1C1A18) : C(0xEE6F1E))) g.FillPath(b, t);
            if (size >= 40) using (var pen = new Pen(Color.FromArgb(dark ? 46 : 90, 255, 255, 255), n * 0.012f)) { pen.Alignment = PenAlignment.Inset; g.DrawPath(pen, t); }
          }
          float s = w * (size < 32 ? 0.82f : 0.72f), at = (n - s) / 2;
          Paint(g, at, at - n * 0.005f, s, size, 0, dark ? 0xFFAE66 : 0x2B1A10, dark ? 0xF07A26 : 0x1C110A);
        }
      }
      // Plain averaging: no ringing around the edges.
      var o = new Bitmap(size, size, PixelFormat.Format32bppPArgb);
      var a = big.LockBits(new Rectangle(0, 0, n, n), ImageLockMode.ReadOnly, big.PixelFormat); var b2 = o.LockBits(new Rectangle(0, 0, size, size), ImageLockMode.WriteOnly, o.PixelFormat);
      var src = new byte[n * n * 4]; var dst = new byte[size * size * 4];
      System.Runtime.InteropServices.Marshal.Copy(a.Scan0, src, 0, src.Length);
      for (int y = 0; y < size; y++) for (int x = 0; x < size; x++) for (int c = 0; c < 4; c++) {
        int sum = 0; for (int j = 0; j < k; j++) for (int i = 0; i < k; i++) sum += src[((y * k + j) * n + x * k + i) * 4 + c];
        dst[(y * size + x) * 4 + c] = (byte)((sum + k * k / 2) / (k * k));
      }
      System.Runtime.InteropServices.Marshal.Copy(dst, 0, b2.Scan0, dst.Length);
      big.UnlockBits(a); o.UnlockBits(b2);
      return o;
    }
  }
  public static void Save(string kind, string file, int[] sizes) {
    var all = new List<byte[]>();
    foreach (int s in sizes) using (var b = Draw(kind, s)) using (var straight = b.Clone(new Rectangle(0, 0, s, s), PixelFormat.Format32bppArgb)) { var m = new MemoryStream(); straight.Save(m, ImageFormat.Png); all.Add(m.ToArray()); }
    using (var w = new BinaryWriter(File.Create(file))) {
      w.Write((ushort)0); w.Write((ushort)1); w.Write((ushort)sizes.Length); int at = 6 + 16 * sizes.Length;
      for (int i = 0; i < sizes.Length; i++) { w.Write((byte)(sizes[i] % 256)); w.Write((byte)(sizes[i] % 256)); w.Write((ushort)0); w.Write((ushort)1); w.Write((ushort)32); w.Write(all[i].Length); w.Write(at); at += all[i].Length; }
      foreach (var b in all) w.Write(b);
    }
  }
  public static void Sheet(string file) {
    string[] kinds = { "app", "music", "good", "bad", "both" }; int[] sizes = { 16, 20, 24, 32, 48 };
    using (var o = new Bitmap(1470, 780)) using (var g = Graphics.FromImage(o)) {
      g.Clear(C(0x1F1D1C)); g.FillRectangle(new SolidBrush(C(0xF1EFED)), 0, 390, 1470, 390);
      for (int half = 0; half < 2; half++) for (int i = 0; i < 5; i++) {
        int x = 20 + i * 290, y = 20 + half * 390;
        using (var b = Draw(kinds[i], 256)) g.DrawImage(b, new Rectangle(x, y, 200, 200));
        int at = x; foreach (int s in sizes) { using (var b = Draw(kinds[i], s)) g.DrawImage(b, new Rectangle(at, y + 225, s, s)); at += s + 12; }
        g.InterpolationMode = InterpolationMode.NearestNeighbor; g.PixelOffsetMode = PixelOffsetMode.Half;
        using (var b = Draw(kinds[i], 16)) g.DrawImage(b, new Rectangle(x, y + 285, 80, 80)); using (var b = Draw(kinds[i], 24)) g.DrawImage(b, new Rectangle(x + 95, y + 285, 80, 80));
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
      }
      o.Save(file);
    }
  }
}
'@
}
$to = "$PSScriptRoot\icons"
if (-not (Test-Path $to)) { New-Item -ItemType Directory $to | Out-Null }
[Owl]::Save('app', "$to\app.ico", [Owl]::Sizes)
[Owl]::Save('music', "$to\music.ico", [Owl]::Sizes)
# The tray never shows more than 64.
foreach ($k in 'good', 'bad', 'desk', 'both') { [Owl]::Save($k, "$to\$k.ico", [int[]](16, 20, 24, 28, 32, 40, 48, 64)) }
if ($Sheet) { [Owl]::Sheet($Sheet) }
