#![forbid(unsafe_code)]
// Local input semantics only. No keyboard, system hooks, files, networking or UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InteractiveToy {
    #[default]
    None,
    Laser,
    Fish,
}
impl InteractiveToy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Laser => "laser",
            Self::Fish => "fish",
        }
    }
    pub fn from_name(s: &str) -> Self {
        match s {
            "laser" => Self::Laser,
            "fish" => Self::Fish,
            _ => Self::None,
        }
    }
    pub fn cycle(self, delta: i32) -> Self {
        let order = [Self::None, Self::Laser, Self::Fish];
        let idx = order.iter().position(|&t| t == self).unwrap_or(0) as i32;
        let next = (idx + if delta >= 0 { 1 } else { -1 }).rem_euclid(order.len() as i32) as usize;
        order[next]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Idle, Walk, Run, Sit, Load, Lie, Sleep, Wake, Left, Right, Both, Fall, Purr, Stretch, Meow, Roll, Peek, Feed, Groom, Pounce, Sniff, Drool }
impl Action {
 pub const ALL:[Self;22]=[Self::Idle,Self::Walk,Self::Run,Self::Sit,Self::Load,Self::Lie,Self::Sleep,Self::Wake,Self::Left,Self::Right,Self::Both,Self::Fall,Self::Purr,Self::Stretch,Self::Meow,Self::Roll,Self::Peek,Self::Feed,Self::Groom,Self::Pounce,Self::Sniff,Self::Drool];
 pub fn name(self)->&'static str { match self {Self::Idle=>"idle",Self::Walk=>"walk",Self::Run=>"run",Self::Sit=>"sit",Self::Load=>"load",Self::Lie=>"lie",Self::Sleep=>"sleep",Self::Wake=>"wake",Self::Left=>"left",Self::Right=>"right",Self::Both=>"both",Self::Fall=>"fall",Self::Purr=>"purr",Self::Stretch=>"stretch",Self::Meow=>"meow",Self::Roll=>"roll",Self::Peek=>"peek",Self::Feed=>"feed",Self::Groom=>"groom",Self::Pounce=>"pounce",Self::Sniff=>"sniff",Self::Drool=>"drool"} }
 pub fn duration(self)->u64 {match self {Self::Idle|Self::Sit=>4000,Self::Walk=>720,Self::Run=>440,Self::Load=>3200,Self::Lie=>2100,Self::Sleep|Self::Peek=>3600,Self::Wake=>650,Self::Left|Self::Right=>420,Self::Both=>520,Self::Fall=>1500,Self::Purr=>1300,Self::Stretch=>800,Self::Meow=>1100,Self::Roll=>640,Self::Feed=>4400,Self::Groom=>2800,Self::Pounce=>560,Self::Sniff=>950,Self::Drool=>850}}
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
 Wake|Stretch|Purr|Left|Right|Both|Meow|Feed|Groom|Pounce|Drool=>format!("{}-{}",action.name(),n),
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
    pub idle_scale: f64,
    pub follow_scale: f64,
    pub active_toy: InteractiveToy,
    pub toy_left_held: bool,
    pub toy_menu_open: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FollowerOutput {
    pub x: f64,
    pub y: f64,
    pub action: Action,
    pub heading: f32,
    pub head_yaw: f32,
    pub eye_look_x: f32,
    pub eye_look_y: f32,
    pub direction: u8,
    pub phase: f64,
    pub gait: f32,
    pub roll_dir: f32,
    pub loudness: f32,
    pub drag: bool,
    pub sound_cue: Option<Action>,
    pub prop_kind: InteractiveToy,
    pub prop_x: f64,
    pub prop_y: f64,
    pub prop_eat_progress: f32,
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

// Matches sdf-cat.js orthographic camera so the eating mouth [0.34, 0.0, 0.22] lands directly on the fish.
pub fn mouth_screen_offset(heading: f32, canvas_px: f64) -> (f64, f64) {
    let s = if canvas_px > 16.0 { canvas_px } else { 128.0 };
    let cos_e = 0.46_f64.cos();
    let sin_e = 0.46_f64.sin();
    let ch = heading.cos() as f64;
    let sh = heading.sin() as f64;
    let mx = (0.34 * ch / 0.84) * 0.5 * s;
    let my = ((0.34 * sh * sin_e - (0.22 - 0.39) * cos_e) / 0.84) * 0.5 * s;
    (mx, my)
}

fn follower_duration(action: Action) -> Option<f64> {
    match action {
        Action::Left | Action::Right => Some(0.38),
        Action::Both => Some(0.46),
        Action::Meow => Some(1.15),
        Action::Fall => Some(1.50),
        Action::Purr => Some(1.30),
        Action::Wake => Some(0.65),
        Action::Feed => Some(4.40),
        Action::Groom => Some(2.80),
        Action::Pounce => Some(0.56),
        Action::Drool => Some(1.05),
        Action::Stretch | Action::Sniff => None,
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
        Action::Sniff => 1.45,
        other => follower_duration(other).unwrap_or(1.0),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum FishStage {
    None,
    SniffAround { elapsed: f64 },
    SniffTrail { wobble_t: f64 },
    StarryDrool { elapsed: f64 },
    DashToFish,
    NearPounce { start_x: f64, start_y: f64, target_x: f64, target_y: f64, eat_heading: f32 },
    Eating { elapsed: f64, eat_heading: f32 },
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
    prev_left_held: bool,
    prev_right_held: bool,
    prev_mid_held: bool,
    click_held_secs: f64,
    chase_vx: f64,
    chase_vy: f64,
    laser_prev: Option<(f64, f64)>,
    laser_still_secs: f64,
    pounce_cooldown: f64,
    pounce_active: bool,
    pounce_start: (f64, f64),
    pounce_target: (f64, f64),
    fish_pos: Option<(f64, f64)>,
    fish_stage: FishStage,
    prev_toy_left_held: bool,
    idle_groomed: bool,
    idle_groom_active: bool,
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
            prev_left_held: false,
            prev_right_held: false,
            prev_mid_held: false,
            click_held_secs: 0.0,
            chase_vx: 0.0,
            chase_vy: 0.0,
            laser_prev: None,
            laser_still_secs: 0.0,
            pounce_cooldown: 0.0,
            pounce_active: false,
            pounce_start: (x, y),
            pounce_target: (x, y),
            fish_pos: None,
            fish_stage: FishStage::None,
            prev_toy_left_held: false,
            idle_groomed: false,
            idle_groom_active: false,
        }
    }

    pub fn snap(&mut self, x: f64, y: f64) {
        self.pos_x = x;
        self.pos_y = y;
        self.trail_x = x;
        self.trail_y = y;
        self.last_ptr = Some((x, y));
    }

    pub fn set_anchor_pos(&mut self, x: f64, y: f64) {
        self.pos_x = x;
        self.pos_y = y;
        self.trail_x = x;
        self.trail_y = y;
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
        self.idle_groom_active = false;
        if action == Action::Fall {
            self.heading = if self.heading.cos() <= 0.0 { 2.7 } else { 0.44 };
            self.wanted_heading = self.heading;
        } else if action == Action::Groom {
            self.heading = 1.24;
            self.wanted_heading = 1.24;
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
            self.idle_groomed = false;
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

        // Compute toy_mode BEFORE virtual leash & heading integration so mouse moves never clobber toy headings!
        let s = if inp.canvas_px > 16.0 { inp.canvas_px } else { 128.0 };
        let locked = (matches!(self.action, Action::Fall | Action::Purr)
            || (self.action == Action::Groom && !self.idle_groom_active))
            && !self.action_finished();
        let any_click = inp.left_clicks > 0 || inp.right_clicks > 0 || inp.mid_clicks > 0;
        let urgent_turn = inp.volume_changed.is_some() || shake_action.is_some();
        let toy_mode = !inp.focus_sleep && !inp.park
            && ((inp.active_toy == InteractiveToy::Fish && self.fish_pos.is_some())
                || (!inp.panel_peek && (inp.toy_menu_open || inp.active_toy != InteractiveToy::None)));

        let mut prop_kind = InteractiveToy::None;
        let mut prop_x = inp.x;
        let mut prop_y = inp.y;
        let mut prop_eat_progress = 0.0f32;
        let toy_rising = inp.toy_left_held && !self.prev_toy_left_held;

        if toy_mode {
            self.idle_groomed = false;
            self.idle_groom_active = false;
            // Clear drag/scroll leftovers while interacting with toys or choosing a toy.
            self.dragging = false;
            self.down_at = None;
            self.scroll_idle = 9.0;
            self.pounce_cooldown = (self.pounce_cooldown - dt).max(0.0);

            if inp.toy_menu_open && !(inp.active_toy == InteractiveToy::Fish && self.fish_pos.is_some()) {
                let damp = (-12.0 * dt).exp();
                self.chase_vx *= damp;
                self.chase_vy *= damp;
                self.speed = self.chase_vx.hypot(self.chase_vy);
                self.pounce_active = false;
                self.wanted_heading = 1.57;
                self.set_action(Action::Sit, false, false);
            } else if inp.active_toy == InteractiveToy::Laser {
                self.fish_pos = None;
                self.fish_stage = FishStage::None;
                if inp.toy_left_held {
                    prop_kind = InteractiveToy::Laser;
                    prop_x = inp.x;
                    prop_y = inp.y;
                    let laser_spd = if let Some((lpx, lpy)) = self.laser_prev {
                        (inp.x - lpx).hypot(inp.y - lpy) / dt
                    } else {
                        0.0
                    };
                    self.laser_prev = Some((inp.x, inp.y));
                    if laser_spd < 40.0 {
                        self.laser_still_secs += dt;
                    } else {
                        self.laser_still_secs = 0.0;
                        if (inp.x - self.pounce_target.0).hypot(inp.y - self.pounce_target.1) > 85.0 {
                            self.pounce_cooldown = 0.0;
                        }
                    }

                    let to_lx = inp.x - self.pos_x;
                    let to_ly = inp.y - self.pos_y;
                    let dist_laser = to_lx.hypot(to_ly);
                    let aim_h = if dist_laser > 6.0 { to_ly.atan2(to_lx) as f32 } else { self.wanted_heading };
                    let (p_dx, p_dy) = paw_screen_offset(aim_h, s);

                    if self.pounce_active {
                        self.chase_vx = 0.0;
                        self.chase_vy = 0.0;
                        self.speed = 0.0;
                        self.wanted_heading = aim_h;
                        let dur_p = follower_duration(Action::Pounce).unwrap_or(0.56);
                        let ph = (self.action_time / dur_p).clamp(0.0, 1.0);
                        if (0.24..=0.64).contains(&ph) {
                            let u = (ph - 0.24) / 0.40;
                            let e = 1.0 - (1.0 - u) * (1.0 - u);
                            self.pos_x = self.pounce_start.0 + (self.pounce_target.0 - self.pounce_start.0) * e;
                            self.pos_y = self.pounce_start.1 + (self.pounce_target.1 - self.pounce_start.1) * e;
                        } else if ph > 0.64 {
                            self.pos_x = self.pounce_target.0;
                            self.pos_y = self.pounce_target.1;
                        }
                        if self.action_finished() {
                            self.pounce_active = false;
                            self.pounce_cooldown = 0.75;
                            self.set_action(Action::Idle, false, false);
                        }
                    } else if self.laser_still_secs >= 0.14 && dist_laser <= 185.0 && self.pounce_cooldown <= 0.0 {
                        self.wanted_heading = aim_h;
                        self.pounce_active = true;
                        self.pounce_start = (self.pos_x, self.pos_y);
                        self.pounce_target = (inp.x - p_dx, inp.y - p_dy);
                        self.chase_vx = 0.0;
                        self.chase_vy = 0.0;
                        self.speed = 0.0;
                        self.set_action(Action::Pounce, true, true);
                    } else {
                        let tx_l = inp.x - p_dx;
                        let ty_l = inp.y - p_dy;
                        let ex_l = tx_l - self.pos_x;
                        let ey_l = ty_l - self.pos_y;
                        let err_l = ex_l.hypot(ey_l);
                        let desired_spd = if err_l > 160.0 {
                            780.0
                        } else if err_l > 36.0 {
                            260.0 + (err_l - 36.0) * 4.2
                        } else {
                            0.0
                        };
                        let target_h = if err_l > 6.0 { ey_l.atan2(ex_l) as f32 } else { aim_h };
                        let align = ((wrap_angle(target_h - self.heading).cos() - 0.15) / 0.85).clamp(0.0, 1.0) as f64;
                        self.wanted_heading = target_h;
                        let fwd_x = self.heading.cos() as f64;
                        let fwd_y = self.heading.sin() as f64;
                        let dvx = fwd_x * desired_spd * align;
                        let dvy = fwd_y * desired_spd * align;
                        let ax = dvx - self.chase_vx;
                        let ay = dvy - self.chase_vy;
                        let ad = ax.hypot(ay);
                        let max_dv = 2400.0 * dt;
                        if ad > max_dv && ad > 1e-6 {
                            self.chase_vx += ax / ad * max_dv;
                            self.chase_vy += ay / ad * max_dv;
                        } else {
                            self.chase_vx = dvx;
                            self.chase_vy = dvy;
                        }
                        self.pos_x += self.chase_vx * dt;
                        self.pos_y += self.chase_vy * dt;
                        self.speed = self.chase_vx.hypot(self.chase_vy);
                        let next_a = if self.speed > 260.0 {
                            Action::Run
                        } else if self.speed > 28.0 {
                            Action::Walk
                        } else {
                            Action::Idle
                        };
                        self.set_action(next_a, false, false);
                    }
                } else {
                    self.laser_prev = None;
                    self.laser_still_secs = 0.0;
                    self.pounce_active = false;
                    let damp = (-9.0 * dt).exp();
                    self.chase_vx *= damp;
                    self.chase_vy *= damp;
                    self.pos_x += self.chase_vx * dt;
                    self.pos_y += self.chase_vy * dt;
                    self.speed = self.chase_vx.hypot(self.chase_vy);
                    if self.speed > 40.0 {
                        self.set_action(Action::Walk, false, false);
                    } else {
                        self.wanted_heading = 1.57;
                        self.set_action(Action::Sit, false, false);
                    }
                }
            } else if inp.active_toy == InteractiveToy::Fish {
                self.laser_prev = None;
                self.laser_still_secs = 0.0;
                self.pounce_active = false;
                let damp = (-10.0 * dt).exp();
                self.chase_vx *= damp;
                self.chase_vy *= damp;

                if toy_rising && !matches!(self.fish_stage, FishStage::Eating { .. }) {
                    self.fish_pos = Some((inp.x, inp.y));
                    let d_fish = (inp.x - self.pos_x).hypot(inp.y - self.pos_y);
                    let to_fx0 = inp.x - self.pos_x;
                    let eat_h = if to_fx0 < 0.0 { 2.20 } else { 0.94 };
                    let (m_dx, m_dy) = mouth_screen_offset(eat_h, s);
                    if d_fish < 220.0 {
                        self.wanted_heading = (inp.y - self.pos_y).atan2(inp.x - self.pos_x) as f32;
                        self.fish_stage = FishStage::NearPounce {
                            start_x: self.pos_x,
                            start_y: self.pos_y,
                            target_x: inp.x - m_dx,
                            target_y: inp.y - m_dy,
                            eat_heading: eat_h,
                        };
                        self.set_action(Action::Pounce, true, true);
                    } else {
                        self.fish_stage = FishStage::SniffAround { elapsed: 0.0 };
                        self.set_action(Action::Sniff, true, false);
                    }
                }

                if let Some((fx, fy)) = self.fish_pos {
                    prop_kind = InteractiveToy::Fish;
                    prop_x = fx;
                    prop_y = fy;
                    let to_fx = fx - self.pos_x;
                    let to_fy = fy - self.pos_y;
                    let dist_fish = to_fx.hypot(to_fy);
                    let aim_h = if dist_fish > 4.0 { to_fy.atan2(to_fx) as f32 } else { self.wanted_heading };
                    let eat_h = if to_fx < 0.0 { 2.20 } else { 0.94 };
                    let (m_dx, m_dy) = mouth_screen_offset(eat_h, s);

                    match self.fish_stage {
                        FishStage::None => {
                            self.fish_pos = None;
                        }
                        FishStage::SniffAround { mut elapsed } => {
                            // Calm curious left-then-right sniff steps strictly along forward heading (zero twitching!).
                            let base_h = if aim_h.sin() < 0.25 { 1.57 } else { aim_h };
                            let target_h = if elapsed < 0.72 {
                                wrap_angle(base_h + 0.55)
                            } else {
                                wrap_angle(base_h - 0.55)
                            };
                            self.wanted_heading = target_h;
                            let align = ((wrap_angle(target_h - self.heading).cos() - 0.15) / 0.85).clamp(0.0, 1.0) as f64;
                            let spd = 52.0 * align;
                            self.pos_x += (self.heading.cos() as f64) * spd * dt;
                            self.pos_y += (self.heading.sin() as f64) * spd * dt;
                            self.speed = spd;
                            self.set_action(Action::Sniff, false, false);
                            elapsed += dt;
                            if elapsed >= 1.45 {
                                self.fish_stage = FishStage::SniffTrail { wobble_t: 0.0 };
                            } else {
                                self.fish_stage = FishStage::SniffAround { elapsed };
                            }
                        }
                        FishStage::SniffTrail { mut wobble_t } => {
                            wobble_t += dt;
                            if dist_fish < 195.0 {
                                self.speed = 0.0;
                                self.wanted_heading = if aim_h.sin() < 0.45 {
                                    if aim_h.cos() < 0.0 { 2.05 } else { 1.10 }
                                } else {
                                    aim_h
                                };
                                self.fish_stage = FishStage::StarryDrool { elapsed: 0.0 };
                                self.set_action(Action::Drool, true, true);
                            } else {
                                // Smooth gentle S-curve sniff trail strictly forward along self.heading.
                                let weave = ((wobble_t * 1.8).sin() * 0.30 * (dist_fish / 260.0).min(1.0)) as f32;
                                let target_h = wrap_angle(aim_h + weave);
                                self.wanted_heading = target_h;
                                let align = ((wrap_angle(target_h - self.heading).cos() - 0.15) / 0.85).clamp(0.0, 1.0) as f64;
                                let spd = 175.0 * align;
                                self.pos_x += (self.heading.cos() as f64) * spd * dt;
                                self.pos_y += (self.heading.sin() as f64) * spd * dt;
                                self.speed = spd;
                                self.set_action(Action::Sniff, false, false);
                                self.fish_stage = FishStage::SniffTrail { wobble_t };
                            }
                        }
                        FishStage::StarryDrool { mut elapsed } => {
                            self.speed = 0.0;
                            // Always face front-3/4 toward viewer so starry eyes & drool are unmistakable.
                            self.wanted_heading = if aim_h.sin() < 0.45 {
                                if aim_h.cos() < 0.0 { 2.05 } else { 1.10 }
                            } else {
                                aim_h
                            };
                            self.set_action(Action::Drool, false, false);
                            elapsed += dt;
                            if elapsed >= 1.05 {
                                self.fish_stage = FishStage::DashToFish;
                                self.set_action(Action::Run, false, false);
                            } else {
                                self.fish_stage = FishStage::StarryDrool { elapsed };
                            }
                        }
                        FishStage::DashToFish => {
                            let ex_eat = fx - m_dx;
                            let ey_eat = fy - m_dy;
                            let dx_t = ex_eat - self.pos_x;
                            let dy_t = ey_eat - self.pos_y;
                            let d_t = dx_t.hypot(dy_t);
                            if d_t < 26.0 {
                                self.pos_x = ex_eat;
                                self.pos_y = ey_eat;
                                self.speed = 0.0;
                                self.wanted_heading = eat_h;
                                self.fish_stage = FishStage::Eating { elapsed: 0.0, eat_heading: eat_h };
                                self.set_action(Action::Feed, true, true);
                            } else {
                                let target_h = dy_t.atan2(dx_t) as f32;
                                self.wanted_heading = target_h;
                                let align = ((wrap_angle(target_h - self.heading).cos() - 0.15) / 0.85).clamp(0.0, 1.0) as f64;
                                let spd = 460.0 * align;
                                self.pos_x += (self.heading.cos() as f64) * spd * dt;
                                self.pos_y += (self.heading.sin() as f64) * spd * dt;
                                self.speed = spd;
                                self.set_action(Action::Run, false, false);
                            }
                        }
                        FishStage::NearPounce { start_x, start_y, target_x, target_y, eat_heading } => {
                            self.speed = 0.0;
                            let dur_p = follower_duration(Action::Pounce).unwrap_or(0.56);
                            let ph = (self.action_time / dur_p).clamp(0.0, 1.0);
                            self.wanted_heading = if ph < 0.24 { aim_h } else { eat_heading };
                            if (0.24..=0.64).contains(&ph) {
                                let u = (ph - 0.24) / 0.40;
                                let e = 1.0 - (1.0 - u) * (1.0 - u);
                                self.pos_x = start_x + (target_x - start_x) * e;
                                self.pos_y = start_y + (target_y - start_y) * e;
                            } else if ph > 0.64 {
                                self.pos_x = target_x;
                                self.pos_y = target_y;
                            }
                            if self.action_finished() {
                                self.fish_stage = FishStage::Eating { elapsed: 0.0, eat_heading };
                                self.set_action(Action::Feed, true, true);
                            }
                        }
                        FishStage::Eating { mut elapsed, eat_heading } => {
                            self.speed = 0.0;
                            elapsed += dt;
                            let feed_dur = follower_duration(Action::Feed).unwrap_or(4.40);
                            let phase_e = (elapsed / feed_dur).clamp(0.0, 1.0);
                            prop_eat_progress = ((phase_e - 0.10) / 0.34).clamp(0.0, 1.0) as f32;
                            if phase_e >= 0.45 {
                                // Fish is finished: turn to 3/4 profile so paw-lick & ear-squish cheek-wipe shine!
                                prop_kind = InteractiveToy::None;
                                prop_eat_progress = 1.0;
                                self.wanted_heading = 1.24;
                            } else {
                                self.wanted_heading = eat_heading;
                            }
                            if elapsed >= 4.38 {
                                self.fish_pos = None;
                                self.fish_stage = FishStage::None;
                                prop_kind = InteractiveToy::None;
                                prop_eat_progress = 0.0;
                                self.wanted_heading = 1.57;
                                self.set_action(Action::Sit, false, false);
                            } else {
                                self.fish_stage = FishStage::Eating { elapsed, eat_heading };
                            }
                        }
                    }
                } else {
                    self.speed = 0.0;
                    self.wanted_heading = 1.57;
                    self.set_action(Action::Sit, false, false);
                }
            }
            self.trail_x = self.pos_x;
            self.trail_y = self.pos_y;
            if let Some(c) = self.pending_cue.take() {
                sound_cue = Some(c);
            }
        } else {
            self.chase_vx = 0.0;
            self.chase_vy = 0.0;
            self.laser_prev = None;
            self.laser_still_secs = 0.0;
            self.pounce_active = false;
            if inp.active_toy != InteractiveToy::Fish || inp.focus_sleep || inp.park {
                self.fish_pos = None;
                self.fish_stage = FishStage::None;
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
                && !matches!(self.action, Action::Fall | Action::Purr | Action::Sleep | Action::Groom)
            {
                // Gently settle facing toward the viewer (+Y in screen space).
                self.wanted_heading = if self.wanted_heading.cos() < 0.0 {
                    2.25
                } else {
                    0.89
                };
            }
        }
        self.prev_toy_left_held = inp.toy_left_held;

        // On clicks, keep the current heading unless facing sharply away so the swat paw doesn't jump away mid-click.
        if inp.focus_sleep {
            self.wanted_heading = 1.57;
        } else if inp.panel_peek {
            self.wanted_heading = 1.57;
        } else if self.action == Action::Groom && !self.action_finished() {
            self.wanted_heading = 1.24;
        } else if inp.park {
            self.wanted_heading = 2.25;
        } else if !toy_mode && self.action == Action::Feed && !self.action_finished() {
            if (self.action_time / 4.40) >= 0.45 {
                self.wanted_heading = 1.24;
            } else if self.heading.sin() < 0.2 {
                self.wanted_heading = 0.94;
            }
        } else if !toy_mode && any_click && self.heading.sin() < -0.45 {
            self.wanted_heading = if self.heading.cos() < 0.0 { 2.25 } else { 0.89 };
        } else if !toy_mode && urgent_turn && self.heading.sin() < 0.2 {
            self.wanted_heading = if self.heading.cos() < 0.0 { 2.25 } else { 0.89 };
        }
        let urgent_face = !toy_mode && (urgent_turn || (any_click && self.heading.sin() < -0.45));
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
        let idle_scale = if inp.idle_scale > 0.05 { inp.idle_scale } else { 1.0 };
        let perched_gaze = inp.focus_sleep || inp.panel_peek
            || (toy_mode && !inp.toy_menu_open && !inp.toy_left_held && self.fish_pos.is_none());
        let focus_sleeping = inp.focus_sleep && self.idle_secs > 25.0 * idle_scale;
        let lock_head = matches!(self.action, Action::Fall | Action::Roll);
        let ptr_vec_x = inp.x - self.pos_x;
        let ptr_vec_y = inp.y - self.pos_y;
        let ptr_vec_d = ptr_vec_x.hypot(ptr_vec_y);
        let focus_gx = ((ptr_vec_x / (ptr_vec_x.abs() + 340.0)) * 1.25).clamp(-1.0, 1.0) as f32;
        let focus_gy = ((ptr_vec_y / (ptr_vec_y.abs() + 300.0)) * 1.25).clamp(-1.0, 1.0) as f32;
        let max_yaw = if perched_gaze { 0.56 } else { 0.62 };
        let head_target = if lock_head || focus_sleeping {
            self.heading
        } else if perched_gaze {
            wrap_angle(self.heading - focus_gx * 0.56)
        } else if !toy_mode
            && !inp.park
            && matches!(self.action, Action::Idle | Action::Sit | Action::Lie)
            && !moving_hint(self.speed)
            && ptr_vec_d > 16.0
            && ptr_vec_d < 180.0
        {
            ptr_vec_y.atan2(ptr_vec_x) as f32
        } else {
            self.wanted_heading
        };
        if lock_head || focus_sleeping {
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
            wrap_angle(self.head_heading - self.heading).clamp(-max_yaw, max_yaw)
        };

        // Exact spring chase placing the projected 3D paw tip directly onto (inp.x, inp.y).
        let any_click_now = any_click
            || (matches!(self.action, Action::Left | Action::Right | Action::Both)
                && !self.action_finished());
        let follow_scale = if any_click_now {
            1.0
        } else if inp.follow_scale > 0.2 {
            inp.follow_scale
        } else {
            1.0
        };
        let (base_paw_dx, base_paw_dy) = paw_screen_offset(self.heading, s);
        let paw_dx = base_paw_dx * follow_scale;
        let paw_dy = base_paw_dy * follow_scale;
        let tx = inp.x - paw_dx;
        let ty = inp.y - paw_dy;
        let ex = tx - self.pos_x;
        let ey = ty - self.pos_y;
        let err = ex.hypot(ey);
        let ptr_dist = ptr_vec_d;

        let clicking_active = any_click_now;
        let inst_speed = if toy_mode || inp.focus_sleep || inp.panel_peek {
            0.0
        } else if !locked || ptr_dist > 260.0 {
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
        if !toy_mode {
            let blend = 1.0 - (-10.0 * dt).exp();
            self.speed += (inst_speed - self.speed) * blend;
        }

        // Drag state.
        if !toy_mode {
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
        }

        let settled_turn = self.idle_secs > 0.45 && !any_activity && ptr_dist < 0.65 * s;
        let moving = !settled_turn && (self.speed > 32.0 || err > 12.0);
        let one_shot_active = self.action_dur.is_some() && !self.action_finished();
        let meow_active = self.action == Action::Meow && !self.action_finished();

        if toy_mode {
            // Action, cues, and motion are driven above by the interactive toy state machine.
        } else if inp.focus_sleep {
            self.idle_groomed = false;
            self.idle_groom_active = false;
            self.wanted_heading = 1.57;
            self.dragging = false;
            let next_focus = if self.idle_secs > 25.0 * idle_scale {
                Action::Sleep
            } else {
                Action::Lie
            };
            self.set_action(next_focus, false, false);
            self.pending_cue = None;
            sound_cue = None;
        } else if inp.panel_peek {
            self.idle_groomed = false;
            self.idle_groom_active = false;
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
            self.click_held_secs = 0.0;
        } else if inp.right_clicks > 0 {
            self.set_action(Action::Right, true, true);
            self.click_held_secs = 0.0;
        } else if inp.mid_clicks > 0 {
            self.set_action(Action::Both, true, true);
            self.click_held_secs = 0.0;
        } else if !meow_active && (self.dragging || inp.window_dragging) {
            let cue = self.action != Action::Stretch;
            self.set_action(Action::Stretch, false, cue);
        } else if one_shot_active
            && !(moving && self.action == Action::Wake && ptr_dist > 90.0)
            && !(moving && self.action == Action::Groom && self.idle_groom_active)
        {
            // Let active click / meow / fall / purr / wake / feed / preview-groom finish cleanly.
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
        } else if self.idle_secs > 15.0 * idle_scale {
            self.set_action(Action::Sleep, false, false);
        } else if self.idle_secs > 9.5 * idle_scale {
            self.set_action(Action::Lie, false, false);
        } else if self.idle_secs >= 7.0 * idle_scale
            && self.idle_secs < 9.5 * idle_scale
            && !self.idle_groomed
        {
            self.idle_groomed = true;
            self.idle_groom_active = true;
            self.wanted_heading = 1.24;
            self.set_action(Action::Groom, true, false);
        } else if self.idle_secs > 4.5 * idle_scale {
            self.set_action(Action::Sit, false, false);
        } else {
            self.set_action(Action::Idle, false, false);
        }
        if self.action != Action::Groom || self.action_finished() {
            self.idle_groom_active = false;
        }

        // Rapid-click press/release paw sync: hold cocked wind-up while held briefly, snap into strike on release.
        let click_dur = follower_duration(self.action).unwrap_or(0.38);
        let (btn_held, prev_held) = match self.action {
            Action::Left => (inp.left_held, self.prev_left_held),
            Action::Right => (inp.right_held, self.prev_right_held),
            Action::Both => (inp.mid_held, self.prev_mid_held),
            _ => (false, false),
        };
        if matches!(self.action, Action::Left | Action::Right | Action::Both) && !self.dragging {
            let just_clicked = match self.action {
                Action::Left => inp.left_clicks > 0,
                Action::Right => inp.right_clicks > 0,
                Action::Both => inp.mid_clicks > 0,
                _ => false,
            };
            if (just_clicked && !btn_held)
                || (prev_held && !btn_held && self.action_time < 0.24 * click_dur)
            {
                self.action_time = 0.24 * click_dur;
            } else if btn_held && self.action_time >= 0.20 * click_dur && self.click_held_secs < 0.18 {
                self.click_held_secs += dt;
                self.action_time = 0.21 * click_dur;
            }
        }
        self.prev_left_held = inp.left_held;
        self.prev_right_held = inp.right_held;
        self.prev_mid_held = inp.mid_held;

        if let Some(c) = self.pending_cue.take() {
            sound_cue = Some(c);
        }

        let (eye_look_x, eye_look_y) = if matches!(self.action, Action::Sleep | Action::Fall | Action::Roll) {
            (0.0f32, 0.0f32)
        } else if perched_gaze {
            (focus_gx, focus_gy)
        } else if ptr_vec_d < 8.0 {
            (0.0f32, 0.0f32)
        } else {
            let scale = (ptr_vec_d / 220.0).clamp(0.15, 1.0);
            (
                ((ptr_vec_x / ptr_vec_d) * scale).clamp(-1.0, 1.0) as f32,
                ((ptr_vec_y / ptr_vec_d) * scale).clamp(-1.0, 1.0) as f32,
            )
        };

        self.gait = match self.action {
            Action::Run => ((self.speed / 300.0) as f32).clamp(1.0, 1.85),
            Action::Walk => ((self.speed / 120.0) as f32).clamp(0.8, 2.4),
            Action::Sniff => {
                if self.speed > 20.0 {
                    1.15
                } else {
                    0.0
                }
            }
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
            Action::Sniff => {
                self.gait_phase = (self.gait_phase + dt * (self.gait.max(1.0) as f64) / dur) % 1.0;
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
            eye_look_x,
            eye_look_y,
            direction: heading_to_dir8(self.heading),
            phase,
            gait: self.gait,
            roll_dir: self.roll_dir,
            loudness: self.loudness,
            drag: self.dragging || inp.window_dragging,
            sound_cue,
            prop_kind,
            prop_x,
            prop_y,
            prop_eat_progress,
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
            assert_eq!(out.action, Action::Lie);
            assert_eq!(out.sound_cue, None);
        }
        assert!(
            (out.heading - 1.57).abs() < 0.15,
            "expected focus watchful heading ~1.57, got {}",
            out.heading
        );
        assert!(
            out.eye_look_x > 0.3,
            "expected eye_look_x to track rightward cursor, got {}",
            out.eye_look_x
        );
        // After extended inactivity in focus mode, cat drifts peacefully to sleep.
        for _ in 0..700 {
            out = f.step(
                0.04,
                PointerInput {
                    x: 1072.0,
                    y: 200.0,
                    focus_sleep: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            assert_eq!(out.sound_cue, None);
        }
        assert_eq!(out.action, Action::Sleep);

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
        assert!(
            peek_out.eye_look_x > 0.4,
            "expected panel_peek eye_look_x > 0.4 looking right, got {}",
            peek_out.eye_look_x
        );
        assert!(
            peek_out.head_yaw < -0.2,
            "expected panel_peek head_yaw < -0.2 following eyes right, got {}",
            peek_out.head_yaw
        );
    }

    #[test]
    fn idle_pace_scales_rest_thresholds() {
        let mut fast = SmoothFollower::new(300.0, 300.0);
        let mut slow = SmoothFollower::new(300.0, 300.0);
        fast.snap(300.0, 300.0);
        slow.snap(300.0, 300.0);
        let mut o_fast = fast.step(0.016, PointerInput { x: 300.0, y: 300.0, idle_scale: 0.65, canvas_px: 128.0, ..Default::default() });
        let mut o_slow = slow.step(0.016, PointerInput { x: 300.0, y: 300.0, idle_scale: 1.85, canvas_px: 128.0, ..Default::default() });
        for _ in 0..110 {
            o_fast = fast.step(0.04, PointerInput { x: 300.0, y: 300.0, idle_scale: 0.65, canvas_px: 128.0, ..Default::default() });
            o_slow = slow.step(0.04, PointerInput { x: 300.0, y: 300.0, idle_scale: 1.85, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(o_fast.action, Action::Sit, "fast pace should sit by ~4.4s");
        assert_eq!(o_slow.action, Action::Idle, "slow pace should still be idle at ~4.4s");
    }

    #[test]
    fn follow_scale_offsets_chase_while_clicks_align() {
        let mut close_f = SmoothFollower::new(300.0, 300.0);
        let mut far_f = SmoothFollower::new(300.0, 300.0);
        let mut o_close = close_f.step(0.016, PointerInput { x: 400.0, y: 300.0, follow_scale: 0.72, canvas_px: 128.0, ..Default::default() });
        let mut o_far = far_f.step(0.016, PointerInput { x: 400.0, y: 300.0, follow_scale: 1.48, canvas_px: 128.0, ..Default::default() });
        for _ in 0..120 {
            o_close = close_f.step(0.016, PointerInput { x: 400.0, y: 300.0, follow_scale: 0.72, canvas_px: 128.0, ..Default::default() });
            o_far = far_f.step(0.016, PointerInput { x: 400.0, y: 300.0, follow_scale: 1.48, canvas_px: 128.0, ..Default::default() });
        }
        let d_close = (o_close.x - 400.0).hypot(o_close.y - 300.0);
        let d_far = (o_far.x - 400.0).hypot(o_far.y - 300.0);
        assert!(d_far > d_close + 12.0, "expected far follow ({d_far}) > close follow ({d_close})");
    }

    #[test]
    fn press_release_syncs_paw_swat() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.snap(300.0, 300.0);
        // Quick tap (press + release same tick) snaps right to strike phase (>= 0.24).
        let tap = f.step(
            0.016,
            PointerInput {
                x: 300.0,
                y: 300.0,
                left_clicks: 1,
                left_held: false,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_eq!(tap.action, Action::Left);
        assert!(tap.phase >= 0.23, "quick tap should snap to strike, got {}", tap.phase);

        // Held press holds cocked wind-up until release.
        let mut f2 = SmoothFollower::new(300.0, 300.0);
        f2.snap(300.0, 300.0);
        let _ = f2.step(0.016, PointerInput { x: 300.0, y: 300.0, left_clicks: 1, left_held: true, canvas_px: 128.0, ..Default::default() });
        let mut held_out = f2.step(0.016, PointerInput { x: 300.0, y: 300.0, left_held: true, canvas_px: 128.0, ..Default::default() });
        for _ in 0..8 {
            held_out = f2.step(0.016, PointerInput { x: 300.0, y: 300.0, left_held: true, canvas_px: 128.0, ..Default::default() });
        }
        assert!(held_out.phase <= 0.22, "brief hold should stay cocked, got {}", held_out.phase);
        let released = f2.step(0.016, PointerInput { x: 300.0, y: 300.0, left_held: false, canvas_px: 128.0, ..Default::default() });
        assert!(released.phase >= 0.23, "release should snap to strike, got {}", released.phase);
    }

    #[test]
    fn feed_action_plays_and_completes() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.snap(300.0, 300.0);
        f.force_play(Action::Feed, false);
        let first = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        assert_eq!(first.action, Action::Feed);
        assert_eq!(first.sound_cue, Some(Action::Feed));
        let mut done = first;
        for _ in 0..222 {
            done = f.step(0.02, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(done.action, Action::Idle);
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

    #[test]
    fn focus_mode_tracks_gaze_across_screen_and_sleeps_when_idle() {
        let mut f = SmoothFollower::new(1600.0, 60.0);
        let settle_at = |f: &mut SmoothFollower, x: f64, y: f64| {
            let mut out = f.step(0.016, PointerInput { x, y, focus_sleep: true, canvas_px: 128.0, ..Default::default() });
            for _ in 0..25 {
                f.set_anchor_pos(1600.0, 60.0);
                out = f.step(0.016, PointerInput { x, y, focus_sleep: true, canvas_px: 128.0, ..Default::default() });
            }
            out
        };

        let p1 = settle_at(&mut f, 200.0, 500.0);
        let p2 = settle_at(&mut f, 1100.0, 500.0);
        let p3 = settle_at(&mut f, 1600.0, 500.0);
        let p4 = settle_at(&mut f, 1850.0, 500.0);

        for (i, p) in [p1, p2, p3, p4].iter().enumerate() {
            assert_eq!(p.action, Action::Lie, "position {} should stay watchful Lie", i + 1);
            assert!(p.eye_look_y > 0.65, "position {} should look downward, got {}", i + 1, p.eye_look_y);
        }
        assert!(p1.eye_look_x < -0.85, "p1 eye_look_x={}", p1.eye_look_x);
        assert!(p2.eye_look_x > -0.82 && p2.eye_look_x < -0.55, "p2 eye_look_x={}", p2.eye_look_x);
        assert!(p3.eye_look_x.abs() < 0.05, "p3 eye_look_x={}", p3.eye_look_x);
        assert!(p4.eye_look_x > 0.40, "p4 eye_look_x={}", p4.eye_look_x);
        assert!(p1.eye_look_x < p2.eye_look_x && p2.eye_look_x < p3.eye_look_x && p3.eye_look_x < p4.eye_look_x);

        assert!(p1.head_yaw > 0.42, "p1 head_yaw={}", p1.head_yaw);
        assert!(p2.head_yaw > 0.25 && p2.head_yaw < 0.45, "p2 head_yaw={}", p2.head_yaw);
        assert!(p3.head_yaw.abs() < 0.05, "p3 head_yaw={}", p3.head_yaw);
        assert!(p4.head_yaw < -0.20, "p4 head_yaw={}", p4.head_yaw);
        assert!(p1.head_yaw > p2.head_yaw && p2.head_yaw > p3.head_yaw && p3.head_yaw > p4.head_yaw);

        // Stay stationary at (1100, 500) for 26s while anchor is updated every tick.
        let mut sleep_out = p4;
        for _ in 0..660 {
            f.set_anchor_pos(1600.0, 60.0);
            sleep_out = f.step(0.04, PointerInput { x: 1100.0, y: 500.0, focus_sleep: true, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(sleep_out.action, Action::Sleep);
        assert_eq!(sleep_out.eye_look_x, 0.0);
        assert_eq!(sleep_out.eye_look_y, 0.0);

        // Moving cursor by 50px wakes straight back to watchful Lie with live gaze.
        f.set_anchor_pos(1600.0, 60.0);
        let awake = f.step(0.016, PointerInput { x: 1150.0, y: 500.0, focus_sleep: true, canvas_px: 128.0, ..Default::default() });
        assert_eq!(awake.action, Action::Lie);
        assert!(awake.eye_look_x < -0.5, "expected live gaze on wake, got {}", awake.eye_look_x);
    }

    #[test]
    fn laser_chase_accelerates_and_pounces_when_stopped() {
        let mut f = SmoothFollower::new(200.0, 200.0);
        let mut saw_chase = false;
        let mut saw_pounce = false;
        let mut prev_x = 200.0;
        let mut first_step = 0.0;
        let mut later_step = 0.0;
        for i in 0..160 {
            let lx = if i < 50 { 200.0 + (i as f64) * 10.0 } else { 700.0 };
            let out = f.step(
                0.016,
                PointerInput {
                    x: lx,
                    y: 200.0,
                    active_toy: InteractiveToy::Laser,
                    toy_left_held: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            assert_eq!(out.prop_kind, InteractiveToy::Laser);
            let dx = out.x - prev_x;
            prev_x = out.x;
            if i == 1 { first_step = dx; }
            if i == 25 { later_step = dx; }
            if matches!(out.action, Action::Walk | Action::Run) { saw_chase = true; }
            if out.action == Action::Pounce { saw_pounce = true; }
        }
        assert!(saw_chase, "expected cat to walk/run chasing laser");
        assert!(later_step > first_step * 2.0, "expected acceleration momentum: first={first_step}, later={later_step}");
        assert!(saw_pounce, "expected cat to pounce when laser stops within range");
    }

    #[test]
    fn fish_near_pounces_directly_and_eats() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        let first = f.step(
            0.016,
            PointerInput {
                x: 420.0,
                y: 300.0,
                active_toy: InteractiveToy::Fish,
                toy_left_held: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        assert_eq!(first.action, Action::Pounce);
        assert_eq!(first.prop_kind, InteractiveToy::Fish);
        let mut saw_feed = false;
        let mut saw_groom_without_fish = false;
        let mut max_eat = 0.0f32;
        let mut final_out = first;
        for _ in 0..480 {
            final_out = f.step(
                0.016,
                PointerInput {
                    x: 420.0,
                    y: 300.0,
                    active_toy: InteractiveToy::Fish,
                    toy_left_held: true,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            if final_out.action == Action::Feed {
                saw_feed = true;
                max_eat = max_eat.max(final_out.prop_eat_progress);
                if final_out.prop_kind == InteractiveToy::None {
                    saw_groom_without_fish = true;
                }
            }
        }
        assert!(saw_feed, "expected near fish pounce to transition to Feed");
        assert!(saw_groom_without_fish, "expected post-meal grooming to continue after fish disappears");
        assert!(max_eat > 0.85, "expected fish eat progress near 1.0, got {max_eat}");
        assert_eq!(final_out.prop_kind, InteractiveToy::None, "expected fish cleared after eating");
    }

    #[test]
    fn fish_far_sniffs_tracks_drools_then_eats() {
        let mut f = SmoothFollower::new(100.0, 300.0);
        let mut stages: Vec<Action> = Vec::new();
        let mut prev_x = 100.0;
        let mut prev_y = 300.0;
        let mut prev_h = f.heading;
        let mut feed_ticks = 0usize;
        let mut checked_mouth = false;
        let mut final_out = f.step(
            0.016,
            PointerInput {
                x: 680.0,
                y: 300.0,
                active_toy: InteractiveToy::Fish,
                toy_left_held: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        stages.push(final_out.action);
        for i in 0..720 {
            // Sweep cursor wildly away while fish is on screen to prove leash never steals heading!
            let fake_cursor_x = if i % 2 == 0 { 40.0 } else { 900.0 };
            final_out = f.step(
                0.016,
                PointerInput {
                    x: if i < 2 { 680.0 } else { fake_cursor_x },
                    y: 300.0,
                    active_toy: InteractiveToy::Fish,
                    toy_left_held: i < 2,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            let step_dx = final_out.x - prev_x;
            let step_dy = final_out.y - prev_y;
            let step_d = step_dx.hypot(step_dy);
            if matches!(final_out.action, Action::Sniff | Action::Run) && step_d > 1.0 {
                let dot = (step_dx / step_d) * (final_out.heading.cos() as f64)
                    + (step_dy / step_d) * (final_out.heading.sin() as f64);
                assert!(dot > 0.75, "cat walked backwards! action={:?} dot={dot:.3} h={}", final_out.action, final_out.heading);
            }
            if final_out.action == Action::Sniff {
                let dh = wrap_angle(final_out.heading - prev_h).abs();
                assert!(dh < 0.25, "heading twitched during Sniff: dh={dh:.3}");
            }
            if final_out.action == Action::Feed {
                feed_ticks += 1;
                if !checked_mouth && feed_ticks == 25 {
                    checked_mouth = true;
                    let (mx, my) = mouth_screen_offset(final_out.heading, 128.0);
                    let dist_m = ((final_out.x + mx) - 680.0).hypot((final_out.y + my) - 300.0);
                    assert!(dist_m < 2.0, "expected mouth within 2px of fish while eating, got {dist_m:.2}px");
                }
            }
            prev_x = final_out.x;
            prev_y = final_out.y;
            prev_h = final_out.heading;
            if stages.last() != Some(&final_out.action) {
                stages.push(final_out.action);
            }
        }
        let i_sniff = stages.iter().position(|&a| a == Action::Sniff).expect("expected Sniff");
        let i_drool = stages.iter().position(|&a| a == Action::Drool).expect("expected Drool");
        let i_run = stages.iter().position(|&a| a == Action::Run).expect("expected Run dash");
        let i_feed = stages.iter().position(|&a| a == Action::Feed).expect("expected Feed");
        assert!(i_sniff < i_drool && i_drool < i_run && i_run < i_feed, "unexpected stage order: {stages:?}");
        assert_eq!(final_out.prop_kind, InteractiveToy::None, "expected fish eaten & cleared");
    }

    #[test]
    fn interactive_standby_stays_grounded_and_tracks_gaze() {
        let mut f = SmoothFollower::new(400.0, 400.0);
        f.heading = 1.57;
        f.head_heading = 1.57;
        f.wanted_heading = 1.57;
        let mut o_left = f.step(0.016, PointerInput { x: 100.0, y: 500.0, active_toy: InteractiveToy::Fish, canvas_px: 128.0, ..Default::default() });
        for _ in 0..30 {
            o_left = f.step(0.016, PointerInput { x: 100.0, y: 500.0, active_toy: InteractiveToy::Fish, canvas_px: 128.0, ..Default::default() });
        }
        let mut o_right = o_left;
        for _ in 0..30 {
            o_right = f.step(0.016, PointerInput { x: 800.0, y: 500.0, active_toy: InteractiveToy::Laser, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(o_left.action, Action::Sit);
        assert_eq!(o_right.action, Action::Sit);
        assert!((o_left.x - 400.0).abs() < 1e-3 && (o_left.y - 400.0).abs() < 1e-3);
        assert!((o_right.x - 400.0).abs() < 1e-3 && (o_right.y - 400.0).abs() < 1e-3);
        assert!((o_left.heading - 1.57).abs() < 0.05);
        assert!((o_right.heading - 1.57).abs() < 0.05);
        assert!(o_left.eye_look_x < -0.4 && o_left.head_yaw > 0.2);
        assert!(o_right.eye_look_x > 0.4 && o_right.head_yaw < -0.2);
    }

    #[test]
    fn fish_above_cat_shows_front_starry_drool_and_completes_even_if_menu_flickers() {
        let mut f = SmoothFollower::new(300.0, 600.0);
        let mut saw_sniff_move = false;
        let mut saw_front_drool = false;
        let mut saw_feed = false;
        let mut prev_x = 300.0;
        let mut prev_y = 600.0;
        let mut final_out = f.step(
            0.016,
            PointerInput {
                x: 300.0,
                y: 100.0,
                active_toy: InteractiveToy::Fish,
                toy_left_held: true,
                canvas_px: 128.0,
                ..Default::default()
            },
        );
        for i in 0..800 {
            let menu_flicker = (i > 40 && i < 55) || (i > 120 && i < 130);
            let peek_flicker = i > 180 && i < 195;
            final_out = f.step(
                0.016,
                PointerInput {
                    x: 300.0,
                    y: 100.0,
                    active_toy: InteractiveToy::Fish,
                    toy_left_held: i < 5,
                    toy_menu_open: menu_flicker,
                    panel_peek: peek_flicker,
                    canvas_px: 128.0,
                    ..Default::default()
                },
            );
            let step_d = (final_out.x - prev_x).hypot(final_out.y - prev_y);
            if final_out.action == Action::Sniff && step_d > 0.2 {
                saw_sniff_move = true;
            }
            if final_out.action == Action::Drool && final_out.heading.sin() > 0.4 {
                saw_front_drool = true;
            }
            if final_out.action == Action::Feed {
                saw_feed = true;
            }
            prev_x = final_out.x;
            prev_y = final_out.y;
        }
        assert!(saw_sniff_move, "expected SniffAround to wander curiously");
        assert!(saw_front_drool, "expected StarryDrool to turn face forward toward viewer even when fish is above cat");
        assert!(saw_feed, "expected fish interaction to reach Feed despite menu/peek flicker");
        assert_eq!(final_out.prop_kind, InteractiveToy::None, "expected fish eaten & cleared");
    }

    #[test]
    fn groom_action_locks_flattering_angle_and_finishes() {
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.force_play(Action::Groom, false);
        assert_eq!(Action::Groom.name(), "groom");
        assert_eq!(Action::Groom.duration(), 2800);
        let mut out = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        assert_eq!(out.action, Action::Groom);
        assert!((out.heading - 1.24).abs() < 0.02, "expected flattering 3/4 grooming angle 1.24, got {}", out.heading);
        for _ in 0..100 {
            out = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        }
        assert_eq!(out.action, Action::Groom);
        assert!((out.heading - 1.24).abs() < 0.02, "expected heading locked during Groom, got {}", out.heading);
        for _ in 0..100 {
            out = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        }
        assert!(matches!(out.action, Action::Idle | Action::Sit), "expected Groom to finish cleanly, got {:?}", out.action);
    }

    #[test]
    fn idle_auto_groom_runs_silently_and_yields_to_motion() {
        // 1. Full idle chain: Idle -> Sit -> autonomous Groom (silent, turns toward 1.24, once) -> Lie -> Sleep
        let mut f = SmoothFollower::new(300.0, 300.0);
        f.snap(300.0, 300.0);
        let mut out = f.step(0.016, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        let mut groom_entries = 0usize;
        let mut prev_action = out.action;
        let mut groom_heading = 0.0f32;
        for _ in 0..460 {
            out = f.step(0.04, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
            if out.action == Action::Groom {
                assert_eq!(out.sound_cue, None, "autonomous idle grooming must be silent");
                if prev_action != Action::Groom {
                    groom_entries += 1;
                }
                groom_heading = out.heading;
            }
            prev_action = out.action;
        }
        assert_eq!(groom_entries, 1, "expected exactly one autonomous groom per idle stretch");
        assert!((groom_heading - 1.24).abs() < 0.05, "expected idle groom heading ~1.24, got {groom_heading}");
        assert_eq!(out.action, Action::Sleep, "expected Sleep after idle groom -> Lie");

        // 2. Interruptibility: moving cursor mid-autonomous-groom immediately switches to Walk/Run
        let mut f2 = SmoothFollower::new(300.0, 300.0);
        f2.snap(300.0, 300.0);
        let mut in_groom = false;
        for _ in 0..260 {
            let o = f2.step(0.04, PointerInput { x: 300.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
            if o.action == Action::Groom {
                in_groom = true;
                break;
            }
        }
        assert!(in_groom, "expected cat to enter autonomous Groom");
        let moved = f2.step(0.016, PointerInput { x: 520.0, y: 300.0, canvas_px: 128.0, ..Default::default() });
        assert!(matches!(moved.action, Action::Walk | Action::Run), "expected motion to interrupt idle Groom, got {:?}", moved.action);
    }
}
