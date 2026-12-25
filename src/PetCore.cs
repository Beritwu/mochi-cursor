using System;
using System.Collections.Generic;

namespace Mochi {
 public sealed class PetCore {
  public static readonly Dictionary<string,string[]> Frames = new Dictionary<string,string[]> {
   {"idle",new[]{"idle"}},{"walk",Seq("walk",8)},{"run",Seq("run",8)},
   {"sit",new[]{"sit"}},{"load",new[]{"sit"}},{"lie",new[]{"lie"}},{"sleep",new[]{"sleep"}},
   {"wake",new[]{"sleep","wake","idle"}},{"left",Seq("left",4)},{"right",Seq("right",4)},{"both",Seq("both",4)},
   {"fall",new[]{"idle","fall","roll","lie","wake"}},{"purr",new[]{"purr","idle","purr"}},
   {"stretch",new[]{"idle","stretch","idle"}},{"meow",Seq("meow",4)},{"roll",new[]{"roll","fall","roll","idle"}}
  };
  public static readonly Dictionary<string,int> Duration=new Dictionary<string,int>{
   {"idle",4000},{"walk",720},{"run",440},{"sit",4000},{"load",3200},{"lie",2100},{"sleep",3600},{"wake",650},
   {"left",420},{"right",420},{"both",520},{"fall",1500},{"purr",1300},{"stretch",800},{"meow",1100},{"roll",640}
  };
  static string[] Seq(string s,int n){var a=new string[n];for(int i=0;i<n;i++)a[i]=s+"-"+i;return a;}
  public string State{get;private set;} public int Direction{get;private set;} public bool Drag{get;private set;}
  public long Since{get;private set;} public long LastMove{get;private set;} public long Until{get;private set;}
  int lastSign, shakes; long lastShake; bool held; long holdAt; double velocity; long prevTime; int px,py; bool started;
  public PetCore(long now){State="idle";Since=LastMove=now;Direction=4;prevTime=now;}
  public static int Compass(int x,int y,int previous){
   if(Math.Abs(x)+Math.Abs(y)<3)return previous;
   double a=Math.Atan2(y,x)*180/Math.PI;
   return a>=-22.5&&a<22.5?4:a>=22.5&&a<67.5?7:a>=67.5&&a<112.5?6:a>=112.5&&a<157.5?5:a>=157.5||a<-157.5?3:a>=-157.5&&a<-112.5?0:a>=-112.5&&a<-67.5?1:2;
  }
  public void Play(string state,long t,bool persistent=false){if(!Frames.ContainsKey(state))throw new ArgumentException();State=state;Since=t;Until=persistent?long.MaxValue:t+Duration[state];}
  void MoveState(string s,long t){if(State!=s){State=s;Since=t;}Until=t;}
  public void Pointer(int x,int y,long t) {
   if(!started){px=x;py=y;started=true;prevTime=t;return;}
   int dx=x-px,dy=y-py;long dt=Math.Max(12,t-prevTime);prevTime=t;px=x;py=y;
   if(dx==0&&dy==0)return;
   Direction=Compass(dx,dy,Direction);LastMove=t;velocity=.65*velocity+.35*Math.Sqrt((double)dx*dx+(double)dy*dy)/dt;
   if(Math.Abs(dx)>8&&Math.Sign(dx)!=lastSign){if(t-lastShake>270)shakes=0;shakes++;lastSign=Math.Sign(dx);lastShake=t;}
   if(held&&t-holdAt>150)Drag=true;
   if(State=="load"&&Until==long.MaxValue)return;
   if(State=="sleep"){Play("wake",t);return;}
   if(shakes>=7&&(t>=Until||State=="purr")){shakes=0;Play("fall",t);return;}
   if(shakes>=4&&t>=Until){Play("purr",t);return;}
   if(t>=Until||new[]{"walk","run","idle","sit","lie"}.ContainsOrdinal(State))
     MoveState(Drag?"stretch":velocity>(State=="run"?.67:1.15)?"run":"walk",t);
  }
  public void Down(int button,long t){LastMove=t;if(button==0){held=true;holdAt=t;Drag=false;} Play(button==0?"left":button==1?"right":"both",t);}
  public void Up(int button,long t){if(button==0){held=false;if(Drag){Drag=false;Play("both",t);}}}
  public void Wheel(long t){LastMove=t;Play("roll",t);}
  public void Tick(long t) {
   if(held&&!Drag&&t-holdAt>=500&&State!="purr"&&t>=Until){Play("purr",t);holdAt=t;}
   if(t<Until)return;
   long idle=t-LastMove;
   if(idle>12000)MoveState("sleep",t);else if(idle>6500)MoveState("lie",t);else if(idle>2500)MoveState("sit",t);
   else if(idle>240){MoveState("idle",t);velocity=0;}
   else if(State!="walk"&&State!="run"&&State!="stretch")MoveState("idle",t);
  }
  public string Frame(long t,double speed){var frames=Frames[State];double interval=Duration[State]/speed;double fraction=((Math.Max(0,t-Since)%interval)/interval);return frames[Math.Min(frames.Length-1,(int)(fraction*frames.Length))];}
  public double Phase(long t,double speed){double interval=Duration[State]/speed;return (Math.Max(0,t-Since)%interval)/interval;}
  // Art selection is shared by concrete state/coat/phase; direction atlases contain real rear and profile art.
  public static string ArtFrame(string coat,string state,int dir,double phase) {
   if(coat!="black"&&coat!="orange")throw new ArgumentException("coat");
   if(dir<0||dir>7)throw new ArgumentException("dir");
   phase=Math.Max(0,Math.Min(.99999,phase));
   string prefix=coat=="orange"?"orange/":"";
   int frame4=(int)(phase*4);
   if(state=="walk"||state=="run"){
    // Original 8-key sequential walk/gallop is a three-quarter front-left view.
    // Keep true 2-key art for other six angles instead of presenting a false angle.
    if(dir==5||dir==7)return prefix+state+"-"+(int)(phase*8);
    return coat+"-directions/d"+dir+"-"+(int)(phase*2);
   }
   if(state=="idle"||state=="sit"||state=="load"){
    int blink=phase<.75||phase>=.94?0:phase<.81?1:phase<.87?2:3;
    return prefix+"blink-"+blink;
   }
   if(state=="wake"||state=="stretch"||state=="purr"||state=="left"||state=="right"||state=="both"||state=="meow")return prefix+state+"-"+frame4;
   if(state=="fall"||state=="roll"){var seq=Frames[state];return prefix+seq[Math.Min(seq.Length-1,(int)(phase*seq.Length))];}
   return prefix+state;
  }
  public static bool MirrorArt(string state,int dir){
   if(state=="walk"||state=="run")return dir==7;
   return (state=="roll"||state=="fall"||state=="lie")&&(dir==2||dir==4||dir==7);
  }
  public static int Clamp(int v,int min,int max){return max<min?min:Math.Max(min,Math.Min(max,v));}
 }
 static class Helpers{public static bool ContainsOrdinal(this string[] s,string a){return Array.IndexOf(s,a)>=0;}}
}
