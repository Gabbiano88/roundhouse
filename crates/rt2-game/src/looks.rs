//! Our own art set: looks for the office screens by era (`assets/looks/office.toml`).
//!
//! The art mode (`[art]` in `config.toml`) picks what the office screens (company book, player
//! book, stock, reports) look like:
//!
//! * `original`: the original game's art from the install (the default);
//! * `eras`: the look of the game year (a quill ledger up to 1860 ... a modern dashboard);
//! * `fixed`: one look, named by `art.fixed`, whatever the year.
//!
//! A look changes colours, faces, the art behind the text and an effect. It never moves anything
//! or changes a number: screens are built as usual and then restyled (`state/looks_ui.rs`).
//! Looks not built yet (`ready = false`) show the original art.

use std::sync::LazyLock;

use rt2_ui::{Color, Face};
use serde::{Deserialize, Serialize};

/// Which art the office screens use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArtMode {
    #[default]
    Original,
    Eras,
    Fixed,
}

/// `[art]` in `config.toml`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArtSettings {
    pub mode: ArtMode,
    /// The look's id for `mode = "fixed"`.
    pub fixed: Option<String>,
}

/// An effect drawn over the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    None,
    /// Scanlines over the page, as on a cathode-ray screen.
    Crt,
}

/// What the page sits in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Frame {
    /// The original's desk art, recoloured to the surround.
    #[default]
    None,
    /// A beige 1980s monitor (`assets/looks/terminal/`): the page is the glass, curved at the
    /// edges; the section tabs and the actions are push buttons on the bezel; the title is on
    /// label-maker tape.
    Monitor,
    /// A beige 1990s colour monitor (`assets/looks/pc/`): the whole screen is on the glass, as a
    /// window of our own design (bevelled edges, a title bar) on a desktop.
    Desktop,
}

/// One look of the office screens.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub from: Option<i32>,
    pub to: Option<i32>,
    pub ready: bool,
    pub page: Color,
    pub surround: Color,
    pub ink: Color,
    pub ink_dim: Color,
    pub frame_text: Color,
    pub face: Face,
    pub effect: Effect,
    pub frame: Frame,
}

impl Look {
    /// Whether the look covers `year` in eras mode.
    pub fn covers(&self, year: i32) -> bool {
        self.from.is_none_or(|f| year >= f) && self.to.is_none_or(|t| year < t)
    }
}

#[derive(Deserialize)]
struct LookFile {
    look: Vec<LookDef>,
}

#[derive(Deserialize)]
struct LookDef {
    id: String,
    name: String,
    from: Option<i32>,
    to: Option<i32>,
    ready: bool,
    page: String,
    surround: String,
    ink: String,
    ink_dim: String,
    frame_text: String,
    face: String,
    effect: Effect,
    #[serde(default)]
    frame: Frame,
}

fn hex(s: &str) -> Result<Color, String> {
    let h = s
        .strip_prefix('#')
        .ok_or_else(|| format!("colour {s:?} needs a #"))?;
    if h.len() != 6 {
        return Err(format!("colour {s:?} is not #rrggbb"));
    }
    let v = u32::from_str_radix(h, 16).map_err(|e| format!("colour {s:?}: {e}"))?;
    Ok(Color::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

fn face(s: &str) -> Result<Face, String> {
    Ok(match s {
        "gothic" => Face::Gothic,
        "copperplate" => Face::Copperplate,
        "display" => Face::Display,
        "script" => Face::Script,
        "mono" => Face::Mono,
        "pixel" => Face::Pixel,
        _ => return Err(format!("unknown face {s:?}")),
    })
}

/// Parses a look table.
pub fn parse(text: &str) -> Result<Vec<Look>, String> {
    let file: LookFile = toml::from_str(text).map_err(|e| e.to_string())?;
    file.look
        .into_iter()
        .map(|d| {
            Ok(Look {
                page: hex(&d.page)?,
                surround: hex(&d.surround)?,
                ink: hex(&d.ink)?,
                ink_dim: hex(&d.ink_dim)?,
                frame_text: hex(&d.frame_text)?,
                face: face(&d.face)?,
                id: d.id,
                name: d.name,
                from: d.from,
                to: d.to,
                ready: d.ready,
                effect: d.effect,
                frame: d.frame,
            })
        })
        .collect()
}

/// The office looks shipped with the game.
pub static OFFICE: LazyLock<Vec<Look>> = LazyLock::new(|| {
    parse(include_str!("../../../assets/looks/office.toml")).expect("assets/looks/office.toml")
});

/// The look of the office screens in `year`, or `None` for the original art.
pub fn office_look<'a>(looks: &'a [Look], art: &ArtSettings, year: i32) -> Option<&'a Look> {
    let look = match art.mode {
        ArtMode::Original => None,
        ArtMode::Eras => looks.iter().find(|l| l.covers(year)),
        ArtMode::Fixed => looks.iter().find(|l| Some(&l.id) == art.fixed.as_ref()),
    }?;
    look.ready.then_some(look)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_parses_and_covers_every_year_once() {
        let looks = &*OFFICE;
        assert_eq!(looks.len(), 8);
        for year in 1800..2100 {
            let n = looks.iter().filter(|l| l.covers(year)).count();
            assert_eq!(n, 1, "year {year} is covered {n} times");
        }
    }

    #[test]
    fn the_mode_picks_the_look() {
        let looks = &*OFFICE;
        let mut art = ArtSettings::default();
        assert_eq!(office_look(looks, &art, 1985), None);
        art.mode = ArtMode::Eras;
        assert_eq!(
            office_look(looks, &art, 1985).map(|l| l.id.as_str()),
            Some("terminal")
        );
        assert_eq!(
            office_look(looks, &art, 1985).map(|l| l.frame),
            Some(Frame::Monitor)
        );
        // The 1990s: the PC, its screens as windows on a desktop.
        assert_eq!(
            office_look(looks, &art, 1995).map(|l| (l.id.as_str(), l.frame)),
            Some(("pc", Frame::Desktop))
        );
        // Not built yet: the original art.
        assert_eq!(office_look(looks, &art, 1850), None);
        art.mode = ArtMode::Fixed;
        art.fixed = Some("terminal".into());
        assert_eq!(
            office_look(looks, &art, 1850).map(|l| l.id.as_str()),
            Some("terminal")
        );
        art.fixed = Some("nonsense".into());
        assert_eq!(office_look(looks, &art, 1850), None);
    }

    #[test]
    fn bad_tables_are_refused() {
        let base = |extra: &str| {
            format!(
                "[[look]]\nid='a'\nname='A'\nready=true\npage='#000000'\nsurround='#000000'\n\
                 ink='#000000'\nink_dim='#000000'\nframe_text='#000000'\neffect='none'\n{extra}"
            )
        };
        assert!(parse(&base("face='gothic'")).is_ok());
        assert!(parse(&base("face='comic'")).is_err());
        assert_eq!(parse(&base("face='gothic'")).unwrap()[0].frame, Frame::None);
        assert_eq!(
            parse(&base("face='gothic'\nframe='monitor'")).unwrap()[0].frame,
            Frame::Monitor
        );
        assert!(parse(&base("face='gothic'\nframe='easel'")).is_err());
        assert!(
            parse(&base("face='gothic'").replace("'#000000'\nsurround", "'000000'\nsurround"))
                .is_err()
        );
    }
}
