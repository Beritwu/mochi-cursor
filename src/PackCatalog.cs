using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

namespace Mochi {
 public sealed class CharacterPack {
  public int formatVersion {get;set;}
  public string id {get;set;}
  public string displayName {get;set;}
  public string author {get;set;}
  public string version {get;set;}
  public string license {get;set;}
  public Dictionary<string,string> frames {get;set;}
  [ScriptIgnore] public string Root {get;internal set;}
 }
 public static class PackCatalog {
  static readonly Regex IdPattern=new Regex("^[a-z0-9][a-z0-9-]{0,39}$",RegexOptions.CultureInvariant);
  static readonly Regex PngPath=new Regex(@"^(?:[A-Za-z0-9_-]+/)*[A-Za-z0-9_-]+\.png$",RegexOptions.CultureInvariant);
  public static string Key(string state,int direction,double phase){
   return PetCore.ArtFrame("black",state,direction,phase).Replace("black-directions/","directions/");
  }
  public static HashSet<string> RequiredKeys(){
   var set=new HashSet<string>(StringComparer.Ordinal);
   foreach(string s in PetCore.Frames.Keys)for(int d=0;d<8;d++)for(int i=0;i<128;i++)set.Add(Key(s,d,i/128.0));
   return set;
  }
  public static bool ValidId(string value){return value!=null&&IdPattern.IsMatch(value);}
  public static bool ValidRelativePng(string value){return value!=null&&value.Length<=180&&PngPath.IsMatch(value);}
  static void RejectLink(string path){
   if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)throw new InvalidDataException("Pack links are not supported.");
  }
  static string Resolve(CharacterPack pack,string relative){
   if(!ValidRelativePng(relative))throw new InvalidDataException("Invalid PNG path.");
   string root=Path.GetFullPath(pack.Root).TrimEnd(Path.DirectorySeparatorChar);
   string path=root;
   foreach(string part in relative.Split('/')){path=Path.Combine(path,part);RejectLink(path);}
   string full=Path.GetFullPath(path);
   if(!full.StartsWith(root+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))throw new InvalidDataException("PNG outside pack.");
   if(!File.Exists(full))throw new InvalidDataException("Missing PNG.");
   return full;
  }
  public static CharacterPack Read(string directory) {
   string root=Path.GetFullPath(directory);RejectLink(root);
   string manifest=Path.Combine(root,"manifest.json");RejectLink(manifest);
   if(new FileInfo(manifest).Length>128*1024)throw new InvalidDataException("Manifest too large.");
   var serializer=new JavaScriptSerializer{MaxJsonLength=128*1024,RecursionLimit=12};
   var pack=serializer.Deserialize<CharacterPack>(File.ReadAllText(manifest));
   if(pack==null||pack.formatVersion!=1||!ValidId(pack.id)||!String.Equals(Path.GetFileName(root.TrimEnd(Path.DirectorySeparatorChar)),pack.id,StringComparison.Ordinal)||String.IsNullOrWhiteSpace(pack.displayName)||pack.displayName.Length>100||pack.frames==null||pack.frames.Count>256)throw new InvalidDataException("Invalid character pack metadata.");
   if(String.IsNullOrWhiteSpace(pack.author)||String.IsNullOrWhiteSpace(pack.version)||String.IsNullOrWhiteSpace(pack.license))throw new InvalidDataException("Author, version and license are required.");
   pack.Root=root;
   foreach(string key in RequiredKeys())if(!pack.frames.ContainsKey(key))throw new InvalidDataException("Missing animation frame: "+key);
   foreach(var pair in pack.frames){
    if(!Regex.IsMatch(pair.Key,@"^(?:[A-Za-z0-9_-]+/)*[A-Za-z0-9_-]+$"))throw new InvalidDataException("Invalid frame key.");
    Resolve(pack,pair.Value);
   }
   return pack;
  }
  public static Dictionary<string,CharacterPack> Discover(string directory,out List<string> errors){
   var result=new Dictionary<string,CharacterPack>(StringComparer.Ordinal);errors=new List<string>();
   if(!Directory.Exists(directory))return result;
   RejectLink(directory);string[] folders=Directory.GetDirectories(directory);Array.Sort(folders,StringComparer.Ordinal);
   foreach(string folder in folders){
    if(result.Count>=32)break;
    if(!File.Exists(Path.Combine(folder,"manifest.json")))continue;
    try{CharacterPack p=Read(folder);result.Add(p.id,p);}
    catch(Exception ex){errors.Add(Path.GetFileName(folder)+": "+ex.Message);}
   }
   return result;
  }
  static int Be32(byte[] b,int i){return (b[i]<<24)|(b[i+1]<<16)|(b[i+2]<<8)|b[i+3];}
  public static Dictionary<string,Bitmap> LoadFrames(CharacterPack pack){
   var result=new Dictionary<string,Bitmap>(StringComparer.Ordinal);long pixels=0;
   try{
    foreach(var pair in pack.frames){
     string path=Resolve(pack,pair.Value);
     using(var stream=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read)){
      if(stream.Length<24||stream.Length>4*1024*1024)throw new InvalidDataException("PNG size rejected: "+pair.Key);
      byte[] header=new byte[24];if(stream.Read(header,0,24)!=24||header[0]!=137||header[1]!=80||header[2]!=78||header[3]!=71||header[4]!=13||header[5]!=10||header[6]!=26||header[7]!=10||header[12]!=73||header[13]!=72||header[14]!=68||header[15]!=82)throw new InvalidDataException("Only PNG assets are supported.");
      int w=Be32(header,16),h=Be32(header,20);
      if(w<16||h<16||w>512||h>512||w!=h||(pixels+=(long)w*h)>32000000L)throw new InvalidDataException("PNG dimensions or pack budget rejected.");
      stream.Position=0;
      using(var image=Image.FromStream(stream,true,true)){if(image.Width!=w||image.Height!=h)throw new InvalidDataException("Invalid PNG.");result.Add(pair.Key,new Bitmap(image));}
     }
    }
    return result;
   }catch{foreach(var f in result.Values)f.Dispose();throw;}
  }
 }
}
