param(
    [Parameter(Mandatory)][string]$ReferenceExecutable,
    [string]$InstalledExecutable
)
$ErrorActionPreference='Stop'
if(-not ('EyraxBuild.NsisPayload' -as [type])){
    Add-Type -TypeDefinition @'
using System;
using System.IO;
using System.Text;
using System.Security.Cryptography;
namespace EyraxBuild {
  public sealed class PayloadHash {
    public string ReferenceSHA256, ExpectedNsisSHA256;
    public long Bytes, MarkerOffset;
  }
  public static class NsisPayload {
    static string Hash(byte[] bytes) {
      using (var sha=SHA256.Create()) { return BitConverter.ToString(sha.ComputeHash(bytes)).Replace("-", ""); }
    }
    public static PayloadHash Inspect(string path) {
      if((File.GetAttributes(path)&(FileAttributes.Directory|FileAttributes.ReparsePoint))!=0) throw new IOException("Regular reference required");
      byte[] bytes;
      using(var file=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read)) {
        if(file.Length==0||file.Length>512L*1024*1024) throw new IOException("Reference size");
        bytes=new byte[(int)file.Length];
        int read=0; while(read<bytes.Length) { int n=file.Read(bytes,read,bytes.Length-read); if(n==0) throw new IOException("Reference truncated"); read+=n; }
      }
      byte[] marker=Encoding.ASCII.GetBytes("__TAURI_BUNDLE_TYPE_VAR_UNK");
      int found=-1;
      for(int i=0;i<=bytes.Length-marker.Length;i++) {
        if(bytes[i]!=marker[0]) continue;
        int j=1; while(j<marker.Length&&bytes[i+j]==marker[j]) j++;
        if(j==marker.Length) { if(found!=-1) throw new IOException("Multiple bundle markers"); found=i; }
      }
      if(found<0) throw new IOException("Unknown bundle marker");
      string original=Hash(bytes);
      bytes[found+marker.Length-3]=(byte)'N';
      bytes[found+marker.Length-2]=(byte)'S';
      bytes[found+marker.Length-1]=(byte)'S';
      return new PayloadHash { ReferenceSHA256=original, ExpectedNsisSHA256=Hash(bytes), Bytes=bytes.Length, MarkerOffset=found };
    }
  }
}
'@
}
$reference=(Resolve-Path -LiteralPath $ReferenceExecutable).Path
$result=[EyraxBuild.NsisPayload]::Inspect($reference)
$installedHash=$null
if($PSBoundParameters.ContainsKey('InstalledExecutable')){
    $installed=(Resolve-Path -LiteralPath $InstalledExecutable).Path
    if((Get-Item -LiteralPath $installed).PSIsContainer){throw 'Regular installed file required'}
    $installedHash=(Get-FileHash -LiteralPath $installed -Algorithm SHA256).Hash
    if($installedHash -ne $result.ExpectedNsisSHA256){throw 'Installed payload mismatch'}
}
[pscustomobject]@{ReferenceSHA256=$result.ReferenceSHA256;ExpectedNsisSHA256=$result.ExpectedNsisSHA256;Bytes=$result.Bytes;MarkerOffset=$result.MarkerOffset;InstalledSHA256=$installedHash;Matches=($null -ne $installedHash)}
