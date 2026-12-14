//! Preferences kept between sessions on this computer (`preferencias.json`
//! in the program's settings folder): the size of the text, the theme,
//! AutoCAD's keys and the onboarding missions done. Never read or written
//! by the tests.

use std::path::PathBuf;

/// How big the whole window is drawn: text, tiles, bars and Properties
/// grow together (`docs/INTERFAZ.md` §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextSize {
    #[default]
    Normal,
    Large,
    Larger,
}

impl TextSize {
    pub const ALL: [TextSize; 3] = [TextSize::Normal, TextSize::Large, TextSize::Larger];

    pub fn name(self) -> &'static str {
        match self {
            TextSize::Normal => "Normal",
            TextSize::Large => "Grande",
            TextSize::Larger => "Muy grande",
        }
    }

    /// egui's zoom factor.
    pub fn zoom(self) -> f32 {
        match self {
            TextSize::Normal => 1.0,
            TextSize::Large => 1.2,
            TextSize::Larger => 1.4,
        }
    }

    fn key(self) -> &'static str {
        match self {
            TextSize::Normal => "normal",
            TextSize::Large => "grande",
            TextSize::Larger => "muy grande",
        }
    }

    fn from_key(s: &str) -> Self {
        TextSize::ALL
            .into_iter()
            .find(|t| t.key() == s)
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prefs {
    pub text_size: TextSize,
    pub dark: bool,
    pub keys_autocad: bool,
    /// Revit's two-letter shortcuts (WA, DR, MV, MM…), which start at once;
    /// they take precedence over `keys_autocad`.
    pub keys_revit: bool,
    /// The unit lengths are shown and typed in.
    pub units: crate::units::LengthUnit,
    /// Ids of the missions done.
    pub missions_done: Vec<String>,
    /// The welcome card offering the missions was answered.
    pub welcomed: bool,
    /// Projects opened or saved lately, the last first.
    pub recent: Vec<String>,
    /// The price bank (BC3) opened last, opened again when needed.
    pub price_bank: Option<String>,
    /// The quality of the 3D picture (none: as the computer goes).
    pub quality_3d: Option<crate::view3d::look::Quality>,
    /// How the 3D view draws the materials' textures: `completas`,
    /// `ligeras` or `no` (none: as the computer goes).
    pub textures_3d: Option<String>,
    /// How the 3D view moves (`docs/INTERFAZ.md` §12.5).
    pub nav: Navigation,
    /// The relief of the textures in 3D (bricks' bevels, boards' lips…).
    pub relief_3d: bool,
    /// Water moving in 3D.
    pub water_3d: bool,
    /// Plans, sections and drawings made on another thread when they take
    /// long (0.85); off, at once, as before.
    pub draw_aside: bool,
    /// The ribbon folded: only the names of its panels, which open when
    /// pressed.
    pub ribbon_compact: bool,
    /// The drawing over the whole window, with the bars and palettes
    /// floating on it (W10, as Synaps and 1to10); off (by default, as
    /// Antonio preferred on 27/11/2026), side by side.
    pub floating_panels: bool,
    /// The window of before the drawing-centred interface
    /// (`docs/INTERFAZ_DIBUJO.md`): ribbon, tiles, navigator and
    /// Properties side by side. Off by default; it goes when the new one is
    /// done (ID8).
    pub interface_classic: bool,
    /// The inspector pinned to the right (drawing-centred interface); if
    /// not, it comes up beside what is chosen.
    pub inspector_pinned: bool,
    /// Look for a new version on GitHub when ArchiSim opens.
    pub check_updates: bool,
    /// A version the user chose not to be told about again.
    pub skipped_version: Option<String>,
    /// Whether one finger draws (as the Pencil) instead of moving the view
    /// (`docs/IPAD.md` §2); None: it does until a Pencil is seen.
    pub finger_draws: Option<bool>,
    /// The touch size: bigger buttons and handles (`docs/IPAD.md` §3);
    /// None: on once the screen has been touched.
    pub touch_size: Option<bool>,
    /// The number keypad on the drawing, on a touch screen.
    pub keypad: bool,
    /// The window already set out for a touch screen once (the ribbon
    /// folded): not again, so what the person changes stays.
    pub touch_layout: bool,
    /// The assistant (Colaboración → Asistente): who answers ("anthropic"
    /// or "openai"), which model, at which address (empty: the usual one)
    /// and with which key, kept on this computer only.
    pub assistant_provider: String,
    pub assistant_model: String,
    pub assistant_url: String,
    pub assistant_key: String,
}

/// How the 3D view moves: speeds from 1 to 10 (5 is as it always was) and
/// the helps against getting lost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Navigation {
    /// Walking and flying with W A S D.
    pub walk: u8,
    /// Turning the view with the right button.
    pub turn: u8,
    /// Each step of the wheel.
    pub wheel: u8,
    /// Turn about what is under the cursor (none there: the selection, or
    /// the middle of the view).
    pub pivot_under_cursor: bool,
    /// Do not go further than a few times the size of the model.
    pub keep_near: bool,
    /// Moving the mouse up looks down.
    pub invert: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Navigation {
            walk: 5,
            turn: 5,
            wheel: 5,
            pivot_under_cursor: true,
            keep_near: true,
            invert: false,
        }
    }
}

impl Navigation {
    /// The factor of a speed from 1 to 10: 5 is 1, each step about a third
    /// more or less (1 is a quarter, 10 three times).
    pub fn factor(speed: u8) -> f32 {
        1.32_f32.powi(speed.clamp(1, 10) as i32 - 5)
    }
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            text_size: TextSize::Normal,
            dark: false,
            keys_autocad: true,
            keys_revit: true,
            units: crate::units::LengthUnit::Metre,
            missions_done: Vec::new(),
            welcomed: false,
            recent: Vec::new(),
            price_bank: None,
            textures_3d: None,
            quality_3d: None,
            nav: Navigation::default(),
            relief_3d: true,
            water_3d: true,
            draw_aside: true,
            ribbon_compact: false,
            floating_panels: false,
            interface_classic: false,
            inspector_pinned: false,
            check_updates: true,
            skipped_version: None,
            finger_draws: None,
            touch_size: None,
            keypad: true,
            touch_layout: false,
            assistant_provider: "anthropic".into(),
            assistant_model: String::new(),
            assistant_url: String::new(),
            assistant_key: String::new(),
        }
    }
}

/// The program's settings folder (the same as the library's and the
/// team's).
pub fn settings_dir() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library").join("Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    }?;
    Some(base.join("ArchiSim"))
}

fn file() -> Option<PathBuf> {
    settings_dir().map(|d| d.join("preferencias.json"))
}

impl Prefs {
    pub fn to_json(&self) -> String {
        let v = serde_json::json!({
            "tamaño_letra": self.text_size.key(),
            "tema_oscuro": self.dark,
            "teclas_autocad": self.keys_autocad,
            "teclas_revit": self.keys_revit,
            "unidades": self.units.symbol(),
            "misiones_hechas": self.missions_done,
            "bienvenida": self.welcomed,
            "recientes": self.recent,
            "banco_de_precios": self.price_bank,
            "texturas_3d": self.textures_3d,
            "calidad_3d": self.quality_3d.map(|q| q.key()),
            "navegacion": {
                "paseo": self.nav.walk,
                "giro": self.nav.turn,
                "rueda": self.nav.wheel,
                "girar_bajo_el_cursor": self.nav.pivot_under_cursor,
                "no_alejarse": self.nav.keep_near,
                "invertir": self.nav.invert,
            },
            "relieve_3d": self.relief_3d,
            "agua_en_movimiento": self.water_3d,
            "dibujar_aparte": self.draw_aside,
            "cinta_recogida": self.ribbon_compact,
            "paneles_flotantes": self.floating_panels,
            "interfaz_clasica": self.interface_classic,
            "inspector_fijo": self.inspector_pinned,
            "buscar_actualizaciones": self.check_updates,
            "version_saltada": self.skipped_version,
            "dedo_dibuja": self.finger_draws,
            "tamano_tactil": self.touch_size,
            "teclado_numerico": self.keypad,
            "disposicion_tactil": self.touch_layout,
            "asistente_proveedor": self.assistant_provider,
            "asistente_modelo": self.assistant_model,
            "asistente_direccion": self.assistant_url,
            "asistente_clave": self.assistant_key,
        });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }

    /// Reads what it knows and keeps the default for the rest (a file of
    /// a newer version, or touched by hand, still opens).
    pub fn from_json(text: &str) -> Self {
        let d = Prefs::default();
        let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
            return d;
        };
        let flag = |k: &str, def: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(def);
        let text =
            |k: &str, def: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or(def).to_string();
        Prefs {
            text_size: v
                .get("tamaño_letra")
                .and_then(|x| x.as_str())
                .map_or(d.text_size, TextSize::from_key),
            dark: flag("tema_oscuro", d.dark),
            keys_autocad: flag("teclas_autocad", d.keys_autocad),
            keys_revit: flag("teclas_revit", d.keys_revit),
            units: v
                .get("unidades")
                .and_then(|x| x.as_str())
                .and_then(crate::units::LengthUnit::from_symbol)
                .unwrap_or(d.units),
            missions_done: v
                .get("misiones_hechas")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            welcomed: flag("bienvenida", d.welcomed),
            recent: v
                .get("recientes")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            price_bank: v
                .get("banco_de_precios")
                .and_then(|x| x.as_str())
                .map(str::to_string),
            quality_3d: v
                .get("calidad_3d")
                .and_then(|x| x.as_str())
                .and_then(crate::view3d::look::Quality::from_key),
            // Version 0.47.2 kept on or off (on hung some Macs): that
            // choice is forgotten, and the computer's default taken.
            textures_3d: v
                .get("texturas_3d")
                .and_then(|x| x.as_str())
                .map(str::to_string),
            nav: {
                let n = v.get("navegacion");
                let dn = Navigation::default();
                let speed = |k: &str, def: u8| {
                    n.and_then(|n| n.get(k))
                        .and_then(|x| x.as_u64())
                        .map_or(def, |x| x.clamp(1, 10) as u8)
                };
                let on = |k: &str, def: bool| {
                    n.and_then(|n| n.get(k))
                        .and_then(|x| x.as_bool())
                        .unwrap_or(def)
                };
                Navigation {
                    walk: speed("paseo", dn.walk),
                    turn: speed("giro", dn.turn),
                    wheel: speed("rueda", dn.wheel),
                    pivot_under_cursor: on("girar_bajo_el_cursor", dn.pivot_under_cursor),
                    keep_near: on("no_alejarse", dn.keep_near),
                    invert: on("invertir", dn.invert),
                }
            },
            relief_3d: flag("relieve_3d", d.relief_3d),
            water_3d: flag("agua_en_movimiento", d.water_3d),
            draw_aside: flag("dibujar_aparte", d.draw_aside),
            ribbon_compact: flag("cinta_recogida", d.ribbon_compact),
            floating_panels: flag("paneles_flotantes", d.floating_panels),
            interface_classic: flag("interfaz_clasica", d.interface_classic),
            inspector_pinned: flag("inspector_fijo", d.inspector_pinned),
            check_updates: flag("buscar_actualizaciones", d.check_updates),
            skipped_version: v["version_saltada"].as_str().map(str::to_string),
            finger_draws: v["dedo_dibuja"].as_bool(),
            touch_size: v["tamano_tactil"].as_bool(),
            keypad: flag("teclado_numerico", d.keypad),
            touch_layout: flag("disposicion_tactil", d.touch_layout),
            assistant_provider: text("asistente_proveedor", &d.assistant_provider),
            assistant_model: text("asistente_modelo", &d.assistant_model),
            assistant_url: text("asistente_direccion", &d.assistant_url),
            assistant_key: text("asistente_clave", &d.assistant_key),
        }
    }

    /// The preferences of this computer; in the tests, the defaults with
    /// the welcome already answered.
    pub fn load() -> Self {
        if cfg!(test) {
            return Prefs {
                welcomed: true,
                units: crate::units::LengthUnit::Millimetre,
                // The tests click where the plan was drawn side by side.
                floating_panels: false,
                interface_classic: true,
                inspector_pinned: false,
                ..Default::default()
            };
        }
        // In the browser, in its own storage (there is no settings folder).
        #[cfg(target_arch = "wasm32")]
        return web_storage()
            .and_then(|s| s.get_item(WEB_KEY).ok().flatten())
            .map(|t| Prefs::from_json(&t))
            .unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        file()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .map(|t| Prefs::from_json(&t))
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if cfg!(test) {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(s) = web_storage() {
            let _ = s.set_item(WEB_KEY, &self.to_json());
            return;
        }
        if let Some(f) = file() {
            if let Some(dir) = f.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let tmp = f.with_extension("json.tmp");
            if std::fs::write(&tmp, self.to_json()).is_ok() {
                let _ = std::fs::rename(&tmp, &f);
            }
        }
    }
}

/// The browser's storage for the preferences (`docs/IPAD.md`).
#[cfg(target_arch = "wasm32")]
const WEB_KEY: &str = "archisim-preferencias";

#[cfg(target_arch = "wasm32")]
fn web_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip() {
        let p = Prefs {
            text_size: TextSize::Larger,
            dark: true,
            keys_autocad: false,
            keys_revit: false,
            units: crate::units::LengthUnit::Centimetre,
            missions_done: vec!["muro".into(), "plano".into()],
            welcomed: true,
            recent: vec!["/proyectos/casa.archisim".into()],
            price_bank: Some("/bancos/bcca.bc3".into()),
            quality_3d: Some(crate::view3d::look::Quality::Pretty),
            textures_3d: Some("ligeras".into()),
            nav: Navigation {
                walk: 2,
                turn: 9,
                wheel: 3,
                pivot_under_cursor: false,
                keep_near: false,
                invert: true,
            },
            relief_3d: false,
            water_3d: false,
            draw_aside: true,
            ribbon_compact: true,
            floating_panels: false,
            interface_classic: true,
            inspector_pinned: true,
            check_updates: false,
            skipped_version: Some("0.81.0".into()),
            finger_draws: Some(true),
            touch_size: Some(true),
            keypad: false,
            touch_layout: true,
            assistant_provider: "openai".into(),
            assistant_model: "llama3".into(),
            assistant_url: "http://localhost:11434/v1/chat/completions".into(),
            assistant_key: "clave".into(),
        };
        assert_eq!(Prefs::from_json(&p.to_json()), p);
        assert!((Navigation::factor(5) - 1.0).abs() < 1e-6);
        assert!(Navigation::factor(1) < 0.4 && Navigation::factor(10) > 3.0);
        // Unknown or broken files give the defaults.
        assert_eq!(Prefs::from_json("no es json"), Prefs::default());
        let partial = Prefs::from_json(r#"{"tamaño_letra": "grande", "otra": 3}"#);
        assert_eq!(partial.text_size, TextSize::Large);
        assert!(partial.keys_autocad);
    }
}
