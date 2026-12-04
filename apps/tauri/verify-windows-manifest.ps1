param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference='Stop'
$path=(Resolve-Path -LiteralPath $Executable).Path
if (-not ('EyraxBuild.ManifestResources' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Runtime.InteropServices;
namespace EyraxBuild {
  public sealed class ManifestResources {
    public string[] Names;
    public byte[] Bytes;
    [UnmanagedFunctionPointer(CallingConvention.Winapi)]
    private delegate bool NameCallback(IntPtr module, IntPtr type, IntPtr name, IntPtr param);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern IntPtr LoadLibraryExW(string file, IntPtr handle, uint flags);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern bool EnumResourceNamesW(IntPtr module, IntPtr type, NameCallback callback, IntPtr param);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern IntPtr FindResourceW(IntPtr module, IntPtr name, IntPtr type);
    [DllImport("kernel32.dll", SetLastError=true)]
    private static extern uint SizeofResource(IntPtr module, IntPtr resource);
    [DllImport("kernel32.dll", SetLastError=true)]
    private static extern IntPtr LoadResource(IntPtr module, IntPtr resource);
    [DllImport("kernel32.dll")]
    private static extern IntPtr LockResource(IntPtr resource);
    [DllImport("kernel32.dll")]
    private static extern bool FreeLibrary(IntPtr module);
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    private struct ActivationContext {
      public uint Size, Flags;
      [MarshalAs(UnmanagedType.LPWStr)] public string Source;
      public ushort Architecture, Language;
      [MarshalAs(UnmanagedType.LPWStr)] public string AssemblyDirectory;
      public IntPtr ResourceName;
      [MarshalAs(UnmanagedType.LPWStr)] public string ApplicationName;
      public IntPtr Module;
    }
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    private static extern IntPtr CreateActCtxW(ref ActivationContext context);
    [DllImport("kernel32.dll")]
    private static extern void ReleaseActCtx(IntPtr context);
    public static void ValidateWindowsActivation(string path) {
      var context=new ActivationContext { Size=(uint)Marshal.SizeOf(typeof(ActivationContext)), Flags=0x8, Source=path, ResourceName=new IntPtr(1) };
      var handle=CreateActCtxW(ref context);
      if(handle==new IntPtr(-1)) throw new Win32Exception(Marshal.GetLastWin32Error());
      ReleaseActCtx(handle);
    }
    public static ManifestResources Read(string path) {
      // Map resources only: do not execute the application or load its imports.
      var module=LoadLibraryExW(path, IntPtr.Zero, 0x2 | 0x20);
      if(module==IntPtr.Zero) throw new Win32Exception(Marshal.GetLastWin32Error());
      try {
        var names=new List<string>();
        NameCallback callback=(m,t,n,p)=>{names.Add(n.ToInt64()<=65535 ? "#"+n.ToInt64() : Marshal.PtrToStringUni(n)); return true;};
        if(!EnumResourceNamesW(module, new IntPtr(24), callback, IntPtr.Zero)) throw new Win32Exception(Marshal.GetLastWin32Error());
        var resource=FindResourceW(module, new IntPtr(1), new IntPtr(24));
        if(resource==IntPtr.Zero) throw new Win32Exception(Marshal.GetLastWin32Error());
        var size=SizeofResource(module, resource);
        if(size==0 || size>1048576) throw new InvalidOperationException("Invalid manifest size");
        var bytes=new byte[size];
        var pointer=LockResource(LoadResource(module, resource));
        if(pointer==IntPtr.Zero) throw new Win32Exception(Marshal.GetLastWin32Error());
        Marshal.Copy(pointer, bytes, 0, bytes.Length);
        return new ManifestResources { Names=names.ToArray(), Bytes=bytes };
      } finally { FreeLibrary(module); }
    }
  }
}
'@
}
$resource=[EyraxBuild.ManifestResources]::Read($path)
if($resource.Names.Count -ne 1 -or $resource.Names[0] -ne '#1'){throw 'Debe existir un único manifiesto de aplicación con ID 1.'}
$settings=[Xml.XmlReaderSettings]::new()
$settings.DtdProcessing=[Xml.DtdProcessing]::Prohibit
$settings.XmlResolver=$null
$stream=[IO.MemoryStream]::new($resource.Bytes)
$reader=[Xml.XmlReader]::Create($stream,$settings)
try { $xml=[Xml.XmlDocument]::new(); $xml.XmlResolver=$null; $xml.Load($reader) }
finally { $reader.Dispose(); $stream.Dispose() }
$ns=[Xml.XmlNamespaceManager]::new($xml.NameTable)
$ns.AddNamespace('v1','urn:schemas-microsoft-com:asm.v1')
$ns.AddNamespace('v3','urn:schemas-microsoft-com:asm.v3')
$ns.AddNamespace('ws','http://schemas.microsoft.com/SMI/2016/WindowsSettings')
$identity=$xml.SelectSingleNode('/v1:assembly/v1:assemblyIdentity',$ns)
$level=$xml.SelectSingleNode('/v1:assembly/v3:trustInfo/v3:security/v3:requestedPrivileges/v3:requestedExecutionLevel',$ns)
$controls=$xml.SelectSingleNode('/v1:assembly/v1:dependency/v1:dependentAssembly/v1:assemblyIdentity[@name="Microsoft.Windows.Common-Controls"]',$ns)
$longPaths=$xml.SelectSingleNode('/v1:assembly/v3:application/v3:windowsSettings/ws:longPathAware',$ns)
if(!$identity -or $identity.name -ne 'EYRAX.PasswordStudio' -or !$level -or $level.level -ne 'asInvoker' -or $level.uiAccess -ne 'false' -or !$controls -or $controls.version -ne '6.0.0.0' -or !$longPaths -or $longPaths.InnerText -ne 'true') {
    throw 'El manifiesto no conserva identidad, privilegios normales, controles v6 y rutas largas.'
}
[EyraxBuild.ManifestResources]::ValidateWindowsActivation($path)
[pscustomobject]@{Executable=$path;ManifestResources=$resource.Names;ExecutionLevel=$level.level;UiAccess=$level.uiAccess;CommonControls=$controls.version;LongPaths=$true;WindowsActivationContext='valid'}
