//! Restyling an office screen with one of our own looks (`crate::looks`).
//!
//! The screen is built as usual with the original art; then every node it added is restyled:
//! the desk and page art become the look's surround and page, text takes the look's face and
//! colours, and the look's effect is laid over each page. Positions and texts stay as built, so a
//! look can never change what a screen says or where it says it.

use std::collections::HashMap;

use rt2_ui::{Color, Fill, Fit, Kind, NodeId, SpriteId, Ui};

use super::AppState;
use crate::looks::{self, Effect, Look};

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
        let ids: Vec<NodeId> = ui.ids_from(start).collect();
        let mut pages = Vec::new();
        for &id in &ids {
            let root = ui.parent(id).is_none();
            let node = ui.node_mut(id);
            match &mut node.kind {
                Kind::Image { sprite, .. } => match roles.get(sprite) {
                    // Overlay fills are solid at full alpha and, like the images they replace,
                    // leave the mouse to the hotspots over them.
                    Some(Role::Surround) => {
                        node.kind = Kind::Panel {
                            fill: Fill::Overlay(look.surround),
                        }
                    }
                    Some(Role::Page) => {
                        node.kind = Kind::Panel {
                            fill: Fill::Overlay(look.page),
                        };
                        pages.push(id);
                    }
                    None => {}
                },
                Kind::Panel {
                    fill: Fill::Solid(c),
                } if root => *c = look.surround,
                // Bands and boxes drawn on the page (the totals' highlight): the look's dim ink,
                // as see-through as the original's.
                Kind::Panel {
                    fill: Fill::Solid(c) | Fill::Overlay(c),
                } => *c = look.ink_dim.with_alpha(c.3.min(0x50)),
                Kind::Label { font, color, .. } | Kind::Text { font, color, .. } => {
                    *color = if is_light(*color) {
                        look.frame_text
                    } else {
                        look.ink
                    };
                    font.face = look.face;
                    font.shadow = false;
                }
                Kind::Button { font, .. }
                | Kind::Toggle { font, .. }
                | Kind::List { font, .. }
                | Kind::Icon { font, .. } => font.face = look.face,
                _ => {}
            }
        }
        if look.effect == Effect::Crt
            && let Some(lines) = self.dialog_art.looks.scanline
        {
            for page in pages {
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
    }
}
