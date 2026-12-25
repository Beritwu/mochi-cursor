#![forbid(unsafe_code)]
// Local input semantics only. No keyboard, system hooks, files, networking or UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Idle, Walk, Run, Sit, Load, Lie, Sleep, Wake, Left, Right, Both, Fall, Purr, Stretch, Meow, Roll }
impl Action {
 pub const ALL:[Self;16]=[Self::Idle,Self::Walk,Self::Run,Self::Sit,Self::Load,Self::Lie,Self::Sleep,Self::Wake,Self::Left,Self::Right,Self::Both,Self::Fall,Self::Purr,Self::Stretch,Self::Meow,Self::Roll];
 pub fn name(self)->&'static str { match self {Self::Idle=>"idle",Self::Walk=>"walk",Self::Run=>"run",Self::Sit=>"sit",Self::Load=>"load",Self::Lie=>"lie",Self::Sleep=>"sleep",Self::Wake=>"wake",Self::Left=>"left",Self::Right=>"right",Self::Both=>"both",Self::Fall=>"fall",Self::Purr=>"purr",Self::Stretch=>"stretch",Self::Meow=>"meow",Self::Roll=>"roll"} }
 pub fn duration(self)->u64 {match self {Self::Idle|Self::Sit=>4000,Self::Walk=>720,Self::Run=>440,Self::Load=>3200,Self::Lie=>2100,Self::Sleep=>3600,Self::Wake=>650,Self::Left|Self::Right=>420,Self::Both=>520,Self::Fall=>1500,Self::Purr=>1300,Self::Stretch=>800,Self::Meow=>1100,Self::Roll=>640}}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Frame { pub mirror:bool, pub direction:u8, pub index:u8 }
pub fn compass(dx:i32,dy:i32,prev:u8)->u8{
 if (dx as i64).abs()+(dy as i64).abs()<3{return prev.min(7)}
 let a=(dy as f64).atan2(dx as f64).to_degrees();
 if (-22.5..22.5).contains(&a){4}else if (22.5..67.5).contains(&a){7}else if (67.5..112.5).contains(&a){6}else if (112.5..157.5).contains(&a){5}else if a>=157.5||a< -157.5{3}else if (-157.5..-112.5).contains(&a){0}else if (-112.5..-67.5).contains(&a){1}else{2}
}
pub fn frame_key(action:Action,direction:u8,phase:f64)->String{
 use Action::*;
 let p=if phase.is_finite(){phase.clamp(0.0,0.99999)}else{0.0};let d=direction.min(7);let n=(p*4.0) as usize;
 match action {
 Walk|Run=>if d==5||d==7{format!("{}-{}",action.name(),(p*8.0) as usize)}else{format!("directions/d{}-{}",d,(p*2.0) as usize)},
 Idle|Sit|Load=>format!("blink-{}",if !(0.75..0.94).contains(&p){0}else if p<0.81{1}else if p<0.87{2}else{3}),
 Wake|Stretch|Purr|Left|Right|Both|Meow=>format!("{}-{}",action.name(),n),
 Fall=>["idle","fall","roll","lie","wake"][(p*5.0) as usize].to_owned(),
 Roll=>["roll","fall","roll","idle"][n].to_owned(),
 _=>action.name().to_owned()
 }
}
pub fn mirror(action:Action,d:u8)->bool{match action{Action::Walk|Action::Run=>d==7,Action::Roll|Action::Fall|Action::Lie=>matches!(d,2|4|7),_=>false}}
#[derive(Debug)]pub struct PetCore{pub action:Action,pub direction:u8,pub drag:bool,since:u64,last_move:u64,until:u64,last_sign:i32,shakes:u8,last_shake:u64,held:bool,hold_at:u64,velocity:f64,previous:Option<(i32,i32,u64)>}
impl PetCore{
 pub fn new(t:u64)->Self{Self{action:Action::Idle,direction:4,drag:false,since:t,last_move:t,until:t,last_sign:0,shakes:0,last_shake:0,held:false,hold_at:0,velocity:0.0,previous:None}}
 pub fn play(&mut self,a:Action,t:u64,persistent:bool){self.action=a;self.since=t;self.until=if persistent{u64::MAX}else{t.saturating_add(a.duration())};}
 fn movement(&mut self,a:Action,t:u64){if self.action!=a{self.action=a;self.since=t} self.until=t;}
 pub fn pointer(&mut self,x:i32,y:i32,t:u64){
  use Action::*;let prev=self.previous.replace((x,y,t));let Some((px,py,pt))=prev else{return};
  let dx=x.saturating_sub(px);let dy=y.saturating_sub(py);if dx==0&&dy==0{return}
  self.direction=compass(dx,dy,self.direction);self.last_move=t;
  self.velocity=0.65*self.velocity+0.35*(dx as f64).hypot(dy as f64)/(t.saturating_sub(pt).max(12) as f64);
  if dx.unsigned_abs()>8 && dx.signum()!=self.last_sign{if t.saturating_sub(self.last_shake)>270{self.shakes=0}self.shakes=self.shakes.saturating_add(1);self.last_sign=dx.signum();self.last_shake=t;}
  if self.held&&t.saturating_sub(self.hold_at)>150{self.drag=true;}
  if self.action==Load&&self.until==u64::MAX{return}
  if self.action==Sleep{self.play(Wake,t,false);return}
  if self.shakes>=7&&(t>=self.until||self.action==Purr){self.shakes=0;self.play(Fall,t,false);return}
  if self.shakes>=4&&t>=self.until{self.play(Purr,t,false);return}
  if t>=self.until||matches!(self.action,Walk|Run|Idle|Sit|Lie){
   let next=if self.drag{Stretch}else if self.velocity>if self.action==Run{0.67}else{1.15}{Run}else{Walk};self.movement(next,t);
  }
 }
 pub fn down(&mut self,button:u8,t:u64){self.last_move=t;if button==0{self.held=true;self.hold_at=t;self.drag=false}self.play(match button{0=>Action::Left,1=>Action::Right,_=>Action::Both},t,false)}
 pub fn up(&mut self,button:u8,t:u64){if button==0{self.held=false;if self.drag{self.drag=false;self.play(Action::Both,t,false)}}}
 pub fn wheel(&mut self,t:u64){self.last_move=t;self.play(Action::Roll,t,false)}
 pub fn tick(&mut self,t:u64){use Action::*;
  if self.held&&!self.drag&&t.saturating_sub(self.hold_at)>=500&&self.action!=Purr&&t>=self.until{self.play(Purr,t,false);self.hold_at=t}
  if t<self.until{return}let idle=t.saturating_sub(self.last_move);
  if idle>12000{self.movement(Sleep,t)}else if idle>6500{self.movement(Lie,t)}else if idle>2500{self.movement(Sit,t)}else if idle>240{self.movement(Idle,t);self.velocity=0.0}else if !matches!(self.action,Walk|Run|Stretch){self.movement(Idle,t)}
 }
 pub fn phase(&self,t:u64,speed:f64)->f64{let duration=self.action.duration() as f64/if speed.is_finite(){speed.clamp(0.25,2.0)}else{1.0};(t.saturating_sub(self.since) as f64%duration)/duration}
 pub fn frame(&self,t:u64,speed:f64)->String{frame_key(self.action,self.direction,self.phase(t,speed))}
}
#[cfg(test)]mod tests{use super::*;use Action::*;
 #[test]fn click_wheel_idle_wake(){let mut p=PetCore::new(0);p.pointer(100,100,0);p.pointer(120,100,16);assert_eq!(p.action,Walk);p.pointer(300,100,32);assert_eq!(p.action,Run);p.down(0,40);assert_eq!(p.action,Left);p.up(0,41);p.down(1,50);assert_eq!(p.action,Right);p.down(2,60);assert_eq!(p.action,Both);p.wheel(70);assert_eq!(p.action,Roll);p.tick(800);assert_eq!(p.action,Idle);p.tick(2700);assert_eq!(p.action,Sit);p.tick(7000);assert_eq!(p.action,Lie);p.tick(13000);assert_eq!(p.action,Sleep);p.pointer(301,102,13001);assert_eq!(p.action,Wake);}
 #[test]fn compass_all(){for (x,y,d) in [(-10,-10,0),(0,-10,1),(10,-10,2),(-10,0,3),(10,0,4),(-10,10,5),(0,10,6),(10,10,7)]{assert_eq!(compass(x,y,4),d)}}
 #[test]fn every_asset_route(){for a in Action::ALL{for d in 0..8{for i in 0..128{let key=frame_key(a,d,i as f64/128.0);assert!(!key.is_empty()&&!key.contains(".."));}}}}
 #[test]fn motions_distinct(){assert_ne!(frame_key(Walk,5,0.1),frame_key(Walk,5,0.9));assert_ne!(frame_key(Walk,5,0.1),frame_key(Run,5,0.1));assert_eq!(frame_key(Walk,1,0.1),"directions/d1-0");assert_eq!(frame_key(Idle,3,0.84),"blink-2");assert!(mirror(Run,7));assert!(!mirror(Run,2));}
 #[test]fn persistent_and_drag(){let mut p=PetCore::new(0);p.pointer(0,0,0);p.play(Load,10,true);p.pointer(100,20,100);p.tick(3000);assert_eq!(p.action,Load);p.down(0,3001);p.pointer(200,20,3200);assert!(p.drag);p.up(0,3201);assert_eq!(p.action,Both);assert!(!p.drag);}
}
