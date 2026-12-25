using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Media;
using System.Runtime.InteropServices;
using System.Windows.Forms;

namespace Mochi {
 static class Program {
  [STAThread] static void Main(string[] args){
   if(Array.IndexOf(args,"--selftest")>=0){SelfTest();return;}
   try{Native.SetProcessDPIAware();}catch{}
   Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
   bool own;using(var mutex=new System.Threading.Mutex(true,"Local\\MochiCursorPetV01",out own)){
    if(!own)return;
    bool bench=Array.IndexOf(args,"--bench")>=0||Array.IndexOf(args,"--bench-active")>=0;using(var app=new PetForm(Array.IndexOf(args,"--smoke")>=0||Array.IndexOf(args,"--smoke-orange")>=0||bench,Array.IndexOf(args,"--smoke-orange")>=0,bench,Array.IndexOf(args,"--bench-active")>=0))Application.Run(app);
   }
  }
  static void SelfTest(){
   string dir=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"packs");
   List<string> errors;var packs=PackCatalog.Discover(dir,out errors);
   if(errors.Count>0)throw new InvalidDataException(String.Join("; ",errors.ToArray()));
   if(!packs.ContainsKey("black")||!packs.ContainsKey("orange"))throw new InvalidDataException("Missing example packs.");
   int artCases=0,decoded=0;
   foreach(var pack in packs.Values){
    var images=PackCatalog.LoadFrames(pack);
    try{decoded+=images.Count;
     foreach(string state in PetCore.Frames.Keys)for(int dir8=0;dir8<8;dir8++)for(int i=0;i<16;i++){
      string f=PackCatalog.Key(state,dir8,i/16.0);if(!images.ContainsKey(f))throw new InvalidDataException("Missing "+f);artCases++;
     }
    }finally{foreach(var image in images.Values)image.Dispose();}
   }
   File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"runtime-selftest.txt"),"PASS: "+packs.Count+" packs; "+decoded+" PNG decoded; "+artCases+" animation selections; no input hooks installed in self-test.");
  }
 }
 static class Native {
  [StructLayout(LayoutKind.Sequential)]public struct POINT{public int x,y;public POINT(int a,int b){x=a;y=b;}}
  [StructLayout(LayoutKind.Sequential)]public struct SIZE{public int cx,cy;public SIZE(int a,int b){cx=a;cy=b;}}
  [StructLayout(LayoutKind.Sequential,Pack=1)]public struct BLEND{public byte op,flags,alpha,format;}
  public delegate IntPtr MouseProc(int code,IntPtr msg,IntPtr param);
  public delegate void WinEventProc(IntPtr hook,uint ev,IntPtr hwnd,int obj,int child,uint thread,uint milliseconds);
  [DllImport("user32.dll")]public static extern IntPtr SetWinEventHook(uint min,uint max,IntPtr mod,WinEventProc cb,uint process,uint thread,uint flags);
  [DllImport("user32.dll")]public static extern bool UnhookWinEvent(IntPtr h);
  [StructLayout(LayoutKind.Sequential)]public struct CURSORINFO{public int cbSize,flags;public IntPtr cursor;public POINT pt;}
  [DllImport("user32.dll")]public static extern bool GetCursorInfo(ref CURSORINFO ci);
  [DllImport("user32.dll")]public static extern IntPtr LoadCursor(IntPtr h,IntPtr id);
  [DllImport("user32.dll")]public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")]public static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32.dll")]public static extern int ReleaseDC(IntPtr h,IntPtr dc);
  [DllImport("gdi32.dll")]public static extern IntPtr CreateCompatibleDC(IntPtr h);
  [DllImport("gdi32.dll")]public static extern IntPtr SelectObject(IntPtr dc,IntPtr h);
  [DllImport("gdi32.dll")]public static extern bool DeleteObject(IntPtr h);
  [DllImport("gdi32.dll")]public static extern bool DeleteDC(IntPtr h);
  [DllImport("user32.dll",SetLastError=true)]public static extern bool UpdateLayeredWindow(IntPtr h,IntPtr dst,ref POINT position,ref SIZE size,IntPtr src,ref POINT origin,uint key,ref BLEND blend,uint flags);
  [DllImport("user32.dll",SetLastError=true)]public static extern IntPtr SetWindowsHookEx(int id,MouseProc cb,IntPtr module,uint thread);
  [DllImport("user32.dll")]public static extern IntPtr CallNextHookEx(IntPtr hook,int code,IntPtr msg,IntPtr lparam);
  [DllImport("user32.dll")]public static extern bool UnhookWindowsHookEx(IntPtr hook);
  [DllImport("kernel32.dll",CharSet=CharSet.Auto)]public static extern IntPtr GetModuleHandle(string name);
  [DllImport("user32.dll")]public static extern bool DestroyIcon(IntPtr h);
  [DllImport("user32.dll")]public static extern bool ShowWindow(IntPtr h,int command);
  [DllImport("user32.dll")]public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll",CharSet=CharSet.Auto)]public static extern int GetClassName(IntPtr h,System.Text.StringBuilder s,int n);
  [DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out RECT r);
  [StructLayout(LayoutKind.Sequential)]public struct RECT{public int Left,Top,Right,Bottom;}
 }
 sealed class PetForm:Form {
  readonly VolumeProbe volumeProbe=new VolumeProbe();long nextVolumeCheck=0;float lastSystemVolume=-1;bool systemVolumeAvailable=false;readonly Stopwatch clock=Stopwatch.StartNew();readonly PetCore core=new PetCore(0);
  Dictionary<string,Bitmap> art=new Dictionary<string,Bitmap>();readonly Dictionary<string,CharacterPack> packs;readonly List<string> packErrors;
  readonly Dictionary<string,byte[]> sounds=new Dictionary<string,byte[]>();
  readonly string assetDir=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"assets");
  readonly NotifyIcon tray; readonly Timer timer; readonly Native.MouseProc mouseProc;
  IntPtr hook=IntPtr.Zero,dragHook=IntPtr.Zero;readonly Native.WinEventProc windowHook;readonly IntPtr waitCursor=Native.LoadCursor(IntPtr.Zero,new IntPtr(32514)),busyCursor=Native.LoadCursor(IntPtr.Zero,new IntPtr(32650));bool windowMoving=false,autoLoading=false;Color laserColor=Color.FromArgb(225,255,60,55);string coat="black";readonly HashSet<string> mutedActions=new HashSet<string>(); bool hidden=false,quiet=false,laser=false,park=false,suppressed=false; double speed=1;int petSize=112, volume=0;
  string previousState="",lastFrame="";long lastSound=-1000;Point lastLoc=new Point(int.MinValue,int.MinValue);
  float lastPhase=-1; SoundPlayer player; MemoryStream stream; Icon icon;
  readonly bool smoke,bench,benchActive; bool nativeRenderOk; long smokeStart; double benchCpu; int benchPresents=0; public PetForm(bool smokeMode,bool orangeMode,bool benchMode,bool activeMode){smoke=smokeMode;bench=benchMode;benchActive=activeMode;park=smoke;if(orangeMode)coat="orange";
   FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;StartPosition=FormStartPosition.Manual;Size=new Size(192,192);
   packs=PackCatalog.Discover(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"packs"),out packErrors);
   if(!packs.ContainsKey(coat))throw new InvalidDataException("Default character pack missing.");
   art=PackCatalog.LoadFrames(packs[coat]);
   foreach(string path in Directory.GetFiles(assetDir,"*.wav"))sounds[Path.GetFileNameWithoutExtension(path)]=File.ReadAllBytes(path);
   using(var b=new Bitmap(art["idle"],32,32)){IntPtr h=b.GetHicon();icon=(Icon)Icon.FromHandle(h).Clone();Native.DestroyIcon(h);}
   tray=new NotifyIcon{Icon=icon,Visible=true,Text="Mochi 鼠标猫咪"};var menu=new ContextMenuStrip();
   Item(menu,"隐藏 / 显示",delegate{hidden=!hidden;RefreshVisibility();});
   Item(menu,"固定角落 / 跟随鼠标",delegate{park=!park;lastFrame="";});
   Item(menu,"勿扰（暂停动作、声音）",delegate{quiet=!quiet;RefreshVisibility();});
   Item(menu,"激光热点（原系统光标保持不变）",delegate{laser=!laser;lastFrame="";});
   var colors=new ToolStripMenuItem("热点颜色");foreach(var kv in new Dictionary<string,Color>{{"红",Color.FromArgb(225,255,60,55)},{"青",Color.FromArgb(225,0,220,220)},{"金",Color.FromArgb(225,255,205,40)},{"白",Color.FromArgb(225,255,255,255)}}){Color c=kv.Value;Item(colors.DropDown,kv.Key,delegate{laserColor=c;laser=true;lastFrame="";});}menu.Items.Add(colors);
   var coats=new ToolStripMenuItem("Character / 角色");foreach(var pair in packs){string id=pair.Key;Item(coats.DropDown,pair.Value.displayName,delegate{SwitchPack(id);});}menu.Items.Add(coats);if(packErrors.Count>0)Item(menu,"Pack errors / 角色包错误",delegate{MessageBox.Show(String.Join(Environment.NewLine,packErrors.ToArray()),"Mochi");});
   var sizes=new ToolStripMenuItem("大小");foreach(int s in new[]{78,112,160}){int v=s;Item(sizes.DropDown,s+" px",delegate{petSize=v;lastFrame="";});}menu.Items.Add(sizes);
   var sp=new ToolStripMenuItem("动画速度");foreach(double s in new[]{.5,1.0,1.5}){double v=s;Item(sp.DropDown,s+"x",delegate{speed=v;});}menu.Items.Add(sp);
   var vol=new ToolStripMenuItem("动作音效");foreach(int s in new[]{0,25,50,100}){int v=s;Item(vol.DropDown,s+"%",delegate{volume=v;if(v==0&&player!=null)player.Stop();});}menu.Items.Add(vol);var audioActions=new ToolStripMenuItem("单项音效开关");foreach(string key in sounds.Keys){string a=key;var item=new ToolStripMenuItem(key){Checked=true,CheckOnClick=true};item.Click+=delegate{if(item.Checked)mutedActions.Remove(a);else mutedActions.Add(a);};audioActions.DropDownItems.Add(item);}menu.Items.Add(audioActions);
   var act=new ToolStripMenuItem("动作预览");var labels=new Dictionary<string,string>{{"idle","待机"},{"walk","走路"},{"run","奔跑"},{"sit","坐下"},{"load","等待"},{"lie","趴下"},{"sleep","睡觉"},{"wake","醒来"},{"left","左爪"},{"right","右爪"},{"both","双爪"},{"fall","摔倒"},{"purr","呼噜"},{"stretch","伸展"},{"meow","喵叫"},{"roll","翻滚"}};
   foreach(var key in PetCore.Frames.Keys){string s=key;Item(act.DropDown,labels[s],delegate{core.Play(s,clock.ElapsedMilliseconds,s=="load"||s=="sleep");});}menu.Items.Add(act);
   menu.Items.Add(new ToolStripSeparator());Item(menu,"退出",delegate{Close();});tray.ContextMenuStrip=menu;tray.DoubleClick+=delegate{hidden=!hidden;RefreshVisibility();};
   mouseProc=MouseHook;windowHook=WindowMoveHook;timer=new Timer{Interval=33};timer.Tick+=delegate{RenderTick();};
   Shown+=delegate{InstallHook();smokeStart=clock.ElapsedMilliseconds;benchCpu=Process.GetCurrentProcess().TotalProcessorTime.TotalMilliseconds;if(benchActive){core.Pointer(100,100,smokeStart);core.Pointer(20,180,smokeStart+1);core.Play("run",smokeStart,true);}timer.Start();RenderTick();};FormClosed+=delegate{timer.Stop();UninstallHook();tray.Visible=false;};
  }
  void SwitchPack(string id){
   if(id==coat)return;
   Dictionary<string,Bitmap> replacement=null;
   try{replacement=PackCatalog.LoadFrames(packs[id]);var previous=art;art=replacement;replacement=null;coat=id;lastFrame="";
    foreach(var image in previous.Values)image.Dispose();
    using(var image=new Bitmap(art["idle"],32,32)){IntPtr h=image.GetHicon();var next=(Icon)Icon.FromHandle(h).Clone();Native.DestroyIcon(h);tray.Icon=next;icon.Dispose();icon=next;}
   }catch(Exception ex){if(replacement!=null)foreach(var image in replacement.Values)image.Dispose();MessageBox.Show(ex.Message,"Mochi character pack");}
  }
  static void Item(ToolStrip menu,string label,Action a){var it=new ToolStripMenuItem(label);it.Click+=delegate{a();};menu.Items.Add(it);}
  protected override bool ShowWithoutActivation{get{return true;}}
  protected override CreateParams CreateParams{get{var p=base.CreateParams;p.ExStyle|=0x80000|0x20|0x80|0x08000000;return p;}}
  protected override void WndProc(ref Message m){if(m.Msg==0x84){m.Result=new IntPtr(-1);return;}base.WndProc(ref m);}
  void InstallHook(){if(hook!=IntPtr.Zero||hidden||quiet)return;hook=Native.SetWindowsHookEx(14,mouseProc,Native.GetModuleHandle(null),0);dragHook=Native.SetWinEventHook(0xA,0xB,IntPtr.Zero,windowHook,0,0,2);}
  void UninstallHook(){if(hook!=IntPtr.Zero){Native.UnhookWindowsHookEx(hook);hook=IntPtr.Zero;}if(dragHook!=IntPtr.Zero){Native.UnhookWinEvent(dragHook);dragHook=IntPtr.Zero;}windowMoving=false;autoLoading=false;}
  void WindowMoveHook(IntPtr handle,uint ev,IntPtr hwnd,int obj,int child,uint thread,uint ms){if(hidden||quiet||smoke||hwnd==Handle)return;windowMoving=ev==0xA;core.Play(windowMoving?"stretch":"both",clock.ElapsedMilliseconds,windowMoving);}
  bool IsLoading(){var ci=new Native.CURSORINFO{cbSize=Marshal.SizeOf(typeof(Native.CURSORINFO))};return Native.GetCursorInfo(ref ci)&&(ci.flags&1)!=0&&(ci.cursor==waitCursor||ci.cursor==busyCursor);}
  string RenderFrame(long t){return PackCatalog.Key(core.State,core.Direction,core.Phase(t,speed));}

  IntPtr MouseHook(int code,IntPtr msg,IntPtr data){
   // Only anonymous pointer action categories; no key hook, text, window contents or persisted input.
   if(code>=0&&!quiet&&!hidden&&!smoke){long t=clock.ElapsedMilliseconds;switch(msg.ToInt32()){
    case 0x201:core.Down(0,t);break;case 0x202:core.Up(0,t);break;
    case 0x204:core.Down(1,t);break;case 0x205:core.Up(1,t);break;
    case 0x207:core.Down(2,t);break;case 0x208:core.Up(2,t);break;
    case 0x20A:case 0x20E:core.Wheel(t);break;
   }}
   return Native.CallNextHookEx(hook,code,msg,data);
  }
  void RefreshVisibility(){if(hidden||quiet){timer.Stop();UninstallHook();Native.ShowWindow(Handle,0);if(player!=null)player.Stop();}else{InstallHook();Native.ShowWindow(Handle,8);lastFrame="";timer.Start();}}
  bool Fullscreen(Point cursor){
   var fg=Native.GetForegroundWindow();if(fg==Handle||fg==IntPtr.Zero)return false;
   var cls=new System.Text.StringBuilder(128);Native.GetClassName(fg,cls,128);if(cls.ToString()=="Progman"||cls.ToString()=="WorkerW"||cls.ToString()=="Shell_TrayWnd")return false; Native.RECT r;if(!Native.GetWindowRect(fg,out r))return false;var s=Screen.FromPoint(cursor).Bounds;
   return r.Left<=s.Left&&r.Top<=s.Top&&r.Right>=s.Right&&r.Bottom>=s.Bottom;
  }
  void RenderTick(){
   if(hidden||quiet)return;
   long t=clock.ElapsedMilliseconds;Point cursor=Cursor.Position;if(smoke&&t-smokeStart>=(bench?15000:2500)){if(bench){using(var bp=Process.GetCurrentProcess()){File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,benchActive?"bench-active.txt":"bench-idle.txt"),"ElapsedMs="+(t-smokeStart)+"; CPUms="+(int)(bp.TotalProcessorTime.TotalMilliseconds-benchCpu)+"; WorkingSetMiB="+(bp.WorkingSet64/(1024*1024))+"; Presents="+benchPresents);}Close();return;}File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"native-smoke.txt"),"LayeredWindow="+nativeRenderOk+"; MouseHook="+(hook!=IntPtr.Zero)+"; WindowMoveHook="+(dragHook!=IntPtr.Zero)+"; VolumeRead="+systemVolumeAvailable+"; session="+Process.GetCurrentProcess().SessionId+"; CPUms="+(int)Process.GetCurrentProcess().TotalProcessorTime.TotalMilliseconds+"; WorkingSetMiB="+(Process.GetCurrentProcess().WorkingSet64/(1024*1024)));Close();return;}
   // Full-screen suppression: avoid blocking games/presentations. Native mouse events are never consumed.
   if(!smoke&&Fullscreen(cursor)){if(!suppressed){suppressed=true;Native.ShowWindow(Handle,0);}return;}else if(suppressed){suppressed=false;Native.ShowWindow(Handle,8);lastFrame="";}
   if(t>=nextVolumeCheck){nextVolumeCheck=t+750;float v;systemVolumeAvailable=volumeProbe.Read(out v);if(systemVolumeAvailable){if(lastSystemVolume>=0&&Math.Abs(v-lastSystemVolume)>=.008f&&!windowMoving&&!autoLoading)core.Play("meow",t);lastSystemVolume=v;}}if(!park)core.Pointer(cursor.X,cursor.Y,t);
   bool loading=IsLoading();if(loading&&!autoLoading&&!windowMoving){autoLoading=true;core.Play("load",t,true);}else if(!loading&&autoLoading){autoLoading=false;if(core.State=="load")core.Play("idle",t);}
   if(windowMoving&&core.State!="stretch")core.Play("stretch",t,true);core.Tick(t);
   if(previousState!=core.State){previousState=core.State;PlaySound(core.State,t);}
   var screen=Screen.FromPoint(cursor).WorkingArea;int canvas=petSize+46;int xx,yy;float drawX,drawY;
   if(park){xx=screen.Right-canvas;yy=screen.Bottom-canvas;drawX=20;drawY=20;}
   else {
    bool flipX=cursor.X+canvas>screen.Right,flipY=cursor.Y+canvas>screen.Bottom;
    xx=PetCore.Clamp(flipX?cursor.X-canvas+8:cursor.X-8,screen.Left,screen.Right-canvas);
    yy=PetCore.Clamp(flipY?cursor.Y-canvas+8:cursor.Y-8,screen.Top,screen.Bottom-canvas);
    drawX=flipX?0:canvas-petSize;drawY=flipY?0:canvas-petSize;
   }
   string frame=RenderFrame(t);double phase=core.Phase(t,speed);bool motion=core.State=="walk"||core.State=="run"||core.State=="purr"||core.State=="roll"||core.State=="fall"||core.State=="load"||core.State=="sleep"||core.State=="stretch";
   // Do not redraw stationary poses at 30fps; only position/frame changes or slow animated gestures.
   var loc=new Point(xx,yy);string key=frame+"|"+core.Direction+"|"+petSize+"|"+laser+"|"+park+"|"+core.Drag;
   if(!motion&&key==lastFrame&&lastLoc==loc)return;
   if(motion&&key==lastFrame&&lastLoc==loc&&Math.Abs((float)phase-lastPhase)<.035)return;
   lastLoc=loc;lastFrame=key;lastPhase=(float)phase;
   using(var bmp=new Bitmap(canvas,canvas,PixelFormat.Format32bppPArgb)){
    using(var g=Graphics.FromImage(bmp)){
     g.Clear(Color.Transparent);g.InterpolationMode=InterpolationMode.HighQualityBicubic;g.SmoothingMode=SmoothingMode.AntiAlias;
     float bob=(core.State=="walk"||core.State=="run")?(float)(-Math.Abs(Math.Sin(phase*2*Math.PI))*4):0;
     var st=g.Save();g.TranslateTransform(drawX+petSize/2f,drawY+petSize/2f+bob);
     // Real 8-way raster views, with additional eight-key three-quarter walk/run animation.
     bool flip=PetCore.MirrorArt(core.State,core.Direction); if(flip)g.ScaleTransform(-1,1);
     if(core.State=="purr")g.RotateTransform((float)Math.Sin(phase*2*Math.PI)*5);
     if(core.State=="roll")g.RotateTransform((float)(phase*360));
     if(core.State=="fall"&&phase<.5)g.RotateTransform((float)(phase*720));
     if(core.State=="sleep"){float breath=1f+(float)Math.Sin(phase*Math.PI*2)*.018f;g.ScaleTransform(1f,breath);}
     g.DrawImage(art[frame],-petSize/2f,-petSize/2f,petSize,petSize);g.Restore(st);
     if(core.State=="sleep"||core.State=="load"){using(var font=new Font("Segoe UI",Math.Max(9,petSize/12),FontStyle.Bold))using(var brush=new SolidBrush(Color.FromArgb(215,125,151,137)))g.DrawString(core.State=="sleep"?"zZ":"···",font,brush,drawX+petSize*.67f,drawY+4);}
     // Exact cursor coordinate, never replace the OS cursor. Draw only if it lies in the overlay.
     if(laser&&!park){int cx=cursor.X-xx,cy=cursor.Y-yy;using(var b=new SolidBrush(laserColor))g.FillEllipse(b,cx-3,cy-3,6,6);}
     if((core.Drag||windowMoving)&&!park){using(var pen=new Pen(Color.FromArgb(190,235,175,91),2))g.DrawLine(pen,cursor.X-xx,cursor.Y-yy,drawX+petSize*.55f,drawY+petSize*.72f);}
    }
    if(smoke&&!File.Exists(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"native-frame-"+coat+".png")))bmp.Save(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"native-frame-"+coat+".png"),ImageFormat.Png); Present(bmp,xx,yy);
   }
  }
  void Present(Bitmap b,int x,int y){
   IntPtr screen=Native.GetDC(IntPtr.Zero),mem=Native.CreateCompatibleDC(screen),h=IntPtr.Zero,old=IntPtr.Zero;
   try{h=b.GetHbitmap(Color.FromArgb(0));old=Native.SelectObject(mem,h);var pos=new Native.POINT(x,y);var src=new Native.POINT(0,0);var size=new Native.SIZE(b.Width,b.Height);var blend=new Native.BLEND{alpha=255,format=1};nativeRenderOk=Native.UpdateLayeredWindow(Handle,screen,ref pos,ref size,mem,ref src,0,ref blend,2);if(bench&&nativeRenderOk)benchPresents++;}
   finally{if(old!=IntPtr.Zero)Native.SelectObject(mem,old);if(h!=IntPtr.Zero)Native.DeleteObject(h);Native.DeleteDC(mem);Native.ReleaseDC(IntPtr.Zero,screen);}
  }
  void PlaySound(string name,long t){
   if(volume<=0||quiet||t-lastSound<160||!sounds.ContainsKey(name)||mutedActions.Contains(name))return;lastSound=t;
   try{if(player!=null){player.Stop();player.Dispose();}if(stream!=null)stream.Dispose();
    byte[] bytes=(byte[])sounds[name].Clone();for(int i=44;i+1<bytes.Length;i+=2){short n=(short)(bytes[i]|bytes[i+1]<<8);n=(short)(n*volume/100);bytes[i]=(byte)n;bytes[i+1]=(byte)(n>>8);}
    stream=new MemoryStream(bytes);player=new SoundPlayer(stream);player.Play();
   }catch{}
  }
  protected override void Dispose(bool disposing){if(disposing){volumeProbe.Dispose();UninstallHook();if(timer!=null)timer.Dispose();if(tray!=null){tray.Visible=false;tray.Dispose();}foreach(var b in art.Values)b.Dispose();if(icon!=null)icon.Dispose();if(player!=null){player.Stop();player.Dispose();}if(stream!=null)stream.Dispose();}base.Dispose(disposing);}
 }
}
