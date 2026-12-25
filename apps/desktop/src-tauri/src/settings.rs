use popurrs_core::Action;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub visible: bool,
    pub quiet: bool,
    pub park: bool,
    pub typing_ghost_enabled: bool,
    pub autostart: bool,
    pub size: u16,
    pub coat: String,
    pub expr: String,
    pub hat: String,
    pub glasses: String,
    pub neck: String,
    pub clothes: String,
    pub socks: String,
    pub idle_pace: String,
    pub follow_distance: String,
    pub laser_dot: String,
    pub active_toy: String,
    pub eye_color: String,
    pub glow_rim: bool,
    #[serde(default = "default_true")]
    pub sfx_meow: bool,
    #[serde(default = "default_true")]
    pub sfx_click: bool,
    #[serde(default = "default_true")]
    pub sfx_mood: bool,
    #[serde(default = "default_true")]
    pub sfx_motion: bool,
    pub volume: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            visible: true,
            quiet: false,
            park: false,
            typing_ghost_enabled: true,
            autostart: false,
            size: 128,
            coat: "black".into(),
            expr: "auto".into(),
            hat: "none".into(),
            glasses: "none".into(),
            neck: "none".into(),
            clothes: "none".into(),
            socks: "none".into(),
            idle_pace: "normal".into(),
            follow_distance: "normal".into(),
            laser_dot: "none".into(),
            active_toy: "none".into(),
            eye_color: "auto".into(),
            glow_rim: false,
            sfx_meow: true,
            sfx_click: true,
            sfx_mood: true,
            sfx_motion: true,
            volume: 85,
        }
    }
}

impl Settings {
    pub fn sound_enabled_for(&self, action: Action) -> bool {
        match action {
            Action::Meow => self.sfx_meow,
            Action::Left | Action::Right | Action::Both | Action::Pounce => self.sfx_click,
            Action::Purr | Action::Fall | Action::Wake | Action::Feed | Action::Groom | Action::Drool => self.sfx_mood,
            Action::Roll | Action::Stretch => self.sfx_motion,
            _ => true,
        }
    }

    pub fn idle_scale(&self) -> f64 {
        match self.idle_pace.as_str() {
            "fast" => 0.65,
            "slow" => 1.85,
            _ => 1.0,
        }
    }

    pub fn follow_scale(&self) -> f64 {
        match self.follow_distance.as_str() {
            "close" => 0.72,
            "far" => 1.48,
            _ => 1.0,
        }
    }

    pub fn sanitize(&mut self) {
        self.size = match self.size {
            96 | 128 | 160 => self.size,
            s if s < 112 => 96,
            s if s > 144 => 160,
            _ => 128,
        };
        self.volume = self.volume.min(100);
        self.coat = match self.coat.as_str() {
            "black" | "orange" | "tuxedo" | "white" | "calico" => self.coat.clone(),
            _ => "black".into(),
        };
        self.expr = match self.expr.as_str() {
            "auto" | "neutral" | "happy" | "curious" | "smug" | "confused" | "angry"
            | "scared" | "surprised" | "sleepy" | "cuddly" => self.expr.clone(),
            _ => "auto".into(),
        };
        for slot in [
            &mut self.hat,
            &mut self.glasses,
            &mut self.neck,
            &mut self.clothes,
            &mut self.socks,
        ] {
            *slot = match slot.as_str() {
                "none" | "a" | "b" => slot.clone(),
                _ => "none".into(),
            };
        }
        self.idle_pace = match self.idle_pace.as_str() {
            "fast" | "normal" | "slow" => self.idle_pace.clone(),
            _ => "normal".into(),
        };
        self.follow_distance = match self.follow_distance.as_str() {
            "close" | "normal" | "far" => self.follow_distance.clone(),
            _ => "normal".into(),
        };
        self.laser_dot = match self.laser_dot.as_str() {
            "none" | "red" | "green" | "amber" => self.laser_dot.clone(),
            _ => "none".into(),
        };
        self.active_toy = match self.active_toy.as_str() {
            "none" | "laser" | "fish" => self.active_toy.clone(),
            _ => "none".into(),
        };
        self.eye_color = match self.eye_color.as_str() {
            "auto" | "gold" | "green" | "blue" | "pink" | "violet" | "odd" => {
                self.eye_color.clone()
            }
            _ => "auto".into(),
        };
    }

    pub fn load(path: &Path) -> Self {
        let mut s = fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .unwrap_or_default();
        s.sanitize();
        s
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
        }
        let body = serde_json::to_string_pretty(self)
            .map_err(|e| format!("serialize settings failed: {e}"))?;
        fs::write(path, body).map_err(|e| format!("write settings failed: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn settings_roundtrip_save_and_load() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("popurrs_settings_test_{nonce}"));
        let path = dir.join("settings.json");

        let original = Settings {
            visible: false,
            quiet: true,
            park: true,
            typing_ghost_enabled: false,
            autostart: true,
            size: 160,
            coat: "calico".into(),
            expr: "smug".into(),
            hat: "a".into(),
            glasses: "b".into(),
            neck: "b".into(),
            clothes: "a".into(),
            socks: "b".into(),
            idle_pace: "slow".into(),
            follow_distance: "far".into(),
            laser_dot: "red".into(),
            active_toy: "laser".into(),
            eye_color: "odd".into(),
            glow_rim: true,
            sfx_meow: true,
            sfx_click: false,
            sfx_mood: true,
            sfx_motion: false,
            volume: 42,
        };
        original.save(&path).expect("save should succeed");
        let loaded = Settings::load(&path);
        assert_eq!(loaded, original);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_sanitize_fixes_invalid_values() {
        let mut s = Settings {
            size: 500,
            volume: 250,
            coat: "invalid".into(),
            expr: "bogus".into(),
            hat: "invalid".into(),
            glasses: "bad".into(),
            neck: "nope".into(),
            clothes: "nope".into(),
            socks: "nope".into(),
            idle_pace: "warp".into(),
            follow_distance: "moon".into(),
            laser_dot: "ultraviolet".into(),
            active_toy: "laser_cannon".into(),
            eye_color: "rainbow".into(),
            ..Settings::default()
        };
        s.sanitize();
        assert_eq!(s.size, 160);
        assert_eq!(s.volume, 100);
        assert_eq!(s.coat, "black");
        assert_eq!(s.expr, "auto");
        assert_eq!(s.hat, "none");
        assert_eq!(s.glasses, "none");
        assert_eq!(s.neck, "none");
        assert_eq!(s.clothes, "none");
        assert_eq!(s.socks, "none");
        assert_eq!(s.idle_pace, "normal");
        assert_eq!(s.follow_distance, "normal");
        assert_eq!(s.laser_dot, "none");
        assert_eq!(s.active_toy, "none");
        assert_eq!(s.eye_color, "auto");

        s.size = 64;
        s.coat = "calico".into();
        s.expr = "curious".into();
        s.clothes = "a".into();
        s.socks = "b".into();
        s.idle_pace = "fast".into();
        s.follow_distance = "close".into();
        s.laser_dot = "green".into();
        s.active_toy = "fish".into();
        s.eye_color = "violet".into();
        s.sanitize();
        assert_eq!(s.size, 96);
        assert_eq!(s.coat, "calico");
        assert_eq!(s.expr, "curious");
        assert_eq!(s.clothes, "a");
        assert_eq!(s.socks, "b");
        assert_eq!(s.idle_pace, "fast");
        assert_eq!(s.follow_distance, "close");
        assert_eq!(s.laser_dot, "green");
        assert_eq!(s.active_toy, "fish");
        assert_eq!(s.eye_color, "violet");
    }

    #[test]
    fn settings_ignores_legacy_mode_field() {
        let raw = r#"{"mode":"rig2d","coat":"calico","size":128,"volume":70}"#;
        let mut parsed: Settings = serde_json::from_str(raw).expect("legacy json should parse");
        parsed.sanitize();
        assert_eq!(parsed.coat, "calico");
        assert_eq!(parsed.expr, "auto");
        assert_eq!(parsed.glasses, "none");
        assert_eq!(parsed.clothes, "none");
        assert_eq!(parsed.socks, "none");
        assert_eq!(parsed.idle_pace, "normal");
        assert_eq!(parsed.follow_distance, "normal");
        assert_eq!(parsed.laser_dot, "none");
        assert_eq!(parsed.active_toy, "none");
        assert_eq!(parsed.eye_color, "auto");
        assert!(!parsed.glow_rim);
        assert!(parsed.sfx_meow && parsed.sfx_click && parsed.sfx_mood && parsed.sfx_motion);
        assert_eq!(parsed.size, 128);
        assert_eq!(parsed.volume, 70);
    }

    #[test]
    fn sound_enabled_for_respects_category_toggles() {
        let s = Settings {
            sfx_meow: true,
            sfx_click: false,
            sfx_mood: false,
            sfx_motion: true,
            ..Settings::default()
        };
        assert!(s.sound_enabled_for(Action::Meow));
        assert!(!s.sound_enabled_for(Action::Left));
        assert!(!s.sound_enabled_for(Action::Right));
        assert!(!s.sound_enabled_for(Action::Both));
        assert!(!s.sound_enabled_for(Action::Purr));
        assert!(!s.sound_enabled_for(Action::Fall));
        assert!(!s.sound_enabled_for(Action::Feed));
        assert!(s.sound_enabled_for(Action::Roll));
        assert!(s.sound_enabled_for(Action::Stretch));
    }
}
