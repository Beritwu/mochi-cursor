#![forbid(unsafe_code)]
// Local input semantics only. No keyboard, system hooks, files, networking or UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Idle, Walk, Run, Sit, Load, Lie, Sleep, Wake, Left, Right, Both, Fall, Purr, Stretch, Meow, Roll, Peek }
impl Action {
 pub const ALL:[Self;17]=[Self::Idle,Self::Walk,Self::Run,Self::Sit,Self::Load,Self::Lie,Self::Sleep,Self::Wake,Self::Left,Self::Right,Self::Both,Self::Fall,Self::Purr,Self::Stretch,Self::Meow,Self::Roll,Self::Peek];
 pub fn name(self)->&'static str { match self {Self::Idle=>"idle",Self::Walk=>"walk",Self::Run=>"run",Self::Sit=>"sit",Self::Load=>"load",Self::Lie=>"lie",Self::Sleep=>"sleep",Self::Wake=>"wake",Self::Left=>"left",Self::Right=>"right",Self::Both=>"both",Self::Fall=>"fall",Self::Purr=>"purr",Self::Stretch=>"stretch",Self::Meow=>"meow",Self::Roll=>"roll",Self::Peek=>"peek"} }
 pub fn duration(self)->u64 {match self {Self::Idle|Self::Sit=>4000,Self::Walk=>720,Self::Run=>440,Self::Load=>3200,Self::Lie=>2100,Self::Sleep|Self::Peek=>3600,Self::Wake=>650,Self::Left|Self::Right=>420,Self::Both=>520,Self::Fall=>1500,Self::Purr=>1300,Self::Stretch=>800,Self::Meow=>1100,Self::Roll=>640}}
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

#[derive(Debug, Clone, Copy, Default)]
pub struct PointerInput {
    pub x: f64,
    pub y: f64,
    pub left_held: bool,
    pub right_held: bool,
    pub mid_held: bool,
    pub left_clicks: u8,
    pub right_clicks: u8,
    pub mid_clicks: u8,
    pub scroll_delta: f64,
    pub volume_changed: Option<f32>,
    pub busy: bool,
    pub window_dragging: bool,
    pub canvas_px: f64,
    pub park: bool,
    pub suppress_drag: bool,
    pub focus_sleep: bool,
    pub panel_peek: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FollowerOutput {
    pub x: f64,
    pub y: f64,
    pub action: Action,
    pub heading: f32,
    pub head_yaw: f32,
    pub direction: u8,
    pub phase: f64,
    pub gait: f32,
    pub roll_dir: f32,
    pub loudness: f32,
    pub drag: bool,
    pub sound_cue: Option<Action>,
}

fn moving_hint(speed: f64) -> bool {
    speed > 28.0
}

fn wrap_angle(mut a: f32) -> f32 {
    let pi = std::f32::consts::PI;
    while a > pi {
        a -= 2.0 * pi;
    }
    while a < -pi {
        a += 2.0 * pi;
    }
    a
}

fn heading_to_dir8(heading: f32) -> u8 {
    let a = heading.to_degrees();
    if (-22.5..22.5).contains(&a) {
        4
    } else if (22.5..67.5).contains(&a) {
        7
    } else if (67.5..112.5).contains(&a) {
        6
    } else if (112.5..157.5).contains(&a) {
        5
    } else if a >= 157.5 || a < -157.5 {
        3
    } else if (-157.5..-112.5).contains(&a) {
        0
    } else if (-112.5..-67.5).contains(&a) {
        1
    } else {
        2
    }
}

// Matches sdf-cat.js orthographic camera (ELEV=0.46, CAM_TARGET_Z=0.39, CAM_SPAN=0.84)
// so local swat paw tip [0.54, 0.0, 0.15] lands directly on the screen cursor tip.
pub fn paw_screen_offset(heading: f32, canvas_px: f64) -> (f64, f64) {
    let s = if canvas_px > 16.0 { canvas_px } else { 128.0 };
    let cos_e = 0.46_f64.cos();
    let sin_e = 0.46_f64.sin();
    let ch = heading.cos() as f64;
    let sh = heading.sin() as f64;
    let paw_dx = (0.54 * ch / 0.84) * 0.5 * s;
    let mut paw_dy = ((0.54 * sh * sin_e - (0.15 - 0.39) * cos_e) / 0.84) * 0.5 * s;
    if sh < -0.2 {
        paw_dy -= (-sh - 0.2) * 0.10 * s;
    }
    (paw_dx, paw_dy)
}

fn follower_duration(action: Action) -> Option<f64> {
    match action {
        Action::Left | Action::Right => Some(0.38),
        Action::Both => Some(0.46),
        Action::Meow => Some(1.15),
        Action::Fall => Some(1.50),
        Action::Purr => Some(1.30),
        Action::Wake => Some(0.65),
        Action::Stretch => None,
        _ => None,
    }
}

fn cycle_duration(action: Action) -> f64 {
    match action {
        Action::Idle => 4.0,
        Action::Sit => 4.0,
        Action::Walk => 0.62,
        Action::Run => 0.42,
        Action::Roll => 0.56,
        Action::Load => 1.6,
        Action::Sleep => 3.8,
        Action::Peek => 3.6,
        Action::Lie => 2.4,
        Action::Stretch => 0.48,
        other => follower_duration(other).unwrap_or(1.0),
    }
}

#[derive(Debug)]
pub struct SmoothFollower {
    pos_x: f64,
    pos_y: f64,
    trail_x: f64,
    trail_y: f64,
    last_ptr: Option<(f64, f64)>,
    down_at: Option<(f64, f64)>,
    dragging: bool,
    heading: f32,
    head_heading: f32,
    wanted_heading: f32,
    speed: f64,
    action: Action,
    action_time: f64,
    action_dur: Option<f64>,
    idle_secs: f64,
    scroll_idle: f64,
    gait_phase: f64,
    roll_dir: f32,
    loudness: f32,
    gait: f32,
    clock: f64,
    shake_cooldown: f64,
    shake_dir: i8,
    shake_start_x: f64,
    shake_peak_x: f64,
    shake_start_t: f64,
    shake_active: bool,
    reversals: Vec<(f64, f64)>,
    pending_cue: Option<Action>,
}

impl SmoothFollower {
    pub fn new(x: f64, y: f64) -> Self {
        Self {
            pos_x: x,
            pos_y: y,
            trail_x: x,
            trail_y: y,
            last_ptr: None,
            down_at: None,
            dragging: false,
            heading: 2.25,
            head_heading: 2.25,
            wanted_heading: 2.25,
            speed: 0.0,
            action: Action::Idle,
            action_time: 0.0,
            action_dur: None,
            idle_secs: 0.0,
            scroll_idle: 9.0,
            gait_phase: 0.0,
            roll_dir: 1.0,
            loudness: 0.5,
            gait: 1.0,
            clock: 0.0,
            shake_cooldown: 0.0,
            shake_dir: 0,
            shake_start_x: x,
            shake_peak_x: x,
            shake_start_t: 0.0,
            shake_active: false,
            reversals: Vec::new(),
            pending_cue: None,
        }
    }

    pub fn snap(&mut self, x: f64, y: f64) {
        self.pos_x = x;
        self.pos_y = y;
        self.trail_x = x;
        self.trail_y = y;
        self.last_ptr = Some((x, y));
    }

    pub fn force_play(&mut self, action: Action, persistent: bool) {
        self.action = action;
        self.action_time = 0.0;
        self.gait_phase = 0.0;
        self.action_dur = if persistent {
            Some(999.0)
        } else {
            follower_duration(action).or(Some(cycle_duration(action)))
        };
        self.pending_cue = Some(action);
        if action == Action::Fall {
            self.heading = if self.heading.cos() <= 0.0 { 2.7 } else { 0.44 };
            self.wanted_heading = self.heading;
        }
    }

    fn set_action(&mut self, next: Action, restart: bool, cue: bool) {
        if restart || self.action != next {
            self.action = next;
            self.action_time = 0.0;
            self.gait_phase = 0.0;
            self.action_dur = follower_duration(next);
            if cue {
                self.pending_cue = Some(next);
            }
        }
    }

    fn action_finished(&self) -> bool {
        self.action_dur.is_some_and(|dur| self.action_time >= dur)
    }

    pub fn step(&mut self, raw_dt: f64, inp: PointerInput) -> FollowerOutput {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.clock += dt;
        self.shake_cooldown = (self.shake_cooldown - dt).max(0.0);
        self.action_time += dt;
        let mut sound_cue = self.pending_cue.take();

        let (px, py) = self.last_ptr.unwrap_or((inp.x, inp.y));
        self.last_ptr = Some((inp.x, inp.y));
        let dx = inp.x - px;
        let dy = inp.y - py;
        let moved = dx.hypot(dy);
        let any_activity = moved > 0.5
            || inp.left_clicks > 0
            || inp.right_clicks > 0
            || inp.mid_clicks > 0
            || inp.scroll_delta != 0.0
            || inp.volume_changed.is_some()
            || inp.window_dragging;
        if any_activity {
            self.idle_secs = 0.0;
        } else {
            self.idle_secs += dt;
        }

        // Peak-hysteresis horizontal stroke tracker ignores <18px hand/sensor jitter.
        if dx.abs() > 0.0 {
            if !self.shake_active {
                self.shake_active = true;
                self.shake_dir = if dx > 0.0 { 1 } else { -1 };
                self.shake_start_x = px;
                self.shake_peak_x = inp.x;
                self.shake_start_t = (self.clock - dt).max(0.0);
            } else {
                if (self.shake_dir > 0 && inp.x > self.shake_peak_x)
                    || (self.shake_dir < 0 && inp.x < self.shake_peak_x)
                {
                    self.shake_peak_x = inp.x;
                }
                let back = (inp.x - self.shake_peak_x) * (-(self.shake_dir as f64));
                if back >= 18.0 {
                    let stroke_dist = (self.shake_peak_x - self.shake_start_x).abs();
                    let seg_dt = (self.clock - self.shake_start_t).max(0.02);
                    if stroke_dist >= 20.0 && seg_dt <= 0.85 {
                        self.reversals.push((self.clock, stroke_dist / seg_dt));
                    }
                    self.shake_dir = -self.shake_dir;
                    self.shake_start_x = self.shake_peak_x;
                    self.shake_peak_x = inp.x;
                    self.shake_start_t = self.clock;
                }
            }
        }
        if self.idle_secs > 0.7 {
            self.shake_active = false;
        }
        self.reversals.retain(|&(at, _)| self.clock - at <= 1.8);
        let mut shake_action = None;
        if self.reversals.len() >= 4 && self.shake_cooldown <= 0.0 && !inp.left_held {
            let avg_speed: f64 =
                self.reversals.iter().map(|&(_, s)| s).sum::<f64>() / self.reversals.len() as f64;
            shake_action = Some(if avg_speed > 1850.0 {
                Action::Fall
            } else {
                Action::Purr
            });
            self.reversals.clear();
            self.shake_cooldown = 2.0;
        }

        // Virtual leash steers heading naturally in the direction of travel.
        let lx = inp.x - self.trail_x;
        let ly = inp.y - self.trail_y;
        let leash_dist = lx.hypot(ly);
        let leash_len = 14.0;
        if inp.park {
            // Parked in the bottom-right corner: always face inward (down-left 3/4 front) toward screen & viewer.
            self.wanted_heading = 2.25;
        } else if leash_dist > leash_len {
            self.trail_x = inp.x - lx / leash_dist * leash_len;
            self.trail_y = inp.y - ly / leash_dist * leash_len;
            self.wanted_heading = ((ly / 0.65).atan2(lx)) as f32;
        } else if self.idle_secs > 0.4
            && !inp.left_held
            && !matches!(self.action, Action::Fall | Action::Purr | Action::Sleep)
        {
            // Gently settle facing toward the viewer (+Y in screen space).
            self.wanted_heading = if self.wanted_heading.cos() < 0.0 {
                2.25
            } else {
                0.89
            };
        }

        let locked = matches!(self.action, Action::Fall | Action::Purr) && !self.action_finished();
        let any_click = inp.left_clicks > 0 || inp.right_clicks > 0 || inp.mid_clicks > 0;
        let urgent_turn = inp.volume_changed.is_some() || shake_action.is_some();
        // On clicks, keep the current heading unless facing sharply away so the swat paw doesn't jump away mid-click.
        if inp.focus_sleep {
            self.wanted_heading = 2.25;
        } else if inp.panel_peek {
            self.wanted_heading = 1.57;
        } else if inp.park {
            self.wanted_heading = 2.25;
        } else if any_click && self.heading.sin() < -0.45 {
            self.wanted_heading = if self.heading.cos() < 0.0 { 2.25 } else { 0.89 };
        } else if urgent_turn && self.heading.sin() < 0.2 {
            self.wanted_heading = if self.heading.cos() < 0.0 { 2.25 } else { 0.89 };
        }
        let urgent_face = urgent_turn || (any_click && self.heading.sin() < -0.45);
        if !locked {
            let mut turn = wrap_angle(self.wanted_heading - self.heading);
            let pi = std::f32::consts::PI;
            // Prefer turning through the viewer-facing front (+Y) so the face stays visible.
            if turn.abs() > 2.2
                && self.wanted_heading.sin() > -0.4
                && (self.heading + turn * 0.5).sin() < -0.1
            {
                turn -= if turn > 0.0 { 2.0 * pi } else { -2.0 * pi };
            }
            let max_step = (dt as f32) * if urgent_face { 34.0 } else { 12.5 };
            let damp = 1.0 - (-(if urgent_face { 28.0 } else { 12.0 }) * dt as f32).exp();
            let delta = (turn * damp).clamp(-max_step, max_step);
            self.heading = wrap_angle(self.heading + delta);
        }

        // Head-leads-body turning: head looks toward the target faster than the body pivots.
        let lock_head = inp.focus_sleep
            || inp.panel_peek
            || matches!(self.action, Action::Fall | Action::Roll);
        let head_target = if lock_head {
            self.heading
        } else if !inp.park
            && matches!(self.action, Action::Idle | Action::Sit | Action::Lie)
            && !moving_hint(self.speed)
            && (inp.x - self.pos_x).hypot(inp.y - self.pos_y) > 16.0
            && (inp.x - self.pos_x).hypot(inp.y - self.pos_y) < 180.0
        {
            (inp.y - self.pos_y).atan2(inp.x - self.pos_x) as f32
        } else {
            self.wanted_heading
        };
        if lock_head {
            self.head_heading = self.heading;
        } else {
            let h_turn = wrap_angle(head_target - self.head_heading);
            let h_max = (dt as f32) * 42.0;
            let h_damp = 1.0 - (-30.0 * dt as f32).exp();
            self.head_heading = wrap_angle(self.head_heading + (h_turn * h_damp).clamp(-h_max, h_max));
        }
        let head_yaw = if lock_head {
            0.0
        } else {
            wrap_angle(self.head_heading - self.heading).clamp(-0.62, 0.62)
        };

        // Exact spring chase placing the projected 3D paw tip directly onto (inp.x, inp.y).
        let s = if inp.canvas_px > 16.0 { inp.canvas_px } else { 128.0 };
        let (paw_dx, paw_dy) = paw_screen_offset(self.heading, s);
        let tx = inp.x - paw_dx;
        let ty = inp.y - paw_dy;
        let ex = tx - self.pos_x;
        let ey = ty - self.pos_y;
        let err = ex.hypot(ey);
        let ptr_dist = (inp.x - self.pos_x).hypot(inp.y - self.pos_y);

        let clicking_active = any_click
            || (matches!(self.action, Action::Left | Action::Right | Action::Both)
                && !self.action_finished());
        let inst_speed = if !locked || ptr_dist > 260.0 {
            let k = if inp.left_held || clicking_active {
                24.0
            } else {
                15.5
            };
            let f = 1.0 - (-k * dt).exp();
            self.pos_x += ex * f;
            self.pos_y += ey * f;
            err * f / dt
        } else {
            0.0
        };
        let blend = 1.0 - (-10.0 * dt).exp();
        self.speed += (inst_speed - self.speed) * blend;

        // Drag state.
        if inp.left_clicks > 0 {
            self.down_at = Some((inp.x, inp.y));
        }
        if !inp.left_held {
            self.down_at = None;
            self.dragging = false;
        } else if inp.suppress_drag {
            self.dragging = false;
        } else if let Some((dx0, dy0)) = self.down_at {
            if (inp.x - dx0).hypot(inp.y - dy0) > 6.0 {
                self.dragging = true;
            }
        }

        // Scroll persistence.
        if inp.scroll_delta != 0.0 {
            self.scroll_idle = 0.0;
            self.roll_dir = if inp.scroll_delta > 0.0 { -1.0 } else { 1.0 };
        } else {
            self.scroll_idle += dt;
        }

        let settled_turn = self.idle_secs > 0.45 && !any_activity && ptr_dist < 0.65 * s;
        let moving = !settled_turn && (self.speed > 32.0 || err > 12.0);
        let one_shot_active = self.action_dur.is_some() && !self.action_finished();
        let meow_active = self.action == Action::Meow && !self.action_finished();

        if inp.focus_sleep {
            self.wanted_heading = 2.25;
            self.idle_secs = 20.0;
            self.dragging = false;
            self.set_action(Action::Sleep, false, false);
            self.pending_cue = None;
            sound_cue = None;
        } else if inp.panel_peek {
            self.wanted_heading = 1.57;
            self.dragging = false;
            self.set_action(Action::Peek, false, false);
        } else if let Some(shake) = shake_action {
            if shake == Action::Fall {
                self.heading = if inp.park || self.heading.cos() <= 0.0 {
                    2.7
                } else {
                    0.44
                };
                self.wanted_heading = self.heading;
            }
            self.set_action(shake, true, true);
        } else if let Some(vol) = inp.volume_changed {
            self.loudness = vol.clamp(0.0, 1.0);
            let already = meow_active;
            self.set_action(Action::Meow, true, true);
            if already {
                self.action_time = 0.14;
            }
        } else if inp.left_clicks > 0 {
            self.set_action(Action::Left, true, true);
        } else if inp.right_clicks > 0 {
            self.set_action(Action::Right, true, true);
        } else if inp.mid_clicks > 0 {
            self.set_action(Action::Both, true, true);
        } else if !meow_active && (self.dragging || inp.window_dragging) {
            let cue = self.action != Action::Stretch;
            self.set_action(Action::Stretch, false, cue);
        } else if one_shot_active
            && !(moving && self.action == Action::Wake && ptr_dist > 90.0)
        {
            // Let active click / meow / fall / purr / wake finish cleanly.
        } else if self.scroll_idle < 0.34 {
            let cue = self.action != Action::Roll;
            self.set_action(Action::Roll, false, cue);
        } else if moving {
            if matches!(self.action, Action::Sleep | Action::Lie) {
                self.set_action(Action::Wake, true, true);
            } else {
                let next = if self.speed > if self.action == Action::Run { 280.0 } else { 420.0 } {
                    Action::Run
                } else {
                    Action::Walk
                };
                self.set_action(next, false, false);
            }
        } else if inp.busy {
            self.set_action(Action::Load, false, false);
        } else if self.idle_secs > 15.0 {
            self.set_action(Action::Sleep, false, false);
        } else if self.idle_secs > 9.5 {
            self.set_action(Action::Lie, false, false);
        } else if self.idle_secs > 4.5 {
            self.set_action(Action::Sit, false, false);
        } else {
            self.set_action(Action::Idle, false, false);
        }

        if let Some(c) = self.pending_cue.take() {
            sound_cue = Some(c);
        }

        self.gait = match self.action {
            Action::Run => ((self.speed / 300.0) as f32).clamp(1.0, 1.85),
            Action::Walk => ((self.speed / 120.0) as f32).clamp(0.8, 2.4),
            Action::Stretch => {
                if self.speed > 18.0 {
                    ((self.speed / 130.0) as f32).clamp(0.75, 2.6)
                } else {
                    0.0
                }
            }
            _ => 1.0,
        };

        let dur = self.action_dur.unwrap_or_else(|| cycle_duration(self.action)).max(0.1);
        let phase = match self.action {
            Action::Walk | Action::Run | Action::Stretch => {
                self.gait_phase = (self.gait_phase + dt * (self.gait as f64) / dur) % 1.0;
                self.gait_phase
            }
            Action::Roll => {
                self.gait_phase = (self.gait_phase + dt / dur) % 1.0;
                self.gait_phase
            }
            _ => {
                if self.action_dur.is_some() {
                    (self.action_time / dur).clamp(0.0, 0.9999)
                } else {
                    (self.action_time % dur) / dur
                }
            }
        };

        FollowerOutput {
            x: self.pos_x,
            y: self.pos_y,
            action: self.action,
            heading: self.heading,
            head_yaw,
            direction: heading_to_dir8(self.heading),
            phase,
            gait: self.gait,
            roll_dir: self.roll_dir,
            loudness: self.loudness,
            drag: self.dragging || inp.window_dragging,
            sound_cue,
        }
    }
}

#[cfg(test)]
mod follower_tests {
    use super::*;

    #[test]
    fn spring_chase_converges_and_walks_then_runs() {
        let mut f = SmoothFollower::new(100.0, 100.0);
        f.snap(100.0, 100.0);
        let mut saw_walk_or_run = false;
        let mut moving_heading = 0.0f32;
        let mut out = f.step(0.016, PointerInput { x: 100.0, y: 100.0, ..Default::default() });
        // Move cursor eastward, then let spring settle and turn toward viewer.
        for i in 0..80 {
            let target_x = 100.0 + (i as f64 * 12.0).min(420.0);
            out = f.step(0.016, PointerInput { x: target_x, y: 100.0, ..Default::default() });
            if i == 30 {
                moving_heading = out.heading;
            }
            if matches!(out.action, Action::Walk | Action::Run) {
                saw_walk_or_run = true;
            }
        }
        assert!(saw_walk_or_run, "expected Walk or Run during chase");
        assert!(moving_heading.abs() < 0.35, "expected roughly east heading while moving, got {moving_heading}");
        assert!(out.x > 420.0, "expected smoothed x to approach target, got {}", out.x);
        assert!(out.heading > 0.5 && out.heading < 1.1, "expected viewer-facing settle heading, got {}", out.heading);
    }

    #[test]
    fn shake_speed_distinguishes_purr_and_fall() {
        // Gentle human petting (~180px strokes at ~0.30s with 1px sensor jitter) -> Purr.
        let mut gentle = SmoothFollower::new(200.0, 200.0);
        let mut triggered = None;
        for step in 0..110 {
            let leg = step / 15;
            let frac = (step % 15) as f64 / 14.0;
            let mut x = if leg % 2 == 0 {
                200.0 + frac * 180.0
            } else {
                380.0 - frac * 180.0
            };
            // Inject tiny 1px jitter mid-stroke; peak hysteresis must ignore it.
            if step % 15 == 6 {
                x += if leg % 2 == 0 { -1.0 } else { 1.0 };
            }
            let out = gentle.step(0.02, PointerInput { x, y: 200.0, ..Default::default() });
            if matches!(out.action, Action::Purr | Action::Fall) {
                triggered = Some(out.action);
                break;
            }
        }
        assert_eq!(triggered, Some(Action::Purr));

        // Fast frantic shaking (~220px swings at ~0.08s) -> Fall.
        let mut hard = SmoothFollower::new(200.0, 200.0);
        let mut hard_triggered = None;
        for step in 0..50 {
            let leg = step / 5;
            let frac = (step % 5) as f64 / 4.0;
            let x = if leg % 2 == 0 {
                160.0 + frac * 220.0
            } else {
                380.0 - frac * 220.0
            };
            let out = hard.step(0.016, PointerInput { x, y: 200.0, ..Default::default() });
            if matches!(out.action, Action::Purr | Action::Fall) {
                hard_triggered = Some(out.action);
                break;
            }
        }
        assert_eq!(hard_triggered, Some(Action::Fall));
    }

    #[test]
    fn volume_meow_persists_while_dragging_slider() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.snap(300.0, 300.0);
        f.step(
            0.016,
            PointerInput {
                x: 300.0,
                y: 300.0,
                left_held: true,
                left_clicks: 1,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        let drag = f.step(
            0.016,
            PointerInput {
                x: 320.0,
                y: 300.0,
                left_held: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_eq!(drag.action, Action::Stretch);

        let meow = f.step(
            0.016,
            PointerInput {
                x: 335.0,
                y: 300.0,
                left_held: true,
                volume_changed: Some(0.45),
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_eq!(meow.action, Action::Meow);
        for i in 0..20 {
            let out = f.step(
                0.016,
                PointerInput {
                    x: 335.0 + (i as f64) * 3.0,
                    y: 300.0,
                    left_held: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            assert_eq!(out.action, Action::Meow, "meow was overwritten by drag at frame {i}");
        }
    }

    #[test]
    fn scroll_direction_and_volume_meow_priority() {
        let mut f = SmoothFollower::new(200.0, 200.0);
        let up = f.step(0.016, PointerInput { x: 200.0, y: 200.0, scroll_delta: 1.0, ..Default::default() });
        assert_eq!(up.action, Action::Roll);
        assert!(up.roll_dir < 0.0);
        assert_eq!(up.sound_cue, Some(Action::Roll));

        let down = f.step(0.016, PointerInput { x: 200.0, y: 200.0, scroll_delta: -1.0, ..Default::default() });
        assert_eq!(down.action, Action::Roll);
        assert!(down.roll_dir > 0.0);

        let meow = f.step(
            0.016,
            PointerInput { x: 200.0, y: 200.0, volume_changed: Some(0.75), ..Default::default() },
        );
        assert_eq!(meow.action, Action::Meow);
        assert!((meow.loudness - 0.75).abs() < 1e-4);
        assert_eq!(meow.sound_cue, Some(Action::Meow));
    }

    #[test]
    fn walk_gait_phase_is_monotonic_during_accel_and_decel() {
        let mut f = SmoothFollower::new(0.0, 0.0);
        f.snap(0.0, 0.0);
        let mut target_x = 0.0;
        let mut prev_phase: Option<f64> = None;
        let mut prev_action: Option<Action> = None;
        let mut saw_wrap = false;
        let mut walk_steps = 0usize;

        for i in 0..90 {
            // Accelerate cursor then slow down gently while remaining in Walk/Run.
            let step_dx = if i < 25 { 3.5 } else { 1.6 };
            target_x += step_dx;
            let out = f.step(0.016, PointerInput { x: target_x, y: 0.0, ..Default::default() });
            if matches!(out.action, Action::Walk | Action::Run) {
                walk_steps += 1;
                if prev_action == Some(out.action) {
                    if let Some(pp) = prev_phase {
                        if out.phase < pp {
                            // Only a genuine forward wrap around 1.0 -> 0.0 is allowed, never a small backward step.
                            assert!(
                                pp > 0.85 && out.phase < 0.25,
                                "unexpected backward gait phase jump at step {i}: {pp} -> {}",
                                out.phase
                            );
                            saw_wrap = true;
                        }
                    }
                }
                prev_phase = Some(out.phase);
                prev_action = Some(out.action);
            }
        }
        assert!(walk_steps > 20, "expected sustained walk/run steps, got {walk_steps}");
        assert!(saw_wrap || prev_phase.unwrap_or(0.0) > 0.5, "expected substantial phase advance");
    }

    #[test]
    fn paw_tip_aligns_with_cursor_across_headings_and_sizes() {
        for &canvas_px in &[128.0_f64, 192.0_f64] {
            for &heading in &[2.25_f32, 0.89_f32, 0.0_f32] {
                let mut f = SmoothFollower::new(400.0, 400.0);
                f.heading = heading;
                f.wanted_heading = heading;
                let mut out = f.step(
                    0.016,
                    PointerInput {
                        x: 500.0,
                        y: 420.0,
                        canvas_px,
                        ..Default::default()
                    },
                );
                for _ in 0..80 {
                    out = f.step(
                        0.016,
                        PointerInput {
                            x: 500.0,
                            y: 420.0,
                            canvas_px,
                            ..Default::default()
                        },
                    );
                }
                let (paw_dx, paw_dy) = paw_screen_offset(out.heading, canvas_px);
                let paw_x = out.x + paw_dx;
                let paw_y = out.y + paw_dy;
                let dist = (paw_x - 500.0).hypot(paw_y - 420.0);
                assert!(
                    dist < 2.5,
                    "expected paw tip within 2.5px of cursor for canvas={canvas_px} h={heading}, got dist={dist:.3} (paw={paw_x:.1},{paw_y:.1})"
                );
            }
        }
    }

    #[test]
    fn stretch_drag_advances_gait_phase_when_moving_and_pauses_when_still() {
        let mut f = SmoothFollower::new(200.0, 200.0);
        f.snap(200.0, 200.0);
        // Start a left-button press to anchor drag.
        f.step(
            0.016,
            PointerInput {
                x: 200.0,
                y: 200.0,
                left_held: true,
                left_clicks: 1,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        // Drag eastward so Action::Stretch engages and speed rises.
        let mut last = f.step(
            0.016,
            PointerInput {
                x: 210.0,
                y: 200.0,
                left_held: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        let mut phases = Vec::new();
        for i in 1..25 {
            last = f.step(
                0.016,
                PointerInput {
                    x: 210.0 + (i as f64) * 5.0,
                    y: 200.0,
                    left_held: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            if last.action == Action::Stretch {
                phases.push(last.phase);
            }
        }
        assert_eq!(last.action, Action::Stretch);
        assert!(last.gait > 0.5, "expected lively drag gait > 0.5, got {}", last.gait);
        assert!(phases.len() >= 10, "expected sustained stretch frames");
        assert!(
            phases.windows(2).any(|w| (w[1] - w[0]).abs() > 0.01),
            "expected hind-leg stretch phase to advance while dragging"
        );

        // Hold pointer still mid-drag until speed settles below 18 px/s.
        let stop_x = 210.0 + 24.0 * 5.0;
        let mut paused = last;
        for _ in 0..80 {
            paused = f.step(
                0.016,
                PointerInput {
                    x: stop_x,
                    y: 200.0,
                    left_held: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
        }
        assert_eq!(paused.action, Action::Stretch);
        assert_eq!(paused.gait, 0.0, "expected drag hind-leg gait to pause when held still");
    }

    #[test]
    fn parked_cat_faces_inward_left_toward_screen() {
        let mut f = SmoothFollower::new(1800.0, 900.0);
        f.heading = 0.0; // Facing right into the screen bezel.
        f.wanted_heading = 0.0;
        let mut out = f.step(
            0.016,
            PointerInput {
                x: 1800.0,
                y: 900.0,
                park: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        for _ in 0..60 {
            out = f.step(
                0.016,
                PointerInput {
                    x: 1800.0,
                    y: 900.0,
                    park: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
        }
        assert!(
            out.heading.cos() < -0.4 && out.heading.sin() > 0.5,
            "expected parked cat to face inward down-left (~2.25 rad), got {}",
            out.heading
        );
    }

    #[test]
    fn suppress_drag_prevents_stretch_and_resumes_when_cleared() {
        let mut f = SmoothFollower::new(200.0, 200.0);
        f.snap(200.0, 200.0);
        // Click down at (200, 200)
        f.step(
            0.016,
            PointerInput {
                x: 200.0,
                y: 200.0,
                left_held: true,
                left_clicks: 1,
                suppress_drag: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        // Drag >20px with suppress_drag=true -> must NOT enter Stretch or emit Stretch cue.
        let mut saw_stretch_cue = false;
        let first = f.step(
            0.016,
            PointerInput {
                x: 230.0,
                y: 200.0,
                left_held: true,
                suppress_drag: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_ne!(first.action, Action::Stretch, "suppress_drag must block Action::Stretch");
        for i in 0..35 {
            let out = f.step(
                0.016,
                PointerInput {
                    x: 230.0 + i as f64 * 4.0,
                    y: 200.0,
                    left_held: true,
                    suppress_drag: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            if out.sound_cue == Some(Action::Stretch) {
                saw_stretch_cue = true;
            }
            assert_ne!(out.action, Action::Stretch, "suppress_drag must block Action::Stretch");
        }
        assert!(!saw_stretch_cue, "suppress_drag must not emit Stretch sound cue");

        // Flip suppress_drag=false mid-hold -> should immediately promote to Action::Stretch.
        let promoted = f.step(
            0.016,
            PointerInput {
                x: 370.0,
                y: 200.0,
                left_held: true,
                suppress_drag: false,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_eq!(promoted.action, Action::Stretch);
        assert!(promoted.drag);
    }

    #[test]
    fn focus_sleep_and_panel_peek_override_activity() {
        let mut f = SmoothFollower::new(200.0, 200.0);
        f.heading = 0.0;
        f.wanted_heading = 0.0;
        let mut out = f.step(
            0.016,
            PointerInput {
                x: 600.0,
                y: 200.0,
                focus_sleep: true,
                left_clicks: 1,
                volume_changed: Some(0.9),
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        for i in 0..60 {
            out = f.step(
                0.016,
                PointerInput {
                    x: 600.0 + i as f64 * 8.0,
                    y: 200.0,
                    focus_sleep: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            assert_eq!(out.action, Action::Sleep);
            assert_eq!(out.sound_cue, None);
        }
        assert!(
            (out.heading - 2.25).abs() < 0.15,
            "expected focus_sleep heading ~2.25, got {}",
            out.heading
        );

        let mut peek_out = out;
        for _ in 0..60 {
            peek_out = f.step(
                0.016,
                PointerInput {
                    x: 500.0,
                    y: 400.0,
                    panel_peek: true,
                    left_clicks: 1,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            assert_eq!(peek_out.action, Action::Peek);
        }
        assert!(
            (peek_out.heading - 1.57).abs() < 0.15,
            "expected panel_peek heading ~1.57, got {}",
            peek_out.heading
        );
    }

    #[test]
    fn head_leads_body_during_turn() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.heading = 0.0;
        f.head_heading = 0.0;
        f.wanted_heading = 0.0;
        // Sharp turn target straight south (heading ~ +1.57 rad).
        let first = f.step(
            0.016,
            PointerInput {
                x: 300.0,
                y: 520.0,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert!(
            first.head_yaw > 0.08,
            "expected head_yaw to lead toward positive turn, got {}",
            first.head_yaw
        );
        let mut settled = first;
        for _ in 0..80 {
            settled = f.step(
                0.016,
                PointerInput {
                    x: 300.0,
                    y: 520.0,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
        }
        assert!(
            settled.head_yaw.abs() < 0.15,
            "expected head_yaw to settle back near 0 after body aligns, got {}",
            settled.head_yaw
        );
    }

    #[test]
    fn rest_chain_transitions_idle_sit_lie_sleep_wake() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.snap(300.0, 300.0);
        let mut out = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        // Settle onto initial paw offset before checking rest chain.
        for _ in 0..40 {
            out = f.step(0.04, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(out.action, Action::Idle);
        let mut saw_sit = false;
        let mut saw_lie = false;
        let mut saw_sleep = false;
        for _ in 0..420 {
            out = f.step(0.04, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
            if out.action == Action::Sit { saw_sit = true; }
            if out.action == Action::Lie { saw_lie = true; }
            if out.action == Action::Sleep { saw_sleep = true; }
        }
        assert!(saw_sit && saw_lie && saw_sleep, "expected Sit -> Lie -> Sleep chain");
        assert_eq!(out.action, Action::Sleep);

        let wake = f.step(0.016, PointerInput { x: 480.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        assert_eq!(wake.action, Action::Wake);
    }
}
