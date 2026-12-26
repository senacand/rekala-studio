# SPDX-License-Identifier: MPL-2.0
param([Parameter(Mandatory)][string]$IconSource)
$ErrorActionPreference = 'Stop'
$Text = Get-Content -LiteralPath $IconSource -Raw
$Enum = [regex]::Match($Text,'(?s)enum Icon \{(.+?), Count\s*\}').Groups[1].Value
$Pen = $Text.Substring($Text.IndexOf('sealed class Pen {'))
$Pen = $Pen.Substring(0,$Pen.IndexOf("    IconSheet controlsArt;")).TrimEnd()
$Pen = $Pen.Substring(0,$Pen.Length-1)
$Pen = $Pen.Replace('18*18*AA*AA','40*40*AA*AA').Replace('Color32[]','byte[]').Replace('y0+size-1-y','y0+y')
$Pen = $Pen.Replace('new Color32(255,255,255,(byte)((coverage*255+AA*AA/2)/(AA*AA)))','(byte)((coverage*255+AA*AA/2)/(AA*AA))')
$Pen = $Pen.Replace('Mathf.Clamp01((u*dx+v*dy)*inv)','Math.Clamp((u*dx+v*dy)*inv,0f,1f)').Replace('Mathf.Deg2Rad','(MathF.PI/180f)').Replace('Mathf.','MathF.')
$Code = @"
using System;
public class ToolbarIcons {
 enum Icon {$Enum, Count}
 $Pen
 public static byte[] Atlas() {
  var pixels = new byte[640*(((int)Icon.Count+15)/16)*40]; var pen=new Pen();
  for (int i=0; i<(int)Icon.Count; i++){pen.Draw((Icon)i,40);pen.Blit(pixels,640,i%16*40,i/16*40);}
  return pixels;
 }
 public static byte[] Native() {
  const int stride=16*22;
  int count=(int)Icon.Count*2;
  var pixels=new byte[stride*((count+15)/16)*22];var pen=new Pen();
  for (int i=0; i<count; i++){pen.Draw((Icon)(i/2),i%2==0?16:18);pen.Blit(pixels,stride,i%16*22+2,i/16*22+2);}
  return pixels;
 }
}
"@
Add-Type -TypeDefinition $Code
[IO.File]::WriteAllBytes((Join-Path $PSScriptRoot '../assets/icons.alpha'),[ToolbarIcons]::Atlas())
[IO.File]::WriteAllBytes((Join-Path $PSScriptRoot '../assets/icons-native.alpha'),[ToolbarIcons]::Native())
[IO.File]::WriteAllText((Join-Path $PSScriptRoot '../assets/icons.txt'),$Enum)
