//! Restyling an office screen with one of our own looks (`crate::looks`).
//!
//! The screen is built as usual with the original art; then every node it added is restyled:
//! the desk and page art become the look's surround and page, text takes the look's face and
//! colours, and the look's effect is laid over each page. Positions and texts stay as built, so a
//! look can never change what a screen says or where it says it.
//!
//! A look with a frame (`Frame::Monitor`) also swaps the desk for its own art: the bezel plate
//! behind the page, push-button plates under the book's buttons (the buttons themselves become
//! hotspots with a printed label over the plate), the title moved onto the glass as the screen's
//! header line, and the curved glass over the page. The buttons stay where the screen put them; the company logo moves to
//! the bezel's bottom left, under the glass, onto the round white sticker the plate has there.

use std::collections::HashMap;

use rt2_ui::{Align, Anchor, Color, Fill, Fit, Inset, Kind, Layout, NodeId, Rect, SpriteId, Ui};

use super::AppState;
use crate::artwork::{MonitorArt, SMOKE_FRAMES, Smoke};
use crate::looks::{self, Effect, Frame, Look};

/// Print on the bezel's push buttons, and greyed for a button that does nothing now.
const PRINT: Color = Color::rgb(0x1c, 0x17, 0x10);
const PRINT_OFF: Color = Color::rgb(0x6a, 0x60, 0x52);
/// Space Mono's advance, in ems.
const MONO_ADVANCE: f32 = 0.612;
/// The terminal's office screens are seen from a step back, the whole 1024 x 768 layout at this
/// size with its bottom bar on the window's bottom, so the monitor's top and sides show with the
/// room round them (user, 2026-12-11). Not smaller: the backdrop, 120 layout pixels taller than
/// the layout at the top, must still reach the window's top.
pub(super) const MONITOR_VIEW: f32 = 0.87;
/// Where the terminal's plate goes in the layout: the whole bezel, past the 1024 x 728 desk area.
pub(super) const MONITOR_PLATE: (f32, f32, f32, f32) = (-64.0, -96.0, 1152.0, 864.0);

/// What a piece of the original's art is, for the looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// Everything around the book: desk, wall.
    Surround,
    /// A page the text sits on.
    Page,
}

/// Light text sat on the original's dark desk; dark text on its paper.
fn is_light(c: Color) -> bool {
    (u32::from(c.0) * 299 + u32::from(c.1) * 587 + u32::from(c.2) * 114) / 1000 > 140
}

impl AppState {
    /// The look of the office screens now, or `None` for the original art.
    pub(super) fn office_look(&self) -> Option<&'static Look> {
        let (year, _) = self.date_ym();
        looks::office_look(&looks::OFFICE, &self.config.art, year)
    }

    /// With the terminal's monitor, opens the step-back view an office screen is built in (an
    /// inset showing the whole layout at [`MONITOR_VIEW`]) and says so; `Ui::end_inset` closes it.
    pub(super) fn begin_monitor_view(&self, ui: &mut Ui) -> bool {
        let framed = self
            .office_look()
            .is_some_and(|l| l.frame == Frame::Monitor)
            && self.dialog_art.looks.monitor.is_some();
        if framed {
            let (cw, ch) = ui.logical_size();
            let s = (cw / 1024.0).min(ch / 768.0);
            let z = MONITOR_VIEW;
            let (w, h) = (1024.0 * s * z, 768.0 * s * z);
            // The bar on the window's bottom; in a window taller than 4:3, lower only as far as
            // keeps the backdrop's top on the window's.
            let y = (ch - h).min(120.0 * s * z);
            ui.begin_inset(Inset {
                rect: Rect::new((cw - w) / 2.0, y, w, h),
                zoom: z,
            });
        }
        framed
    }

    /// Before a book is built at layout scale `s`: with a framed look, the room around the frame,
    /// as its own root under the book's, for what a wide window shows beside the book.
    pub(super) fn office_backdrop(&self, ui: &mut Ui, s: f32) {
        if !self.on_glass
            && let Some(look) = self.office_look()
            && look.frame == Frame::Monitor
            && let Some(m) = self.dialog_art.looks.monitor
        {
            self.office_room(ui, m.backdrop, m.smoke, s);
        }
    }

    /// The office around a monitor (`backdrop`, 1792 x 1008 at layout scale `s`, centred on the
    /// window), with its smoke on the frame of the moment; `smoke_tick` plays it on.
    pub(super) fn office_room(
        &self,
        ui: &mut Ui,
        backdrop: SpriteId,
        smoke: Option<Smoke>,
        s: f32,
    ) {
        let room = ui.add_root(
            Kind::Image {
                sprite: backdrop,
                fit: Fit::Stretch,
            },
            Layout::at(Anchor::Center, 1792.0 * s, 1008.0 * s),
        );
        if let Some(smoke) = smoke {
            let (x, y, w, h) = smoke.rect;
            let id = ui.add(
                room,
                Kind::Image {
                    sprite: smoke.frames[self.smoke_frame(&smoke)],
                    fit: Fit::Stretch,
                },
                Layout::at(Anchor::TopLeft, w * s, h * s).offset(x * s, y * s),
            );
            self.smoke_node.set(Some((id, smoke)));
        }
    }

    /// The frame of `smoke`'s loop now, by the wall clock.
    fn smoke_frame(&self, smoke: &Smoke) -> usize {
        (self.clock_ms as f64 * f64::from(smoke.fps) / 1000.0) as usize % SMOKE_FRAMES
    }

    /// Moves the office smoke on screen, if any, to the frame of the moment.
    pub(super) fn smoke_tick(&mut self) {
        if let Some((id, smoke)) = self.smoke_node.get() {
            let frame = smoke.frames[self.smoke_frame(&smoke)];
            self.ui.set_sprite(id, frame);
        }
    }

    /// Whether a book in a framed look (the monitor) is on screen now: its buttons click like
    /// keys.
    pub(super) fn monitor_on_screen(&self) -> bool {
        use super::info_ui::InfoScreen as S;
        let book = &self.dialog_art.book;
        let shown = match self.info_screen() {
            Some(
                S::Finance(_) | S::Overview(_) | S::Income(_) | S::Balance(_) | S::Territories(..),
            ) => book.compndtl_bg.is_some(),
            Some(S::PlayerDetail(_)) => book.playrdtl_bg.is_some(),
            _ => false,
        };
        shown
            && self.dialog_art.looks.monitor.is_some()
            && self
                .office_look()
                .is_some_and(|l| l.frame == Frame::Monitor)
    }

    fn office_roles(&self) -> HashMap<SpriteId, Role> {
        let book = &self.dialog_art.book;
        let mut roles = HashMap::new();
        for s in [book.compndtl_bg, book.playrdtl_bg].into_iter().flatten() {
            roles.insert(s, Role::Surround);
        }
        for s in book.compndtl_spreads.into_iter().flatten() {
            roles.insert(s, Role::Page);
        }
        roles
    }

    /// Restyles the nodes added since there were `start` of them with `look`.
    pub(super) fn restyle_office(&self, ui: &mut Ui, start: usize, look: &Look) {
        let roles = self.office_roles();
        let monitor = match look.frame {
            Frame::Monitor => self.dialog_art.looks.monitor,
            Frame::None => None,
            // The PC shows the whole screen on its glass, restyled there (`monitor_ui`).
            Frame::Desktop => return,
        };
        let ids: Vec<NodeId> = ui.ids_from(start).collect();
        // The book draws each of its buttons as a plate (a solid panel) with the button over it,
        // the same size: with a frame, those pairs become our push buttons.
        let mut faces = Vec::new();
        if monitor.is_some() {
            for pair in ids.windows(2) {
                let (plate, button) = (ui.node(pair[0]), ui.node(pair[1]));
                if ui.parent(pair[0]).is_some()
                    && matches!(
                        plate.kind,
                        Kind::Panel {
                            fill: Fill::Solid(_)
                        }
                    )
                    && matches!(button.kind, Kind::Button { .. } | Kind::Toggle { .. })
                    && plate.layout == button.layout
                {
                    faces.push((pair[0], pair[1]));
                }
            }
        }
        let mut pages = Vec::new();
        let mut desk_labels = Vec::new();
        let mut pictures = Vec::new();
        for &id in &ids {
            if faces.iter().any(|&(p, b)| p == id || b == id) {
                continue;
            }
            let root = ui.parent(id).is_none();
            let node = ui.node_mut(id);
            if matches!(&node.kind, Kind::Label { color, .. } if is_light(*color)) {
                desk_labels.push(id);
            }
            match &mut node.kind {
                Kind::Image { sprite, .. } => match roles.get(sprite) {
                    Some(Role::Surround) if let Some(m) = monitor => {
                        node.kind = Kind::Image {
                            sprite: m.plate,
                            fit: Fit::Stretch,
                        };
                        // The desk is the layout's width; the plate reaches past it.
                        let l = node.layout;
                        let k = l.w / 1024.0;
                        let (px, py, pw, ph) = MONITOR_PLATE;
                        node.layout = Layout {
                            dx: l.dx + px * k,
                            dy: l.dy + py * k,
                            w: pw * k,
                            h: ph * k,
                            ..l
                        };
                    }
                    // Overlay fills are solid at full alpha and, like the images they replace,
                    // leave the mouse to the hotspots over them.
                    Some(Role::Surround) => {
                        node.kind = Kind::Panel {
                            fill: Fill::Overlay(look.surround),
                        }
                    }
                    None => pictures.push(id),
                    Some(Role::Page) => {
                        node.kind = Kind::Panel {
                            fill: Fill::Overlay(look.page),
                        };
                        pages.push(id);
                    }
                },
                Kind::Panel {
                    fill: Fill::Solid(c),
                } if root => {
                    // With a frame the room shows round the bezel's edges instead.
                    *c = if monitor.is_some() {
                        Color(0, 0, 0, 0)
                    } else {
                        look.surround
                    }
                }
                // Bands and boxes drawn on the page (the totals' highlight): the look's dim ink,
                // as see-through as the original's.
                Kind::Panel {
                    fill: Fill::Solid(c) | Fill::Overlay(c),
                } => *c = look.ink_dim.with_alpha(c.3.min(0x50)),
                Kind::Label { font, color, .. } | Kind::Text { font, color, .. } => {
                    let light = is_light(*color);
                    *color = if light { look.frame_text } else { look.ink };
                    font.face = look.face;
                    font.shadow = false;
                    // The screen's text glows on a CRT; text printed on the case does not.
                    font.glow = look.effect == Effect::Crt && !light;
                }
                Kind::Button { font, .. }
                | Kind::Toggle { font, .. }
                | Kind::List { font, .. }
                | Kind::Icon { font, .. } => font.face = look.face,
                _ => {}
            }
        }
        if let Some(m) = monitor {
            for &(plate, button) in &faces {
                push_button(ui, &m, plate, button, look);
            }
            // A picture beside the glass, left of it (the company logo), goes on the sticker at
            // the bezel's bottom left, under the glass; one on the glass turns monochrome; the
            // bottom bar's icons, below the glass, are left alone.
            let glass = pages.first().map(|&p| ui.node(p).layout);
            for id in pictures {
                let l = ui.node(id).layout;
                let Some(g) = glass else { break };
                if l.dx + l.w <= g.dx + 1.0 && l.dy >= g.dy && l.dy + l.h <= g.dy + g.h {
                    // The glass is 708 layout pixels wide: its scale places the sticker's centre
                    // at (218, 676.5) in the layout; the logo is shrunk to sit inside its red ring.
                    let s = g.w / 708.0;
                    let (w, h) = (l.w * 0.66, l.h * 0.66);
                    let badge = Layout {
                        dx: g.dx + 66.0 * s - w / 2.0,
                        dy: g.dy + 593.5 * s - h / 2.0,
                        w,
                        h,
                        ..l
                    };
                    ui.node_mut(id).layout = badge;
                } else if look.effect == Effect::Crt
                    && l.dx >= g.dx
                    && l.dx + l.w <= g.dx + g.w
                    && l.dy >= g.dy
                    && l.dy + l.h <= g.dy + g.h
                    && let Kind::Image { sprite, fit } = ui.node(id).kind
                {
                    // A picture on the glass (the chairman's portrait) is shown as a monochrome
                    // screen shows it: its brightness in the screen's ink.
                    ui.node_mut(id).kind = Kind::MonoImage {
                        sprite,
                        fit,
                        ink: look.ink,
                    };
                }
            }
            // The desk's own labels above the glass (the company, its chairman) become the
            // screen's header line: a band across the top of the glass, as on a terminal.
            if let Some(&page) = pages.first() {
                let title: Vec<NodeId> = desk_labels
                    .into_iter()
                    .filter(|&id| {
                        let l = ui.node(id).layout;
                        l.dy + l.h <= ui.node(page).layout.dy + 1.0
                    })
                    .collect();
                header_line(ui, page, &title, look);
            }
        }
        if look.effect == Effect::Crt
            && let Some(lines) = self.dialog_art.looks.scanline
        {
            for &page in &pages {
                let layout = ui.node(page).layout;
                if let Some(parent) = ui.parent(page) {
                    ui.add(
                        parent,
                        Kind::Image {
                            sprite: lines,
                            fit: Fit::Tile(100),
                        },
                        layout,
                    );
                }
            }
        }
        if let Some(m) = monitor {
            for &page in &pages {
                let layout = ui.node(page).layout;
                if let Some(parent) = ui.parent(page) {
                    ui.add(
                        parent,
                        Kind::Image {
                            sprite: m.glass,
                            fit: Fit::Stretch,
                        },
                        layout,
                    );
                }
            }
        }
    }
}

/// Turns a book button and the plate under it into a bezel push button: the plate takes our
/// art (pressed in, light on, for the section shown), the button becomes a hotspot (same action,
/// so clicks and keys work as before) and its text is printed on the plate, clear of the light.
fn push_button(ui: &mut Ui, art: &MonitorArt, plate: NodeId, button: NodeId, look: &Look) {
    let (text, mut font, action, enabled, on) = match &ui.node(button).kind {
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
        _ => return,
    };
    let layout = ui.node(button).layout;
    // The tabs are short and squat, the actions long: each has its own plate.
    let set = if layout.w / layout.h < 5.6 {
        art.tab
    } else {
        art.button
    };
    ui.node_mut(plate).kind = Kind::Image {
        sprite: set[usize::from(on)],
        fit: Fit::Stretch,
    };
    ui.node_mut(button).kind = Kind::Hotspot {
        action,
        on: false,
        enabled,
    };
    font.face = look.face;
    font.shadow = false;
    // The light sits in the first fifth of the height from the left; the print starts after it.
    let inset = layout.h * 0.75;
    // Our face is wider than the original's: shrink the print to fit its room if need be.
    let room = layout.w - inset - layout.h * 0.2;
    let chars = text.chars().count().max(1) as f32;
    font.size = font.size.min(room / (chars * MONO_ADVANCE));
    let Some(parent) = ui.parent(button) else {
        return;
    };
    ui.add(
        parent,
        Kind::Label {
            text,
            font,
            color: if enabled { PRINT } else { PRINT_OFF },
            align: Align::Center,
            wrap: false,
        },
        Layout {
            dx: layout.dx + inset,
            w: room,
            ..layout
        },
    );
}

/// Moves the labels `title` into a header band at the top of the glass `page`: one band in the
/// page's highlight colour, each label in the page's ink, keeping its alignment (the company
/// left, the chairman right). The original labels are emptied.
fn header_line(ui: &mut Ui, page: NodeId, title: &[NodeId], look: &Look) {
    let Some(parent) = ui.parent(page) else {
        return;
    };
    if title.is_empty() {
        return;
    }
    let g = ui.node(page).layout;
    // The glass is 708 layout pixels wide; the band clears its rounded corners.
    let s = g.w / 708.0;
    let band = Layout {
        dx: g.dx + 22.0 * s,
        dy: g.dy + 5.0 * s,
        w: g.w - 44.0 * s,
        h: 18.0 * s,
        ..g
    };
    ui.add(
        parent,
        Kind::Panel {
            fill: Fill::Overlay(look.ink_dim.with_alpha(0x50)),
        },
        band,
    );
    for &id in title {
        let Kind::Label {
            text, font, align, ..
        } = ui.node(id).kind.clone()
        else {
            continue;
        };
        let font = rt2_ui::FontStyle {
            face: look.face,
            size: 12.0 * s,
            weight: 700,
            shadow: false,
            glow: look.effect == Effect::Crt,
            ..font
        };
        ui.add(
            parent,
            Kind::Label {
                text: text.to_uppercase(),
                font,
                color: look.ink,
                align,
                wrap: false,
            },
            Layout {
                dx: band.dx + 8.0 * s,
                w: band.w - 16.0 * s,
                ..band
            },
        );
        if let Kind::Label { text, .. } = &mut ui.node_mut(id).kind {
            text.clear();
        }
    }
}
