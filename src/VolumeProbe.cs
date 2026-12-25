using System;
using System.Runtime.InteropServices;
namespace Mochi {
 // Read-only CoreAudio endpoint meter. Never changes user volume or audio settings.
 [ComImport,Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator{}
 [ComImport,Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IDeviceEnumerator {
  [PreserveSig] int EnumAudioEndpoints(int flow,uint mask,out IntPtr collection);
  [PreserveSig] int GetDefaultAudioEndpoint(int flow,int role,out IDevice device);
 }
 [ComImport,Guid("D666063F-1587-4E43-81F1-B948E807363F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IDevice {
  [PreserveSig] int Activate(ref Guid iid,uint clsctx,IntPtr p,[MarshalAs(UnmanagedType.IUnknown)]out object obj);
 }
 [ComImport,Guid("5CDF2C82-841E-4546-9722-0CF74078229A"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IEndpointVolume {
  [PreserveSig]int RegisterControlChangeNotify(IntPtr cb);
  [PreserveSig]int UnregisterControlChangeNotify(IntPtr cb);
  [PreserveSig]int GetChannelCount(out uint count);
  [PreserveSig]int SetMasterVolumeLevel(float v,ref Guid ctx);
  [PreserveSig]int SetMasterVolumeLevelScalar(float v,ref Guid ctx);
  [PreserveSig]int GetMasterVolumeLevel(out float v);
  [PreserveSig]int GetMasterVolumeLevelScalar(out float v);
 }
 sealed class VolumeProbe:IDisposable {
  IDeviceEnumerator enumerator; IDevice device; IEndpointVolume endpoint;
  public bool Read(out float value){
   value=0;try {
    if(endpoint==null){enumerator=(IDeviceEnumerator)new MMDeviceEnumerator();if(enumerator.GetDefaultAudioEndpoint(0,1,out device)!=0){Dispose();return false;}Guid iid=typeof(IEndpointVolume).GUID;object obj;if(device.Activate(ref iid,23,IntPtr.Zero,out obj)!=0){Dispose();return false;}endpoint=(IEndpointVolume)obj;}
    if(endpoint.GetMasterVolumeLevelScalar(out value)==0)return true;
   }catch{}Dispose();return false;
  }
  public void Dispose(){if(endpoint!=null){Marshal.ReleaseComObject(endpoint);endpoint=null;}if(device!=null){Marshal.ReleaseComObject(device);device=null;}if(enumerator!=null){Marshal.ReleaseComObject(enumerator);enumerator=null;}}
 }
}
