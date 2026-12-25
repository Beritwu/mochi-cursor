using System;
using Mochi;
class Tests {
 static int n;
 static void Assert(bool b,string m){n++;if(!b)throw new Exception(m);}
 static void Main(){
 var p=new PetCore(0);p.Pointer(100,100,0);p.Pointer(120,100,16);Assert(p.State=="walk","walk");
 p.Pointer(300,100,32);Assert(p.State=="run","run");p.Down(0,40);Assert(p.State=="left","left");p.Up(0,41);
 p.Down(1,50);Assert(p.State=="right","right");p.Up(1,51);p.Down(2,60);Assert(p.State=="both","middle");p.Wheel(70);Assert(p.State=="roll","wheel");
 p.Tick(800);Assert(p.State=="idle","idle");p.Tick(2700);Assert(p.State=="sit","sit");p.Tick(7000);Assert(p.State=="lie","lie");p.Tick(13000);Assert(p.State=="sleep","sleep");
 p.Pointer(301,102,13001);Assert(p.State=="wake","wake");
 p.Play("load",14000,true);p.Pointer(370,100,14100);p.Tick(30000);Assert(p.State=="load","persistent load");
 p.Down(0,30001);p.Pointer(420,100,30200);Assert(p.Drag,"drag");p.Up(0,30201);Assert(p.State=="both"&&!p.Drag,"release");
 int[][] ds={new[]{-10,-10,0},new[]{0,-10,1},new[]{10,-10,2},new[]{-10,0,3},new[]{10,0,4},new[]{-10,10,5},new[]{0,10,6},new[]{10,10,7}};
 foreach(var d in ds)Assert(PetCore.Compass(d[0],d[1],4)==d[2],"direction "+d[2]);
 foreach(var k in PetCore.Frames.Keys){p.Play(k,40000);for(int i=0;i<20;i++)Assert(Array.IndexOf(PetCore.Frames[k],p.Frame(40000+i*37,1))>=0,"frame "+k);}
 Assert(PetCore.Clamp(-10,-1600,-100)==-100,"negative monitor coordinate");
 foreach(var c in new[]{"black","orange"}){
  Assert(PetCore.ArtFrame(c,"walk",5,.01)!=PetCore.ArtFrame(c,"walk",5,.85),"gait phase");
  Assert(PetCore.ArtFrame(c,"run",5,.01)!=PetCore.ArtFrame(c,"walk",5,.01),"distinct run");
  Assert(PetCore.ArtFrame(c,"idle",5,.01).EndsWith("blink-0"),"idle open");
  Assert(PetCore.ArtFrame(c,"idle",5,.84).EndsWith("blink-2"),"brief blink");
  Assert(PetCore.ArtFrame(c,"meow",5,.01)!=PetCore.ArtFrame(c,"meow",5,.80),"mouth changes");
  Assert(PetCore.ArtFrame(c,"walk",1,.01).Contains("directions/d1"),"real rear view");
 }Assert(PetCore.MirrorArt("walk",7)&&!PetCore.MirrorArt("walk",2),"mirror only front diagonal detailed gait");
 Assert(PackCatalog.ValidId("my-pet")&&!PackCatalog.ValidId("../evil")&&!PackCatalog.ValidId("A/B"),"valid pack ID");
 Assert(PackCatalog.ValidRelativePng("directions/d1-0.png")&&!PackCatalog.ValidRelativePng("../private.png")&&!PackCatalog.ValidRelativePng("C:/secret.png")&&!PackCatalog.ValidRelativePng("https://example.com/a.png")&&!PackCatalog.ValidRelativePng("first.exe"),"pack paths");
 Assert(PackCatalog.RequiredKeys().Count>=50,"frame contract has required slots");
 Assert(PackCatalog.Key("run",1,.2)=="directions/d1-0","canonical direction frame");
 Console.WriteLine("PASS "+n+" assertions; 16 action clips, 8 direction classifications");
 }
}
