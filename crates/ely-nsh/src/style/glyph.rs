//! Glyphs: line drawings on a 16-unit grid in 1pt strokes, shared by every component that shows an icon.

use nsh_core::{canvas::LineCap, prelude::*};

use super::tokens::LINE;
use crate::copy;

/// The glyphs the library draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum Glyph {
    #[default]
    Plus,
    Minus,
    Close,
    Check,
    Copy,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    Play,
    Pause,
    Stop,
    Record,
    More,
    Search,
    Eye,
    EyeOff,
}

impl Glyph {
    /// Every glyph, in the enum's order.
    pub const ALL: [Glyph; 16] = [
        Glyph::Plus,
        Glyph::Minus,
        Glyph::Close,
        Glyph::Check,
        Glyph::Copy,
        Glyph::ChevronDown,
        Glyph::ChevronLeft,
        Glyph::ChevronRight,
        Glyph::Play,
        Glyph::Pause,
        Glyph::Stop,
        Glyph::Record,
        Glyph::More,
        Glyph::Search,
        Glyph::Eye,
        Glyph::EyeOff,
    ];

    /// What screen readers say for a button showing only this glyph.
    pub fn name(self) -> &'static str {
        match self {
            Glyph::Plus => copy::ADD,
            Glyph::Minus => copy::REMOVE,
            Glyph::Close => copy::CLOSE,
            Glyph::Check => copy::CONFIRM,
            Glyph::Copy => copy::COPY,
            Glyph::ChevronDown => copy::OPEN,
            Glyph::ChevronLeft => copy::CHEVRON_LEFT,
            Glyph::ChevronRight => copy::CHEVRON_RIGHT,
            Glyph::Play => copy::PLAY,
            Glyph::Pause => copy::PAUSE,
            Glyph::Stop => copy::STOP,
            Glyph::Record => copy::RECORD,
            Glyph::More => copy::MORE,
            Glyph::Search => copy::SEARCH,
            Glyph::Eye => copy::SHOW,
            Glyph::EyeOff => copy::HIDE,
        }
    }
}

/// Draws `glyph` in a square `side` points wide, in `ink`.
pub fn paint(glyph: Glyph, side: f32, ink: Hsla) -> Painter {
    let u = side / 16.0;
    let p = Painter::new()
        .line_cap(LineCap::Square)
        .line_width(LINE)
        .stroke_color(ink)
        .fill_color(ink)
        .begin_path();
    let at = |x: f32, y: f32| point(px(x * u), px(y * u));
    let line = |p: Painter, a: (f32, f32), b: (f32, f32)| {
        p.move_to(a.0 * u, a.1 * u).line_to(b.0 * u, b.1 * u)
    };
    match glyph {
        Glyph::Plus => line(line(p, (3.5, 8.0), (12.5, 8.0)), (8.0, 3.5), (8.0, 12.5)).stroke(),
        Glyph::Minus => line(p, (3.5, 8.0), (12.5, 8.0)).stroke(),
        Glyph::Close => line(line(p, (4.0, 4.0), (12.0, 12.0)), (12.0, 4.0), (4.0, 12.0)).stroke(),
        Glyph::Check => p
            .move_to(3.5 * u, 8.5 * u)
            .line_to(6.5 * u, 11.5 * u)
            .line_to(12.5 * u, 4.5 * u)
            .stroke(),
        Glyph::Copy => p
            .move_to(5.5 * u, 5.5 * u)
            .line_to(12.5 * u, 5.5 * u)
            .line_to(12.5 * u, 12.5 * u)
            .line_to(5.5 * u, 12.5 * u)
            .close_path()
            .move_to(3.5 * u, 10.5 * u)
            .line_to(3.5 * u, 3.5 * u)
            .line_to(10.5 * u, 3.5 * u)
            .stroke(),
        Glyph::ChevronDown => p
            .move_to(4.5 * u, 6.5 * u)
            .line_to(8.0 * u, 10.0 * u)
            .line_to(11.5 * u, 6.5 * u)
            .stroke(),
        Glyph::ChevronLeft => p
            .move_to(9.5 * u, 4.5 * u)
            .line_to(6.0 * u, 8.0 * u)
            .line_to(9.5 * u, 11.5 * u)
            .stroke(),
        Glyph::ChevronRight => p
            .move_to(6.5 * u, 4.5 * u)
            .line_to(10.0 * u, 8.0 * u)
            .line_to(6.5 * u, 11.5 * u)
            .stroke(),
        Glyph::Play => p
            .move_to(5.0 * u, 3.5 * u)
            .line_to(12.5 * u, 8.0 * u)
            .line_to(5.0 * u, 12.5 * u)
            .close_path()
            .fill(),
        Glyph::Pause => p.fill_rect(4.5 * u, 3.5 * u, 2.0 * u, 9.0 * u).fill_rect(
            9.5 * u,
            3.5 * u,
            2.0 * u,
            9.0 * u,
        ),
        Glyph::Stop => p.fill_rect(4.0 * u, 4.0 * u, 8.0 * u, 8.0 * u),
        Glyph::Record => p
            .arc(8.0 * u, 8.0 * u, 4.5 * u, 0.0, std::f32::consts::TAU)
            .fill(),
        Glyph::More => [4.0, 8.0, 12.0].iter().fold(p, |p, x| {
            p.fill_rect((x - 1.0) * u, 7.0 * u, 2.0 * u, 2.0 * u)
        }),
        Glyph::Search => line(
            p.arc(7.0 * u, 7.0 * u, 3.5 * u, 0.0, std::f32::consts::TAU),
            (9.5, 9.5),
            (12.5, 12.5),
        )
        .stroke(),
        Glyph::Eye | Glyph::EyeOff => {
            let eye = p
                .move_to(2.5 * u, 8.0 * u)
                .quadratic_curve_to(at(8.0, 2.5), at(13.5, 8.0))
                .quadratic_curve_to(at(8.0, 13.5), at(2.5, 8.0))
                .close_path()
                .move_to(10.0 * u, 8.0 * u)
                .arc(8.0 * u, 8.0 * u, 2.0 * u, 0.0, std::f32::consts::TAU);
            if glyph == Glyph::EyeOff {
                line(eye, (3.0, 13.0), (13.0, 3.0)).stroke()
            } else {
                eye.stroke()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_draws() {
        for glyph in Glyph::ALL {
            assert_ne!(
                format!("{:?}", paint(glyph, 16.0, Hsla::default())),
                format!("{:?}", Painter::new()),
                "{glyph:?}"
            );
        }
    }
}
