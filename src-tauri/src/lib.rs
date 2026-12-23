//! The state lives here; the page in `dist/` sends each change as a
//! `Message` and paints the `View` it gets back.

mod model;
mod styles;
mod toolkit;

use model::{
    button_style, css_color, scene_base, scene_shape, App, Backdrop, ButtonStyle, Material,
    Message, Param, HUES, MATERIALS, SLIDERS,
};
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;

#[derive(Serialize)]
struct Slider {
    param: Param,
    label: &'static str,
    min: f32,
    max: f32,
    step: f32,
    value: f32,
}

#[derive(Serialize)]
struct Saved {
    name: String,
    shown: bool,
}

/// Everything the page shows. Styles are CSS declarations.
#[derive(Serialize)]
struct View {
    dark: bool,
    ink: String,
    materials: Vec<(&'static str, &'static [(Material, &'static str)])>,
    selected: Material,
    backdrops: &'static [(Backdrop, &'static str)],
    backdrop: Backdrop,
    scene_base: String,
    scene_shapes: Vec<String>,
    button: String,
    button_primary: String,
    controls: String,
    /// The preview's style, which is also the CSS export.
    css: String,
    json: String,
    preview_button: String,
    preview_button_primary: String,
    chrome: &'static str,
    contrast: String,
    facts: String,
    sliders: Vec<Slider>,
    copied: Option<usize>,
    saved: Vec<Saved>,
    style_name: String,
    name_taken: bool,
    notice: Option<String>,
}

fn button_css(b: ButtonStyle) -> String {
    format!(
        "--fill: {}; --fill-hover: {}; --label: {}; --label-hover: {}; border: {:.1}px solid {}; border-radius: {:.1}px; box-shadow: {:.1}px {:.1}px {:.1}px {};",
        css_color(b.fill),
        css_color(b.fill_hover),
        css_color(b.label),
        css_color(b.label_hover),
        b.border_w,
        css_color(b.border),
        b.radius,
        b.shadow_x,
        b.shadow_y,
        b.shadow_blur,
        css_color(b.shadow),
    )
}

fn view(app: &App) -> View {
    let ink = app.ink();
    let (text, _) = app.panel_text();
    let thin = Material::Thin.style(app.dark);
    let mut style = app.custom;
    View {
        dark: app.dark,
        ink: css_color(ink),
        materials: vec![
            ("Glass", &MATERIALS[..10]),
            ("Other design languages", &MATERIALS[10..17]),
            ("Native desktop", &MATERIALS[17..]),
        ],
        selected: app.selected,
        backdrops: &toolkit::BACKDROPS,
        backdrop: app.backdrop,
        scene_base: css_color(scene_base(app.backdrop, app.dark, app.solid())),
        scene_shapes: HUES
            .iter()
            .map(|&hue| css_color(scene_shape(hue, app.dark)))
            .collect(),
        button: button_css(button_style(thin, ink, false)),
        button_primary: button_css(button_style(thin, ink, true)),
        controls: Material::Thick.style(app.dark).to_css(ink),
        css: app.custom.to_css(text),
        json: app.custom.to_json(text),
        preview_button: button_css(button_style(app.custom, text, false)),
        preview_button_primary: button_css(button_style(app.custom, text, true)),
        chrome: match app.selected {
            Material::MacOs | Material::MacSidebar => "mac",
            Material::Win11 | Material::Acrylic => "windows",
            _ => "none",
        },
        contrast: app.contrast_note(),
        facts: app.facts(),
        sliders: SLIDERS
            .iter()
            .map(|&(param, label, step)| Slider {
                param,
                label,
                min: *param.range().start(),
                max: *param.range().end(),
                step,
                value: *style.param(param),
            })
            .collect(),
        copied: app.copied,
        saved: app
            .library
            .styles
            .iter()
            .map(|style| Saved {
                name: style.name.clone(),
                shown: app.shows(style),
            })
            .collect(),
        style_name: app.style_name.clone(),
        name_taken: app.name_taken(),
        notice: app.library.notice.clone(),
    }
}

/// Applies `message`, if there is one, and returns what to show.
#[tauri::command]
fn update(state: State<'_, Mutex<App>>, message: Option<Message>) -> View {
    let mut app = state.lock().unwrap();
    if let Some(message) = message {
        app.update(message);
    }
    view(&app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(App::open()))
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![update])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The messages `dist/main.js` sends.
    #[test]
    fn the_page_and_the_messages_agree() {
        let mut app = App::new();
        for message in [
            r#"{"type":"toggle_theme"}"#,
            r#"{"type":"select","value":"mac_sidebar"}"#,
            r#"{"type":"backdrop","value":"orbs"}"#,
            r#"{"type":"set","value":["backdrop_blur",12]}"#,
            r#"{"type":"style_name","value":"a"}"#,
            r#"{"type":"copied","value":1}"#,
        ] {
            app.update(serde_json::from_str(message).expect(message));
        }
        let view = serde_json::to_value(view(&app)).unwrap();
        assert_eq!(view["dark"], false);
        assert_eq!(view["selected"], "mac_sidebar");
        assert_eq!(view["backdrop"], "orbs");
        assert_eq!(view["chrome"], "mac");
        assert_eq!(view["copied"], 1);
        assert_eq!(view["sliders"][12]["value"], 12.0);
        assert!(view["css"]
            .as_str()
            .unwrap()
            .contains("blur(12.0px) saturate(160%)"));
        for message in ["reset", "save_style"] {
            serde_json::from_value::<Message>(serde_json::json!({ "type": message })).unwrap();
        }
        for message in ["load_style", "delete_style"] {
            serde_json::from_value::<Message>(serde_json::json!({ "type": message, "value": 0 }))
                .unwrap();
        }
    }
}
