//! The newspaper moment of our own art set: when the game reaches the first year of a new office
//! look in eras mode (the terminal in 1980, the PC in 1990), a front page tells of it before the
//! office screens change ("Personal computers arrive at ...").
//!
//! The page is our own design, not the original's newspaper art: a masthead of an invented paper,
//! the date and price, the headline with the player's company in it, a halftone photo of the new
//! office (`assets/looks/<id>/news.png`) with its caption, and the story. The words are the look's
//! `[look.news]` in `assets/looks/office.toml`. A click anywhere or Esc closes it.

use rt2_ui::{Align, Anchor, Color, Face, Fill, Fit, FontStyle, Kind, Layout, Ui};

use super::dialogs::{A_DLG_CLOSE, Dialog};
use super::{AppState, Screen};
use crate::looks;

/// The invented paper of the moment (not a real newspaper's name).
const MASTHEAD: &str = "The Junction Times";
/// Newsprint, its ink, and a lighter ink for the rules and the footer hint.
const PAPER: Color = Color::rgb(0xec, 0xe6, 0xd6);
const INK: Color = Color::rgb(0x1c, 0x1a, 0x18);
const SHADOW: Color = Color(0, 0, 0, 0x70);
const HINT: Color = Color::rgb(0xe8, 0xe2, 0xd0);
/// The page in layout pixels, and the photo on it (the halftone's 1040 x 600 at half size).
const PAGE: (f32, f32) = (900.0, 640.0);
const PHOTO: (f32, f32, f32, f32) = (24.0, 262.0, 520.0, 300.0);
/// Used for a player without a company of their own.
const NO_COMPANY: &str = "Railroad Headquarters";

impl AppState {
    /// The year turned to `year`: the newspaper of the look that begins then, if any.
    pub(super) fn offer_era_news(&mut self, year: i32) {
        let Some(look) = looks::era_news(&looks::OFFICE, &self.config.art, year) else {
            return;
        };
        self.trigger_sound_cue(rt2_audio::Event::PaperNew);
        self.push_dialog(Dialog::EraNews {
            look: look.id.clone(),
        });
    }

    /// The player's company's name for the headline.
    pub(super) fn news_company(&self) -> String {
        let slot = self.book_company(0);
        self.with_info(|i| i.company_name(slot))
            .filter(|n| !n.is_empty() && n != "-")
            .unwrap_or_else(|| NO_COMPANY.to_owned())
    }

    pub(super) fn build_era_news(&self, ui: &mut Ui, look: &str) {
        let Some((id, news)) = looks::OFFICE
            .iter()
            .find(|l| l.id == look)
            .and_then(|l| l.news.as_ref().map(|n| (l.id.as_str(), n)))
        else {
            return;
        };
        let company = self.news_company();
        let fill = |t: &str| t.replace("{company}", &company);
        let (cw, ch) = ui.logical_size();
        let (pw, ph) = PAGE;
        let s = ((cw - 40.0) / pw).min((ch - 60.0) / ph).min(1.8);
        let at = |x: f32, y: f32, w: f32, h: f32| {
            Layout::at(Anchor::TopLeft, w * s, h * s).offset(x * s, y * s)
        };
        let root = ui.add_root(
            Kind::Panel { fill: Fill::None },
            Layout::at(Anchor::Center, pw * s, ph * s).offset(0.0, -10.0 * s),
        );
        ui.add(
            root,
            Kind::Panel {
                fill: Fill::Overlay(SHADOW),
            },
            at(8.0, 10.0, pw, ph),
        );
        ui.add(
            root,
            Kind::Panel {
                fill: Fill::Solid(PAPER),
            },
            at(0.0, 0.0, pw, ph),
        );
        let rule = |ui: &mut Ui, y: f32, h: f32| {
            ui.add(
                root,
                Kind::Panel {
                    fill: Fill::Overlay(INK),
                },
                at(20.0, y, pw - 40.0, h),
            );
        };
        let text =
            |ui: &mut Ui, t: &str, font: FontStyle, align: Align, r: (f32, f32, f32, f32)| {
                ui.add(
                    root,
                    Kind::Label {
                        text: t.to_owned(),
                        font,
                        color: INK,
                        align,
                        wrap: false,
                    },
                    at(r.0, r.1, r.2, r.3),
                );
            };
        let font = |face: Face, size: f32| FontStyle::new(face, size * s);

        // Masthead: the paper's name between rules, then the dateline.
        rule(ui, 16.0, 3.0);
        rule(ui, 21.0, 1.0);
        let mut mast = font(Face::Copperplate, 50.0);
        mast.weight = 700;
        text(
            ui,
            MASTHEAD,
            mast,
            Align::Center,
            (20.0, 26.0, pw - 40.0, 62.0),
        );
        rule(ui, 92.0, 1.0);
        let date = match &self.screen {
            Screen::Game(g) => super::format_date(g.world.date(), &self.texts),
            Screen::Menu(_) => String::new(),
        };
        let small = font(Face::Gothic, 13.0);
        text(
            ui,
            "Late City Edition",
            small,
            Align::Left,
            (24.0, 95.0, 260.0, 20.0),
        );
        text(
            ui,
            &date,
            small,
            Align::Center,
            (240.0, 95.0, pw - 480.0, 20.0),
        );
        text(
            ui,
            &news.price,
            small,
            Align::Right,
            (pw - 284.0, 95.0, 260.0, 20.0),
        );
        rule(ui, 117.0, 1.0);
        rule(ui, 120.0, 3.0);

        // The headline across the page, the subhead under it.
        // Shrunk to fit the width for a long company name (the face's capitals average 0.46 em).
        let headline = fill(&news.headline);
        let n = headline.chars().count().max(1) as f32;
        let mut head = font(Face::Display, (62.0f32).min((pw - 60.0) / (n * 0.46)));
        head.caps = true;
        text(
            ui,
            &fill(&news.headline),
            head,
            Align::Center,
            (20.0, 130.0, pw - 40.0, 78.0),
        );
        let mut sub = font(Face::Gothic, 21.0);
        sub.weight = 600;
        text(
            ui,
            &fill(&news.subhead),
            sub,
            Align::Center,
            (20.0, 212.0, pw - 40.0, 30.0),
        );
        rule(ui, 250.0, 1.0);

        // The photo and its caption on the left, the story in a column on the right.
        let (px, py, pww, phh) = PHOTO;
        match self.dialog_art.looks.news.iter().find(|(l, _)| *l == id) {
            Some(&(_, sprite)) => {
                ui.add(
                    root,
                    Kind::Image {
                        sprite,
                        fit: Fit::Stretch,
                    },
                    at(px, py, pww, phh),
                );
            }
            None => {
                ui.add(
                    root,
                    Kind::Panel {
                        fill: Fill::Overlay(Color::rgb(0xb8, 0xb2, 0xa2)),
                    },
                    at(px, py, pww, phh),
                );
            }
        }
        let mut cap = font(Face::Gothic, 13.0);
        cap.weight = 600;
        text(
            ui,
            &fill(&news.caption),
            cap,
            Align::Left,
            (px, py + phh + 6.0, pww, 20.0),
        );
        ui.add(
            root,
            Kind::Panel {
                fill: Fill::Overlay(INK),
            },
            at(px + pww + 15.0, py, 1.0, ph - py - 30.0),
        );
        let (sx0, sw) = (px + pww + 30.0, pw - (px + pww + 30.0) - 24.0);
        let size = 15.0;
        // Wrapped to the column by an average advance of the face.
        let per_line = (sw / (size * 0.5)).floor() as usize;
        let mut lines = Vec::new();
        for para in fill(&news.story).trim().split("\n\n") {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.extend(crate::scenario_info::wrap_text(
                &para.split_whitespace().collect::<Vec<_>>().join(" "),
                per_line,
            ));
        }
        ui.add(
            root,
            Kind::Text {
                lines,
                scroll: 0,
                row_h: (size * 1.32 * s).round(),
                font: font(Face::Gothic, size),
                color: INK,
            },
            at(sx0, py, sw, ph - py - 30.0),
        );
        rule(ui, ph - 22.0, 1.0);

        // Anywhere on the page closes it; the hint sits under the page.
        let hint = self.texts.a("Click or press Esc to continue");
        ui.add(
            root,
            Kind::Label {
                text: hint,
                font: font(Face::Gothic, 14.0),
                color: HINT,
                align: Align::Center,
                wrap: false,
            },
            at(0.0, ph + 14.0, pw, 22.0),
        );
        ui.add(
            root,
            Kind::Hotspot {
                action: A_DLG_CLOSE,
                on: false,
                enabled: true,
            },
            at(0.0, 0.0, pw, ph),
        );
    }
}
