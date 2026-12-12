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
//!
//! The 1990s PC (`Frame::Desktop`) shows every office screen this way, the company and player
//! books too, whole: the screen lies in a window of our own design on the desktop (a bevelled
//! grey frame, a title bar, its page a sunken white field, its buttons bevelled keys), in
//! colour.

use std::collections::HashMap;

use rt2_ui::{
    Align, Anchor, Color, Face, Fill, Fit, FontStyle, Inset, Kind, Layout, NodeId, Rect, SpriteId,
    Ui,
};

use super::AppState;
use crate::looks::{Effect, Frame, Look};

/// The width of the window a screen on the glass lays itself out for: a little smaller than the
/// 1024 x 768 the original's screens were drawn at, so their text stays readable on the glass.
const GLASS_CANVAS_W: f32 = 944.0;
/// The glass in the bezel's layout (the book's page spread), and the margin kept clear inside it
/// for the rounded corners.
const GLASS: (f32, f32, f32, f32) = (152.0, 83.0, 708.0, 538.0);
const GLASS_MARGIN: f32 = 10.0;
/// The PC's glass (4:3) holds the whole 1024 x 768 screen, a little desktop showing round it.
const PC_GLASS: (f32, f32, f32, f32) = (132.0, 40.0, 760.0, 570.0);
const PC_MARGIN: (f32, f32) = (16.0, 12.0);

/// The PC's desktop, the window's title bar, and the bevels' light, shade and outline.
const DESKTOP: Color = Color::rgb(0x2e, 0x4a, 0x52);
const TITLE_BAR: Color = Color::rgb(0x6b, 0x1f, 0x2a);
const BEVEL_LIGHT: Color = Color::rgb(0xf6, 0xf4, 0xec);
const BEVEL_SHADE: Color = Color::rgb(0x80, 0x7c, 0x72);
const BEVEL_DARK: Color = Color::rgb(0x28, 0x26, 0x22);
/// The title bar's height in the screen's 1024 x 768 layout, inside the window's edge.
const TITLE_H: f32 = 22.0;
const EDGE: f32 = 3.0;
/// The logo's key at the title bar's left (the book's 92 x 67 logo shrunk to the bar).
const TITLE_ICON: (f32, f32) = (28.0, TITLE_H - 2.0);

/// A monitor's art, and where its glass is in the bezel's 1024 x 768 layout.
#[derive(Clone, Copy)]
pub(super) struct Bezel {
    plate: SpriteId,
    backdrop: SpriteId,
    smoke: Option<crate::artwork::Smoke>,
    glass_art: SpriteId,
    glass: (f32, f32, f32, f32),
    /// Kept clear inside the glass (left and right, top and bottom).
    margin: (f32, f32),
    /// The width of the window the screen lays itself out for.
    canvas_w: f32,
    /// The centre of the round sticker the company logo goes on; the PC has none, its colour
    /// screen shows the logo in the window's title bar.
    sticker: Option<(f32, f32)>,
}

impl AppState {
    /// The look and its monitor when the office screens are shown on a monitor.
    pub(super) fn monitor_look(&self) -> Option<(&'static Look, Bezel)> {
        let look = self.office_look()?;
        let art = &self.dialog_art.looks;
        let bezel = match look.frame {
            Frame::None => return None,
            Frame::Monitor => {
                let m = art.monitor?;
                Bezel {
                    plate: m.plate,
                    backdrop: m.backdrop,
                    smoke: m.smoke,
                    glass_art: m.glass,
                    glass: GLASS,
                    margin: (GLASS_MARGIN, GLASS_MARGIN),
                    canvas_w: GLASS_CANVAS_W,
                    sticker: Some((218.0, 676.5)),
                }
            }
            Frame::Desktop => {
                let m = art.pc?;
                Bezel {
                    plate: m.plate,
                    backdrop: m.backdrop,
                    smoke: m.smoke,
                    glass_art: m.glass,
                    glass: PC_GLASS,
                    margin: PC_MARGIN,
                    canvas_w: 1024.0,
                    sticker: None,
                }
            }
        };
        Some((look, bezel))
    }

    /// Whether the books go on the monitor's glass whole (the PC), not into the bezel.
    pub(super) fn books_on_glass(&self) -> bool {
        self.monitor_look()
            .is_some_and(|(l, _)| l.frame == Frame::Desktop)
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
        let pc = look.frame == Frame::Desktop;
        // The whole window takes the mouse: nothing under the monitor can be clicked.
        ui.add_root(
            Kind::Panel {
                fill: Fill::Solid(Color(0, 0, 0, 0)),
            },
            Layout::fill(),
        );
        // The terminal is seen from a step back, the PC as it is.
        let view = !pc && self.begin_monitor_view(ui);
        let (cw, ch) = ui.logical_size();
        let s = (cw / 1024.0).min(ch / 768.0);
        let (ox, oy) = ((cw - 1024.0 * s) / 2.0, (ch - 768.0 * s) / 2.0);
        self.office_room(ui, art.backdrop, art.smoke, s);
        let (gx, gy, gw, gh) = art.glass;
        let bezel = ui.add_root(
            Kind::Panel { fill: Fill::None },
            Layout::at(Anchor::Center, 1024.0 * s, 768.0 * s),
        );
        let (px, py, pw, ph) = if pc {
            (0.0, 0.0, 1024.0, 728.0)
        } else {
            super::looks_ui::MONITOR_PLATE
        };
        ui.add(
            bezel,
            Kind::Image {
                sprite: art.plate,
                fit: Fit::Stretch,
            },
            Layout::at(Anchor::TopLeft, pw * s, ph * s).offset(px * s, py * s),
        );
        // The player's company logo on the bezel's sticker, as on the company book (the book's
        // 92 x 67 logo at two thirds).
        let logo = self.company_logo(self.book_company(0));
        if let (Some(logo), Some((sx, sy))) = (logo, art.sticker) {
            let (w, h) = (92.0 * 0.66 * s, 67.0 * 0.66 * s);
            ui.add(
                bezel,
                Kind::Image {
                    sprite: logo,
                    fit: Fit::Contain,
                },
                Layout::at(Anchor::TopLeft, w, h).offset(sx * s - w / 2.0, sy * s - h / 2.0),
            );
        }
        let glass = Layout::at(Anchor::TopLeft, gw * s, gh * s).offset(gx * s, gy * s);
        ui.add(
            bezel,
            Kind::Panel {
                fill: Fill::Overlay(if pc { DESKTOP } else { look.page }),
            },
            glass,
        );
        let (mx, my) = (art.margin.0 * s, art.margin.1 * s);
        let rect = Rect::new(
            ox + gx * s + mx,
            oy + gy * s + my,
            gw * s - 2.0 * mx,
            gh * s - 2.0 * my,
        );
        let zoom = rect.w / art.canvas_w;
        ui.begin_inset(Inset { rect, zoom });
        let window = pc.then(|| window(ui, look));
        let start = ui.node_count();
        self.on_glass = true;
        build(self, ui);
        self.on_glass = false;
        if let Some(title) = window {
            let titled = restyle_window(ui, start, look, rect, zoom);
            // The company's logo in colour at the title bar's left, on a small raised key like
            // a window's menu box.
            if let Some(logo) = logo {
                let (w, h) = TITLE_ICON;
                let key = ui.add(
                    title,
                    Kind::Panel {
                        fill: Fill::Overlay(look.surround),
                    },
                    Layout::at(Anchor::TopLeft, w, h).offset(2.0, 1.0),
                );
                bevel(ui, key, w, h, false);
                ui.add(
                    key,
                    Kind::Image {
                        sprite: logo,
                        fit: Fit::Contain,
                    },
                    Layout::at(Anchor::TopLeft, w - 4.0, h - 4.0).offset(2.0, 2.0),
                );
            }
            // A screen with no title of its own above its page gets the company's name.
            let slot = self.book_company(0);
            let name = self.with_info(|i| i.company_name(slot)).unwrap_or_default();
            if !titled && !name.is_empty() {
                ui.add(
                    title,
                    Kind::Label {
                        text: name,
                        font: title_font(look),
                        color: look.frame_text,
                        align: Align::Left,
                        wrap: false,
                    },
                    Layout::fill().offset(TITLE_ICON.0 + 10.0, 0.0),
                );
            }
        }
        ui.end_inset();
        if !pc {
            // The nodes' rectangles are on the window, the step back's zoom in them.
            let z = if view {
                super::looks_ui::MONITOR_VIEW
            } else {
                1.0
            };
            restyle_screen(ui, start, look, rect.w * rect.h * z * z);
        }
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
                sprite: art.glass_art,
                fit: Fit::Stretch,
            },
            glass,
        );
        if view {
            ui.end_inset();
        }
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

/// Our window under a screen on the PC's glass, filling the screen's layout: a raised grey frame
/// with a title bar. Returns the title bar.
fn window(ui: &mut Ui, look: &Look) -> NodeId {
    let (w, h) = ui.logical_size();
    let win = ui.add_root(
        Kind::Panel {
            fill: Fill::Solid(look.surround),
        },
        Layout::fill(),
    );
    bevel(ui, win, w, h, false);
    let inner = EDGE + 1.0;
    ui.add(
        win,
        Kind::Panel {
            fill: Fill::Overlay(TITLE_BAR),
        },
        Layout::at(Anchor::TopLeft, w - 2.0 * inner, TITLE_H).offset(inner, inner),
    )
}

/// The face for print of `size` in the window: the look's dot-matrix face, but a plain sans for
/// the smallest print (the books' tables), where the dot face's figures run together (8 and 3).
fn small_print(look: &Look, size: f32) -> Face {
    if size < 11.0 { Face::Gothic } else { look.face }
}

fn title_font(look: &Look) -> FontStyle {
    let mut f = FontStyle::new(look.face, TITLE_H * 0.7);
    f.weight = 700;
    f
}

/// A bevelled edge round `parent` (`w` x `h` in the screen's layout): a dark outline, inside it a
/// light top and left and a shaded bottom and right, or the other way round when `sunken`.
fn bevel(ui: &mut Ui, parent: NodeId, w: f32, h: f32, sunken: bool) {
    let (lit, shade) = if sunken {
        (BEVEL_SHADE, BEVEL_LIGHT)
    } else {
        (BEVEL_LIGHT, BEVEL_SHADE)
    };
    let lines = [
        (BEVEL_DARK, 0.0, 0.0, w, 1.0),
        (BEVEL_DARK, 0.0, h - 1.0, w, 1.0),
        (BEVEL_DARK, 0.0, 0.0, 1.0, h),
        (BEVEL_DARK, w - 1.0, 0.0, 1.0, h),
        (lit, 1.0, 1.0, w - 2.0, 2.0),
        (lit, 1.0, 1.0, 2.0, h - 2.0),
        (shade, 1.0, h - 3.0, w - 2.0, 2.0),
        (shade, w - 3.0, 1.0, 2.0, h - 2.0),
    ];
    for (c, x, y, lw, lh) in lines {
        ui.add(
            parent,
            Kind::Panel {
                fill: Fill::Overlay(c),
            },
            Layout::at(Anchor::TopLeft, lw.max(0.0), lh.max(0.0)).offset(x, y),
        );
    }
}

/// Restyles the nodes from `start` (a screen built in an inset over `rect`, at `zoom`) as a
/// window's contents on the PC: the screen's backgrounds give way to the window, its page becomes
/// a sunken white field, its text the look's face and ink (colours kept: a colour screen), its
/// buttons bevelled keys. Text the screen put in the title bar's place, light on the original's
/// dark desk, is the window's title; returns whether there was any.
fn restyle_window(ui: &mut Ui, start: usize, look: &Look, rect: Rect, zoom: f32) -> bool {
    let ids: Vec<NodeId> = ui.ids_from(start).collect();
    ui.relayout();
    let area = rect.w * rect.h;
    let band_top = rect.y + (EDGE + 1.0) * zoom;
    let band_bottom = band_top + (TITLE_H + 2.0) * zoom;
    let (mut buttons, mut pages, mut strips, mut titles, mut fields) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for &id in &ids {
        let root = ui.parent(id).is_none();
        let r = ui.rect(id);
        let share = r.w * r.h / area;
        let node = ui.node_mut(id);
        match &mut node.kind {
            Kind::Panel {
                fill: Fill::Solid(c),
            } if root => *c = Color(0, 0, 0, 0),
            Kind::Panel { fill } if matches!(fill, Fill::Panel) => *fill = Fill::None,
            Kind::Panel {
                fill: Fill::Solid(c) | Fill::Overlay(c),
            } if share >= 0.25 && luma(*c) < 0.3 => *c = Color(0, 0, 0, 0),
            // A dark box the screen draws on (the reports' chart) becomes a white field too.
            Kind::Panel {
                fill: Fill::Solid(c) | Fill::Overlay(c),
            } if share >= 0.06 && luma(*c) < 0.3 && c.3 >= 0xc0 => {
                *c = look.page;
                fields.push(id);
            }
            // The desk goes; the page (a book spread, a notepad) becomes the window's field.
            Kind::Image { .. } if share >= 0.8 => node.visible = false,
            Kind::Image { .. } if share >= 0.2 => pages.push(id),
            // The bottom bar's art (a long, low strip at the foot of the screen) becomes the
            // window's status bar.
            Kind::Image { .. }
                if r.w >= 0.2 * rect.w
                    && r.h <= 0.07 * rect.h
                    && r.y + r.h >= rect.y + 0.9 * rect.h =>
            {
                strips.push(id)
            }
            Kind::Label { font, color, .. } | Kind::Text { font, color, .. } => {
                if luma(*color) > 0.6 {
                    // Light print near the top, on the original's desk above the page (the
                    // company, its chairman), is the screen's title.
                    if r.y < rect.y + 70.0 * zoom {
                        *color = look.frame_text;
                        font.size = TITLE_H * 0.7;
                        font.weight = 700;
                        titles.push(id);
                    } else {
                        *color = look.ink;
                    }
                } else if saturation(*color) <= 60 {
                    *color = look.ink;
                }
                font.face = small_print(look, font.size);
                font.shadow = false;
                font.glow = false;
            }
            Kind::Button { .. } | Kind::Toggle { .. } => buttons.push(id),
            Kind::Icon { fallback, .. } if !fallback.is_empty() => buttons.push(id),
            Kind::List { font, .. } => font.face = small_print(look, font.size),
            Kind::Icon { font, .. } => font.face = look.face,
            // A chart's cells: its dark ground and grey grid turn light (a grid line stays a
            // shade darker than the ground); its series keep their colours.
            Kind::Cells { colors, .. } => {
                let lit: Vec<Color> = colors
                    .iter()
                    .map(|&c| {
                        if saturation(c) > 40 {
                            c
                        } else {
                            mix(look.page, look.ink, luma(c) * 0.8).with_alpha(c.3)
                        }
                    })
                    .collect();
                *colors = std::sync::Arc::new(lit);
                fields.push(id);
            }
            _ => {}
        }
    }
    for id in pages {
        let r = ui.rect(id);
        ui.node_mut(id).kind = Kind::Panel {
            fill: Fill::Overlay(look.page),
        };
        bevel(ui, id, r.w / zoom, r.h / zoom, true);
    }
    for id in fields {
        let r = ui.rect(id);
        bevel(ui, id, r.w / zoom, r.h / zoom, true);
    }
    for id in strips {
        let r = ui.rect(id);
        ui.node_mut(id).kind = Kind::Panel {
            fill: Fill::Overlay(look.surround),
        };
        bevel(ui, id, r.w / zoom, r.h / zoom, true);
    }
    // The title moves up into the title bar, keeping its place across.
    let titled = !titles.is_empty();
    for id in titles {
        let r = ui.rect(id);
        let l = &mut ui.node_mut(id).layout;
        if matches!(l.anchor, Anchor::TopLeft | Anchor::Top | Anchor::TopRight) {
            l.dy -= (r.y - band_top) / zoom;
            l.h = TITLE_H;
        }
    }
    let _ = band_bottom;
    for id in buttons {
        window_button(ui, id, look, zoom);
    }
    titled
}

/// A button in the PC's window: a bevelled grey key with its caption, pressed in when on (a
/// selected tab) and its caption greyed when it does nothing now. The button becomes a hotspot
/// under them.
fn window_button(ui: &mut Ui, id: NodeId, look: &Look, zoom: f32) {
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
    let r = ui.rect(id);
    let (w, h) = (r.w / zoom, r.h / zoom);
    ui.node_mut(id).kind = Kind::Hotspot {
        action,
        on: false,
        enabled,
    };
    ui.add(
        id,
        Kind::Panel {
            fill: Fill::Overlay(if on {
                mix(look.surround, BEVEL_SHADE, 0.3)
            } else {
                look.surround
            }),
        },
        Layout::fill(),
    );
    bevel(ui, id, w, h, on);
    font.face = look.face;
    font.shadow = false;
    font.glow = false;
    // Pressed in, the caption moves down and right with the key.
    let shift = if on { 1.0 } else { 0.0 };
    ui.add(
        id,
        Kind::Label {
            text,
            font,
            color: if enabled { look.ink } else { BEVEL_SHADE },
            align: Align::Center,
            wrap: false,
        },
        Layout::at(Anchor::TopLeft, w, h).offset(shift, shift),
    );
}
