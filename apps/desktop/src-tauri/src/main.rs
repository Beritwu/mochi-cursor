#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use mochi_core::{PetCore,mirror};
use serde::Serialize;
use std::{sync::{Arc,Mutex},time::{Duration,Instant}};
use tauri::{Emitter,Listener,Manager,PhysicalPosition,LogicalSize,menu::{Menu,MenuItem},tray::TrayIconBuilder};

#[derive(Clone)]
struct Settings { visible:bool, mode:String, coat:String, hat:String, neck:String }
#[derive(Clone,Serialize)]
struct PetFrame { action:String, direction:u8, frame:String, mirror:bool, phase:f64, mode:String, coat:String, visible:bool,hat:String,neck:String }

fn main() {
 let settings=Arc::new(Mutex::new(Settings{visible:true,mode:"rig2d".into(),coat:"black".into(),hat:"none".into(),neck:"none".into()}));
 tauri::Builder::default().setup(move |app| {
  let win=app.get_webview_window("pet").ok_or("missing pet window")?;
  let can_click_through=win.set_ignore_cursor_events(true).is_ok();
  let _=win.set_focusable(false);
  let mode=MenuItem::with_id(app,"mode","Switch layered 2D / original sprites",true,None::<&str>)?;
  let coat=MenuItem::with_id(app,"coat","Switch coat (2D)",true,None::<&str>)?;
  let toggle=MenuItem::with_id(app,"toggle","Show / Hide",true,None::<&str>)?; let outfit_a=MenuItem::with_id(app,"outfit-a","Outfit A",true,None::<&str>)?; let outfit_b=MenuItem::with_id(app,"outfit-b","Outfit B",true,None::<&str>)?; let outfit_none=MenuItem::with_id(app,"outfit-none","No accessories",true,None::<&str>)?; let hat=MenuItem::with_id(app,"hat","Cycle headwear",true,None::<&str>)?; let neck=MenuItem::with_id(app,"neck","Cycle neckwear",true,None::<&str>)?;
  let small=MenuItem::with_id(app,"size64","Pet size: 64",true,None::<&str>)?; let medium=MenuItem::with_id(app,"size96","Pet size: 96",true,None::<&str>)?; let large=MenuItem::with_id(app,"size128","Pet size: 128",true,None::<&str>)?; let quit=MenuItem::with_id(app,"quit","Quit",true,None::<&str>)?;
  let menu=Menu::with_items(app,&[&mode,&coat,&outfit_a,&outfit_b,&outfit_none,&hat,&neck,&small,&medium,&large,&toggle,&quit])?;
  let state=settings.clone();
  let mut tray=TrayIconBuilder::new().menu(&menu).tooltip("Mochi Cursor")
   .on_menu_event(move |app,e| {
    if e.id().as_ref()=="quit" {app.exit(0);return} if let Some(size)=match e.id().as_ref(){"size64"=>Some(64.),"size96"=>Some(96.),"size128"=>Some(128.),_=>None}{if let Some(w)=app.get_webview_window("pet"){let _=w.set_size(LogicalSize::new(size,size));}return}
    if let Ok(mut s)=state.lock(){ match e.id().as_ref(){
      "mode"=>s.mode=if s.mode=="rig2d"{"2d"}else{"rig2d"}.into(),"outfit-a"=>{s.mode="rig2d".into();s.coat="black".into();s.hat="a".into();s.neck="a".into();},"outfit-b"=>{s.mode="rig2d".into();s.coat="black".into();s.hat="b".into();s.neck="b".into();},"outfit-none"=>{s.hat="none".into();s.neck="none".into();},"hat"=>{s.mode="rig2d".into();s.coat="black".into();s.hat=match s.hat.as_str(){"none"=>"a","a"=>"b",_=>"none"}.into();},"neck"=>{s.mode="rig2d".into();s.coat="black".into();s.neck=match s.neck.as_str(){"none"=>"a","a"=>"b",_=>"none"}.into();},
      "coat"=>s.coat=if s.coat=="black"{"orange"}else{"black"}.into(),
      "toggle"=>s.visible=!s.visible,_=>{}
    }}
   });
  if let Some(icon)=app.default_window_icon(){tray=tray.icon(icon.clone());}
  tray.build(app)?;
  let app=app.handle().clone();let state=settings.clone();
  let smoke=std::env::args().any(|a|a=="--smoke"); let receipt=Arc::new(std::sync::atomic::AtomicBool::new(false)); let mark=receipt.clone(); app.listen("pet-ready",move |e|{if serde_json::from_str::<serde_json::Value>(e.payload()).ok().and_then(|v|if v.get("renderer").and_then(|s|s.as_str())==Some("openbone"){v.get("paintedPixels").and_then(|v|v.as_u64())}else{None}).unwrap_or(0)>=16 { mark.store(true,std::sync::atomic::Ordering::Relaxed); }});
  std::thread::spawn(move || {
   use device_query::{DeviceQuery,DeviceState};
   let supported=!cfg!(target_os="linux")||
      (std::env::var_os("DISPLAY").is_some()&&std::env::var("XDG_SESSION_TYPE").unwrap_or_default()!="wayland");
   let mouse=if supported&&!smoke{DeviceState::checked_new()}else{None};
   let start=Instant::now();let mut core=PetCore::new(0);let mut buttons=[false;3];
   let mut last=None;let mut shown=false;
   loop {
    let t=start.elapsed().as_millis() as u64;
    let Some(win)=app.get_webview_window("pet") else {break};
    if smoke&&t>=8000{app.exit(if receipt.load(std::sync::atomic::Ordering::Relaxed){0}else{2});break}
    if let Some(device)=mouse.as_ref(){
     let m=device.get_mouse();
     core.pointer(m.coords.0,m.coords.1,t);
     // Index 0 is unused by device_query; left/right/middle are the first three.
     for (idx,slot) in buttons.iter_mut().enumerate(){
      let index=if cfg!(target_os="linux"){[1,3,2][idx]}else{idx+1}; let b=m.button_pressed.get(index).copied().unwrap_or(false);
      if b!=*slot{if b{core.down(idx as u8,t)}else{core.up(idx as u8,t)} *slot=b;}
     }
     if last!=Some(m.coords){
      let (x,y)=win.cursor_position().map(|p|(p.x as i32,p.y as i32)).unwrap_or(m.coords);
      let mut px=x.saturating_add(12);let mut py=y.saturating_add(12);
      if let Ok(Some(mon))=win.monitor_from_point(x as f64,y as f64){
       let top=mon.position();let sz=mon.size();
       let size=win.outer_size().unwrap_or(tauri::PhysicalSize::new(96,96));
       px=px.clamp(top.x,(top.x+sz.width as i32-size.width as i32).max(top.x));
       py=py.clamp(top.y,(top.y+sz.height as i32-size.height as i32).max(top.y));
      }
      let _=win.set_position(PhysicalPosition::new(px,py));last=Some(m.coords);
     }
    }
    core.tick(t);
    let Ok(s)=state.lock().map(|v|v.clone()) else {break};
    let should_show=!smoke&&s.visible&&can_click_through&&mouse.is_some();
    if should_show!=shown {
     if should_show{let _=win.show();}else{let _=win.hide();}
     shown=should_show;
    }
    let phase=core.phase(t,1.0);
    let _=app.emit("pet-frame",PetFrame{action:core.action.name().into(),direction:core.direction,frame:core.frame(t,1.0),mirror:mirror(core.action,core.direction),phase,mode:s.mode,coat:s.coat,visible:s.visible,hat:s.hat,neck:s.neck});
    std::thread::sleep(Duration::from_millis(33));
   }
  });
  Ok(())
 }).run(tauri::generate_context!()).expect("desktop runtime failed");
}
