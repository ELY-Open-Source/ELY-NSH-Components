//! 0090 Icon: a glyph on the 24 pt grid of reference image 1, stroked in the text color around it.

use nsh_core::{
    SvgPaint,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    Size,
    tokens::{color, icon, size, stroke},
};

/// A glyph of an [`Icon`]; `plus` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconGlyph {
    /// Add (image 2 + CREATE NEW).
    #[default]
    Plus,
    /// Go on (image 2 CONFIRM ACTION →).
    ArrowRight,
    /// Leaves the app (a link).
    ArrowUpRight,
    /// Opens below (image 2 EXPORT ▾).
    ChevronDown,
    /// Closes above (image 2 ACTIONS ▴).
    ChevronUp,
    /// Done (image 2 SAVE TO DRIVE ✓).
    Check,
    /// Close or dismiss.
    Close,
    /// Copy to the clipboard.
    Copy,
    /// Power (image 2 0048 POWERTOGGLE).
    Power,
    /// Play (image 2 PLAY ▶).
    Play,
    /// Stop (image 2 HOLD TO ERASE ■).
    Stop,
    /// Record, always in the accent (image 2 REC ●).
    Record,
    /// Shift (image 2 SHIFT ⇧).
    Shift,
    /// Command (image 2 CMD ⌘).
    Command,
    /// Option (image 2 OPT ⌥).
    Option,
    /// Enter (image 2 ENTER ↵).
    Enter,
    /// A list (image 2 LIST ☰).
    Menu,
    /// Search (image 3 COMMANDPALETTE ⌕).
    Search,
    /// Shows hidden text (a password).
    Eye,
    /// Hides text again.
    EyeOff,
    /// A fault (image 3 PASSWORD [ERROR] ⓘ).
    Alert,
    /// Edit (image 3 Edit Selected Token ✎).
    Edit,
}

/// The color of an [`Icon`]; `current` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconVariant {
    /// The text color of the views around it: a button's, in each of its states.
    #[default]
    Current,
    /// Secondary text.
    Muted,
    /// The accent.
    Accent,
}

/// The props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// The glyph.
    #[prop(default)]
    pub glyph: Prop<IconGlyph>,
    /// What screen readers say; none hides it from them (an icon beside its words).
    pub label: Prop<Option<SharedString>>,
    /// The color.
    #[prop(default)]
    pub variant: Prop<IconVariant>,
    /// 16, 20 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side of the icon at `size`.
pub(crate) fn side(size: Size) -> Points {
    match size {
        Size::Small => size::ICON_SMALL,
        Size::Default => icon::LIVE,
        Size::Large => size::ICON,
    }
}

/// The glyph's strokes and fills, as SVG path data on the 24 pt grid.
fn shape(glyph: IconGlyph) -> (&'static str, &'static str) {
    match glyph {
        IconGlyph::Plus => ("M12 5V19M5 12H19", ""),
        IconGlyph::ArrowRight => ("M5 12H19M13 6L19 12L13 18", ""),
        IconGlyph::ArrowUpRight => ("M7 17L17 7M9 7H17V15", ""),
        IconGlyph::ChevronDown => ("", "M6 9H18L12 16Z"),
        IconGlyph::ChevronUp => ("", "M6 15H18L12 8Z"),
        IconGlyph::Check => ("M5 12L10 17L19 7", ""),
        IconGlyph::Close => ("M6 6L18 18M18 6L6 18", ""),
        IconGlyph::Copy => ("M9 9H19V19H9ZM5 15V5H15", ""),
        IconGlyph::Power => ("M12 4V12M7.5 7A7 7 0 1 0 16.5 7", ""),
        IconGlyph::Play => ("", "M8 5L19 12L8 19Z"),
        IconGlyph::Stop => ("", "M6 6H18V18H6Z"),
        IconGlyph::Record => ("", "M12 7A5 5 0 1 1 11.99 7Z"),
        IconGlyph::Shift => ("M12 4L20 12H16V19H8V12H4Z", ""),
        IconGlyph::Command => (
            "M9 9H15V15H9ZM9 9V6.5A2.5 2.5 0 1 0 6.5 9H17.5A2.5 2.5 0 1 0 15 6.5V17.5A2.5 2.5 0 1 0 17.5 15H6.5A2.5 2.5 0 1 0 9 17.5Z",
            "",
        ),
        IconGlyph::Option => ("M4 7H9L15 17H20M14 7H20", ""),
        IconGlyph::Enter => ("M19 5V13H6M10 9L6 13L10 17", ""),
        IconGlyph::Menu => ("M5 7H19M5 12H19M5 17H19", ""),
        IconGlyph::Search => ("M4.5 10.5A6 6 0 1 0 16.5 10.5A6 6 0 1 0 4.5 10.5ZM15 15L20 20", ""),
        IconGlyph::Eye => ("M3 12C5.5 7.5 8.5 6 12 6C15.5 6 18.5 7.5 21 12C18.5 16.5 15.5 18 12 18C8.5 18 5.5 16.5 3 12ZM9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z", ""),
        IconGlyph::EyeOff => ("M3 12C5.5 7.5 8.5 6 12 6C15.5 6 18.5 7.5 21 12C18.5 16.5 15.5 18 12 18C8.5 18 5.5 16.5 3 12ZM5 5L19 19", ""),
        IconGlyph::Alert => ("M4 12A8 8 0 1 0 20 12A8 8 0 1 0 4 12ZM12 7.5V12.5M12 16.2V16.3", ""),
        IconGlyph::Edit => ("M5 19L6 15L15.5 5.5L18.5 8.5L9 18ZM13.5 7.5L16.5 10.5", ""),
    }
}

/// A glyph of round-capped 1.5 pt strokes on the 24 pt grid, scaled to 16, 20 or 24 pt.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let side = move || side(props.size.get());
    let drawing = canvas(move || {
        let scale = side().0 / icon::GRID.0;
        let (strokes, fills) = shape(props.glyph.get());
        let mut p = Painter::new()
            .scale(scale, scale)
            .line_width(stroke::ICON.0 / scale)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round);
        let fixed = match (props.glyph.get(), props.variant.get()) {
            (IconGlyph::Record, _) | (_, IconVariant::Accent) => Some(color::accent()),
            (_, IconVariant::Muted) => Some(color::muted_foreground()),
            (_, IconVariant::Current) => None,
        };
        p = match fixed {
            Some(c) => p.stroke_color(nsh_core::prelude::color(c)).fill_color(nsh_core::prelude::color(c)),
            None => p.stroke_style_from_view(SvgPaint::CurrentColor).fill_style_from_view(SvgPaint::CurrentColor),
        };
        if !strokes.is_empty() {
            p = p.stroke_svg(strokes);
        }
        if !fills.is_empty() {
            p = p.fill_svg(fills);
        }
        p
    })
    .size(side)
    .flex_shrink_0();
    let label = props.label;
    drawing
        .accessible(move || label.with(Option::is_some))
        .role(move || if label.with(Option::is_some) { AccessibilityRole::Image } else { AccessibilityRole::None })
        .label(move || label.get().unwrap_or_default())
}
