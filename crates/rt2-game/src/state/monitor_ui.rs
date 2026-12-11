//! Screens on the monitor of a framed look (`Frame::Monitor`, the 1980s terminal): the stock,
//! reports and year-end screens, which the original draws on their own art (a notepad over the
//! desk, a book page, a dark panel), are shown on the monitor's glass.
//!
//! The monitor is built first (the office behind, the bezel, the page colour in the glass well);
//! the screen is then built as usual, but in a [`rt2_ui::Inset`] over the glass, so it lays itself
//! out as on a smaller window; then it is restyled as text on a monochrome screen (its art
//! hidden, its pictures in the screen's ink, its buttons as bands of the screen's colour), and
//! the glass's scanlines and curve go on top. What the screen says, and what its buttons do, stay
//! as built.

use std::collections::HashMap;

use rt2_ui::{Align, Anchor, Color, Fill, Fit, Inset, Kind, Layout, NodeId, Rect, Ui};

use super::AppState;
use crate::artwork::MonitorArt;
use crate::looks::{Effect, Frame, Look};

/// The width of the window a screen on the glass lays itself out for: a little smaller than the
/// 1024 x 768 the original's screens were drawn at, so their text stays readable on the glass.
const GLASS_CANVAS_W: f32 = 944.0;
/// The glass in the bezel's layout (the book's page spread), and the margin kept clear inside it
/// for the rounded corners.
const GLASS: (f32, f32, f32, f32) = (152.0, 83.0, 708.0, 538.0);
const GLASS_MARGIN: f32 = 10.0;

impl AppState {
    /// The look and its monitor art when the office screens are shown on a monitor.
    pub(super) fn monitor_look(&self) -> Option<(&'static Look, MonitorArt)> {
        let look = self.office_look()?;
        if look.frame != Frame::Monitor {
            return None;
        }
        Some((look, self.dialog_art.looks.monitor?))
    }

    /// The big logo of company `slot` (`logos`, by the company record's logo index).
    fn company_logo(&self, slot: u32) -> Option<rt2_ui::SpriteId> {
        self.with_info(|i| {
            i.save
                .companies
                .get(slot as usize)
                .and_then(|r| r.data.get(0x2b).copied())
                .map(usize::from)
        })
        .flatten()
        .and_then(|k| self.icons.brand.logos.get(k).copied().flatten())
    }

    /// Builds a screen with `build` on the monitor's glass when the look has a monitor, else as
    /// usual.
    pub(super) fn build_on_monitor(&mut self, ui: &mut Ui, build: impl FnOnce(&mut Self, &mut Ui)) {
        let Some((look, art)) = self.monitor_look() else {
            return build(self, ui);
        };
        let (cw, ch) = ui.logical_size();
        let s = (cw / 1024.0).min(ch / 768.0);
        let (ox, oy) = ((cw - 1024.0 * s) / 2.0, (ch - 768.0 * s) / 2.0);
        // The whole window takes the mouse: nothing under the monitor can be clicked.
        ui.add_root(
            Kind::Panel {
                fill: Fill::Solid(Color(0, 0, 0, 0)),
            },
            Layout::fill(),
        );
        self.office_backdrop(ui, s);
        let (gx, gy, gw, gh) = GLASS;
        let bezel = ui.add_root(
            Kind::Panel { fill: Fill::None },
            Layout::at(Anchor::Center, 1024.0 * s, 768.0 * s),
        );
        ui.add(
            bezel,
            Kind::Image {
                sprite: art.plate,
                fit: Fit::Stretch,
            },
            Layout::at(Anchor::TopLeft, 1024.0 * s, 728.0 * s),
        );
        // The player's company logo on the bezel's sticker, as on the company book (centre 218,
        // 676.5 in the bezel's layout, the book's 92 x 67 logo at two thirds).
        if let Some(logo) = self.company_logo(self.book_company(0)) {
            let (w, h) = (92.0 * 0.66 * s, 67.0 * 0.66 * s);
            ui.add(
                bezel,
                Kind::Image {
                    sprite: logo,
                    fit: Fit::Contain,
                },
                Layout::at(Anchor::TopLeft, w, h).offset(218.0 * s - w / 2.0, 676.5 * s - h / 2.0),
            );
        }
        let glass = Layout::at(Anchor::TopLeft, gw * s, gh * s).offset(gx * s, gy * s);
        ui.add(
            bezel,
            Kind::Panel {
                fill: Fill::Overlay(look.page),
            },
            glass,
        );
        let m = GLASS_MARGIN * s;
        let rect = Rect::new(
            ox + gx * s + m,
            oy + gy * s + m,
            gw * s - 2.0 * m,
            gh * s - 2.0 * m,
        );
        let start = ui.node_count();
        ui.begin_inset(Inset {
            rect,
            zoom: rect.w / GLASS_CANVAS_W,
        });
        build(self, ui);
        ui.end_inset();
        restyle_screen(ui, start, look, rect.w * rect.h);
        // The glass over it all: scanlines, then its curve and shine.
        let over = ui.add_root(
            Kind::Panel { fill: Fill::None },
            Layout::at(Anchor::Center, 1024.0 * s, 768.0 * s),
        );
        if look.effect == Effect::Crt
            && let Some(lines) = self.dialog_art.looks.scanline
        {
            ui.add(
                over,
                Kind::Image {
                    sprite: lines,
                    fit: Fit::Tile(100),
                },
                glass,
            );
        }
        ui.add(
            over,
            Kind::Image {
                sprite: art.glass,
                fit: Fit::Stretch,
            },
            glass,
        );
    }
}

/// Saturation of a colour: its widest channel spread (0..255).
fn saturation(c: Color) -> u8 {
    let (hi, lo) = (c.0.max(c.1).max(c.2), c.0.min(c.1).min(c.2));
    hi - lo
}

fn luma(c: Color) -> f32 {
    (0.299 * f32::from(c.0) + 0.587 * f32::from(c.1) + 0.114 * f32::from(c.2)) / 255.0
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2), a.3)
}

/// The shades of the screen's ink that a screen's colours (the reports' series, say) map to, in
/// the order the colours first appear, so lines and their legend keep telling series apart.
fn shades(look: &Look) -> [Color; 4] {
    [
        look.ink,
        mix(look.ink, Color::WHITE, 0.6),
        look.ink_dim,
        mix(look.ink, Color::BLACK, 0.45),
    ]
}

/// Restyles the nodes from `start` (a screen built in an inset of area `area`) as text on the
/// look's monochrome screen.
fn restyle_screen(ui: &mut Ui, start: usize, look: &Look, area: f32) {
    let ids: Vec<NodeId> = ui.ids_from(start).collect();
    // The nodes' sizes decide what is art and what a picture.
    ui.relayout();
    let mut series: HashMap<(u8, u8, u8), Color> = HashMap::new();
    let palette = shades(look);
    let mut series_colour = |c: Color| {
        let n = series.len();
        let s = *series
            .entry((c.0, c.1, c.2))
            .or_insert(palette[n % palette.len()]);
        s.with_alpha(c.3)
    };
    let mut buttons = Vec::new();
    for &id in &ids {
        let root = ui.parent(id).is_none();
        let r = ui.rect(id);
        let big = r.w * r.h >= 0.25 * area;
        // A series' marker or legend swatch is small; a highlight band behind a row is not.
        let swatch = r.w * r.h < 0.004 * area;
        let node = ui.node_mut(id);
        match &mut node.kind {
            // The screen's own backgrounds give way to the glass.
            Kind::Panel {
                fill: Fill::Solid(c),
            } if root => *c = Color(0, 0, 0, 0),
            Kind::Panel { fill } if matches!(fill, Fill::Panel) => *fill = Fill::None,
            Kind::Panel {
                fill: Fill::Solid(c) | Fill::Overlay(c),
            } => {
                *c = if saturation(*c) > 60 && swatch {
                    series_colour(*c)
                } else if big && luma(*c) < 0.3 {
                    Color(0, 0, 0, 0)
                } else {
                    look.ink_dim.with_alpha(c.3.min(0x50))
                }
            }
            Kind::Panel {
                fill: Fill::Diamond(c) | Fill::Segment { color: c, .. },
            } => {
                *c = if saturation(*c) > 60 {
                    series_colour(*c)
                } else {
                    look.ink_dim.with_alpha(c.3)
                }
            }
            Kind::Panel {
                fill: Fill::Frame(c),
            } => *c = look.ink_dim.with_alpha(c.3),
            // Art (the desk, the notepad, the page) goes; pictures show as the screen shows them.
            Kind::Image { .. } if big => node.visible = false,
            Kind::Image { sprite, fit } => {
                node.kind = Kind::MonoImage {
                    sprite: *sprite,
                    fit: *fit,
                    ink: look.ink,
                }
            }
            Kind::Label { font, color, .. } | Kind::Text { font, color, .. } => {
                *color = if saturation(*color) > 60 && luma(*color) < 0.5 {
                    // Coloured print (a disabled or highlighted word) keeps its emphasis as a
                    // dimmer shade.
                    look.ink_dim
                } else {
                    look.ink
                };
                font.face = look.face;
                font.shadow = false;
                font.glow = look.effect == Effect::Crt;
            }
            Kind::Cells { colors, .. } => {
                let lit: Vec<Color> = colors
                    .iter()
                    .map(|&c| mix(look.page, look.ink, luma(c)).with_alpha(c.3))
                    .collect();
                *colors = std::sync::Arc::new(lit);
            }
            Kind::Button { .. } | Kind::Toggle { .. } => buttons.push(id),
            // Art buttons with a caption (the bottom bar's OK) become screen buttons too.
            Kind::Icon { fallback, .. } if !fallback.is_empty() => buttons.push(id),
            Kind::List { font, .. } | Kind::Icon { font, .. } => font.face = look.face,
            _ => {}
        }
    }
    for id in buttons {
        screen_button(ui, id, look);
    }
}

/// A button on the glass: a band of the screen's colour with the caption in ink; the band lit and
/// the caption dark when the button is on (a selected tab). The button becomes a hotspot over it.
fn screen_button(ui: &mut Ui, id: NodeId, look: &Look) {
    let (text, mut font, action, enabled, on) = match &ui.node(id).kind {
        Kind::Button {
            text,
            font,
            action,
            enabled,
            ..
        } => (text.clone(), *font, *action, *enabled, false),
        Kind::Toggle {
            text,
            font,
            action,
            enabled,
            on,
        } => (text.clone(), *font, *action, *enabled, *on),
        Kind::Icon {
            fallback,
            font,
            action,
            on,
            ..
        } => (fallback.clone(), *font, *action, true, *on),
        _ => return,
    };
    let Some(parent) = ui.parent(id) else {
        return;
    };
    let layout = ui.node(id).layout;
    ui.node_mut(id).kind = Kind::Hotspot {
        action,
        on: false,
        enabled,
    };
    ui.add(
        parent,
        Kind::Panel {
            fill: Fill::Overlay(if on {
                look.ink
            } else {
                look.ink_dim.with_alpha(0x48)
            }),
        },
        layout,
    );
    font.face = look.face;
    font.shadow = false;
    font.glow = !on && look.effect == Effect::Crt;
    ui.add(
        parent,
        Kind::Label {
            text,
            font,
            color: match (on, enabled) {
                (true, _) => look.page,
                (false, true) => look.ink,
                (false, false) => look.ink_dim,
            },
            align: Align::Center,
            wrap: false,
        },
        layout,
    );
}
