use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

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
            volume: 85,
        }
    }
}

impl Settings {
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

        s.size = 64;
        s.coat = "calico".into();
        s.expr = "curious".into();
        s.clothes = "a".into();
        s.socks = "b".into();
        s.sanitize();
        assert_eq!(s.size, 96);
        assert_eq!(s.coat, "calico");
        assert_eq!(s.expr, "curious");
        assert_eq!(s.clothes, "a");
        assert_eq!(s.socks, "b");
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
        assert_eq!(parsed.size, 128);
        assert_eq!(parsed.volume, 70);
    }
}
