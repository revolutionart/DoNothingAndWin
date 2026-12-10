use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub background: [u8; 3],
    pub sidebar: [u8; 3],
    pub panel: [u8; 3],
    pub card: [u8; 3],
    pub border: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub subtle: [u8; 3],
    pub accent: [u8; 3],
    pub accent_hover: [u8; 3],
    pub selection: [u8; 3],
    pub success: [u8; 3],
    pub warning: [u8; 3],
    #[serde(default = "danger")]
    pub danger: [u8; 3],
    #[serde(default = "danger_hover")]
    pub danger_hover: [u8; 3],
    #[serde(default = "launch_background")]
    pub launch_background: [u8; 3],
    #[serde(default = "launch_hover")]
    pub launch_hover: [u8; 3],
    #[serde(default = "launch_foreground")]
    pub launch_foreground: [u8; 3],
    pub button: [u8; 3],
    pub on_accent: [u8; 3],
    pub logo: [u8; 3],
    pub dark: bool,
    /// Fill of borderless page cards. Without it, they use the card color.
    #[serde(default)]
    pub tile: Option<[u8; 3]>,
    /// Fill of borderless text fields. Without it, they use the button color.
    #[serde(default)]
    pub field: Option<[u8; 3]>,
    /// Colors for dialogs. Without them, dialogs use the page colors.
    #[serde(default)]
    pub dialog: Option<DialogColors>,
    /// Set on the theme returned by `dialog_theme`.
    #[serde(skip)]
    in_dialog: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct DialogColors {
    pub panel: [u8; 3],
    pub outline: [u8; 3],
    pub card: [u8; 3],
    pub card_border: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub disabled: [u8; 3],
    pub danger: [u8; 3],
    pub danger_hover: [u8; 3],
}
pub fn color(v: [u8; 3]) -> Color32 {
    Color32::from_rgb(v[0], v[1], v[2])
}
fn mix(v: [u8; 3], target: f32, amount: f32) -> [u8; 3] {
    v.map(|c| (f32::from(c) + (target - f32::from(c)) * amount).round() as u8)
}
fn luma(v: [u8; 3]) -> f32 {
    0.299 * f32::from(v[0]) + 0.587 * f32::from(v[1]) + 0.114 * f32::from(v[2])
}
/// Fill of a hovered button: a lighter version of its default fill.
/// Near-white fills cannot get lighter, so they take a slight tint instead.
pub fn hover_fill(fill: [u8; 3]) -> [u8; 3] {
    match luma(fill) {
        l if l > 242. => mix(fill, 0., 0.05),
        l if l > 200. => mix(fill, 255., 0.5),
        _ => mix(fill, 255., 0.14),
    }
}
/// Fill of a hovered card: a little brighter, and less so than a button. Near-white cards take a
/// slight tint instead.
pub fn card_hover_fill(fill: [u8; 3]) -> [u8; 3] {
    if luma(fill) > 242. {
        mix(fill, 0., 0.03)
    } else {
        mix(fill, 255., 0.05)
    }
}
/// Fill of a pressed button: a darker version of its default fill.
pub fn pressed_fill(fill: [u8; 3]) -> [u8; 3] {
    mix(fill, 0., if luma(fill) > 200. { 0.14 } else { 0.25 })
}
/// Default, hover and pressed fills for egui buttons. Text colors never change.
pub fn set_button_fill(widgets: &mut eframe::egui::style::Widgets, fill: [u8; 3]) {
    for (widget, fill) in [
        (&mut widgets.inactive, fill),
        (&mut widgets.hovered, hover_fill(fill)),
        (&mut widgets.active, pressed_fill(fill)),
        (&mut widgets.open, pressed_fill(fill)),
    ] {
        widget.bg_fill = color(fill);
        widget.weak_bg_fill = color(fill);
    }
}
impl Theme {
    pub fn dialog_theme(&self) -> Self {
        let mut theme = self.clone();
        if let Some(d) = &self.dialog {
            theme.in_dialog = true;
            theme.background = d.panel;
            theme.sidebar = d.panel;
            theme.panel = d.panel;
            theme.card = d.card;
            theme.border = d.card_border;
            theme.text = d.text;
            theme.logo = d.text;
            theme.muted = d.muted;
            theme.subtle = d.muted;
            theme.button = d.disabled;
            theme.danger = d.danger;
            theme.danger_hover = d.danger_hover;
        }
        theme
    }
    /// The dialog palette, when this theme is drawing a dialog that has one.
    pub fn dialog_colors(&self) -> Option<&DialogColors> {
        self.dialog.as_ref().filter(|_| self.in_dialog)
    }
    pub fn tile(&self) -> [u8; 3] {
        self.dialog_colors()
            .map_or(self.tile.unwrap_or(self.card), |d| d.card)
    }
    pub fn field(&self) -> [u8; 3] {
        self.dialog_colors()
            .map_or(self.field.unwrap_or(self.button), |d| d.card)
    }
    /// Solid gray of every button that is not a primary, update or danger action.
    pub fn control(&self) -> [u8; 3] {
        self.dialog_colors().map_or(self.button, |d| d.outline)
    }
    /// Edges of dialogs, secondary buttons and separators.
    pub fn outline(&self) -> [u8; 3] {
        self.dialog_colors().map_or(self.border, |d| d.outline)
    }
    /// Label color of a disabled primary button.
    pub fn disabled_text(&self) -> [u8; 3] {
        self.dialog_colors().map_or(self.muted, |d| d.muted)
    }
    pub fn apply(&self, ctx: &eframe::egui::Context) {
        // The app has an explicit appearance preference; OS theme events must not
        // switch native egui controls while our painted surfaces keep this theme.
        ctx.set_theme(if self.dark {
            eframe::egui::Theme::Dark
        } else {
            eframe::egui::Theme::Light
        });
        ctx.set_visuals(self.visuals());
        ctx.style_mut(|style| {
            style.interaction.tooltip_delay = 0.;
            style.interaction.show_tooltips_only_when_still = false;
        });
    }
    pub fn dark() -> Self {
        serde_json::from_str(include_str!("../themes/dark.json")).expect("bundled dark theme")
    }
    pub fn light() -> Self {
        serde_json::from_str(include_str!("../themes/light.json")).expect("bundled light theme")
    }
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }
    pub fn visuals(&self) -> eframe::egui::Visuals {
        let mut v = if self.dark {
            eframe::egui::Visuals::dark()
        } else {
            eframe::egui::Visuals::light()
        };
        v.override_text_color = None;
        v.interact_cursor = Some(eframe::egui::CursorIcon::PointingHand);
        v.widgets.noninteractive.fg_stroke.color = color(self.text);
        v.panel_fill = color(self.panel);
        v.window_fill = color(self.panel);
        v.extreme_bg_color = color(self.card);
        v.text_edit_bg_color = Some(color(self.field()));
        v.selection.bg_fill = color(self.accent);
        v.selection.stroke.color = color(self.on_accent);
        if self.dialog_colors().is_some() {
            v.widgets.noninteractive.bg_stroke.color = color(self.outline());
            v.window_stroke.color = color(self.outline());
        }
        set_button_fill(&mut v.widgets, self.control());
        for widget in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            widget.bg_stroke = eframe::egui::Stroke::NONE;
            widget.fg_stroke.color = color(self.text);
            widget.corner_radius = eframe::egui::CornerRadius::same(5);
            widget.expansion = 0.;
        }
        v
    }
}

fn launch_background() -> [u8; 3] {
    [234, 189, 93]
}
fn launch_hover() -> [u8; 3] {
    [242, 187, 19]
}
fn launch_foreground() -> [u8; 3] {
    [0, 0, 0]
}

fn danger() -> [u8; 3] {
    [235, 85, 85]
}
fn danger_hover() -> [u8; 3] {
    [242, 120, 120]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_fills_lighten_on_hover_and_darken_when_pressed() {
        for theme in [Theme::dark(), Theme::light()] {
            let dialog = theme.dialog_theme();
            for fill in [
                theme.accent,
                theme.danger,
                theme.warning,
                theme.launch_background,
                theme.button,
                dialog.danger,
                dialog.outline(),
            ] {
                assert!(luma(hover_fill(fill)) > luma(fill) + 5., "{fill:?}");
                assert!(luma(pressed_fill(fill)) < luma(fill) - 5., "{fill:?}");
            }
            assert!(luma(theme.accent_hover) > luma(theme.accent));
            assert!(luma(theme.launch_hover) > luma(theme.launch_background));
            assert!(luma(dialog.danger_hover) > luma(dialog.danger));
            let widgets = theme.visuals().widgets;
            for widget in [widgets.hovered, widgets.active, widgets.open] {
                assert_eq!(widget.fg_stroke.color, widgets.inactive.fg_stroke.color);
                assert_ne!(widget.weak_bg_fill, widgets.inactive.weak_bg_fill);
            }
        }
        let white = [255, 255, 255];
        assert!(luma(hover_fill(white)) < luma(white));
        assert!(luma(pressed_fill(white)) < luma(hover_fill(white)));
    }

    #[test]
    fn dialog_palette_leaves_page_and_light_colors_alone() {
        let page = Theme::dark();
        let dialog = page.dialog_theme();
        assert_eq!(dialog.panel, [32, 32, 36]);
        assert_eq!(dialog.card, [43, 43, 47]);
        assert_eq!(dialog.accent, page.accent);
        assert_eq!(dialog.on_accent, page.on_accent);
        assert_eq!(dialog.outline(), [65, 65, 69]);
        assert_eq!(page.outline(), page.border);
        let light = Theme::light();
        let unchanged = light.dialog_theme();
        assert!(unchanged.dialog_colors().is_none());
        assert_eq!(unchanged.panel, light.panel);
        assert_eq!(unchanged.outline(), light.border);
    }
}
