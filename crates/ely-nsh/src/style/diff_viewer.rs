//! DiffViewer: two texts line by line in monospace; added lines on the muted ground behind an accent hairline, removed lines dimmed, each line read aloud on its own.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE, focus_inset},
    typography::label,
};
use crate::{
    copy,
    headless::diff::{self, Kind, Row},
};

/// The look of a [`DiffViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DiffViewerVariant {
    /// The new text with removed lines above where they were.
    #[default]
    Unified,
    /// Old on the left, new on the right on a desktop; phones keep one column.
    Split,
}

/// The props of [`DiffViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DiffViewerProps {
    /// The name above it, uppercased; also what screen readers call its scroll region.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text before.
    #[prop(default)]
    pub old_value: Prop<SharedString>,
    /// The text after.
    #[prop(default)]
    pub new_value: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<DiffViewerVariant>,
    /// Small, default or large text.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Text size and row height per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (12.0, 20.0),
        Size::Default => (13.0, 20.0),
        Size::Large => (14.0, 24.0),
    }
}

/// What a screen reader says for a line.
fn spoken(row: &Row) -> String {
    match row.kind {
        Kind::Same => row.text.clone(),
        Kind::Added => format!("{} {}", copy::DIFF_ADDED, row.text),
        Kind::Removed => format!("{} {}", copy::DIFF_REMOVED, row.text),
    }
}

/// Monospace text at `size` points.
fn mono(content: String, size: f32) -> Text {
    text(SharedString::from(content))
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .font_weight(WEIGHT_VALUE)
        .text_size(px(size))
}

/// Which line numbers a cell shows.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Old,
    New,
    Both,
}

/// One side of a line: its number(s), its sign and its text; `None` draws the blank half of a split pair.
fn line(row: Option<Row>, side: Side, size: Size) -> AnyElement {
    let (font, height) = metrics(size);
    let cell = view()
        .flex_row()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(height))
        .px(SPACE_SMALL)
        .gap(px(12.0));
    let Some(row) = row else {
        return cell.accessibility_elements_hidden(true).into_element();
    };
    let kind = row.kind;
    let ink = move || match kind {
        Kind::Removed => theme().muted_foreground,
        _ => theme().foreground,
    };
    let number = |n: Option<u32>| {
        mono(n.map_or_else(String::new, |n| n.to_string()), font)
            .w(px(32.0))
            .flex_shrink_0()
            .text_right()
            .text_color(move || theme().muted_foreground)
    };
    let shown = match side {
        Side::Both => vec![number(row.old), number(row.new)],
        Side::Old => vec![number(row.old)],
        Side::New => vec![number(row.new)],
    };
    let sign = match kind {
        Kind::Same => " ",
        Kind::Added => "+",
        Kind::Removed => "−",
    };
    cell.role(AccessibilityRole::Text)
        .label(SharedString::from(spoken(&row)))
        .border_l(LINE)
        .border_color(move || {
            if kind == Kind::Added {
                theme().primary
            } else {
                theme().background
            }
        })
        .bg(move || {
            if kind == Kind::Added {
                theme().muted
            } else {
                theme().background
            }
        })
        .children(shown)
        .child(
            mono(sign.to_owned(), font)
                .w(px(8.0))
                .flex_shrink_0()
                .text_color(ink),
        )
        .child(
            mono(row.text.clone(), font)
                .flex_1()
                .min_w(px(0.0))
                .text_color(ink),
        )
        .into_element()
}

/// Every line of both texts in a 1pt frame under its name, as a named, virtualized list (a Tab stop when it has lines); no line takes a press.
#[component]
pub fn DiffViewer(props: DiffViewerProps) -> impl IntoElement {
    let split = is_desktop() && props.variant.get_untracked() == DiffViewerVariant::Split;
    let pairs = signal(Vec::<(Option<Row>, Option<Row>)>::new());
    effect(move || {
        let rows = diff::rows(&props.old_value.get(), &props.new_value.get());
        pairs.set(if split {
            diff::split(&rows)
        } else {
            rows.into_iter().map(|r| (Some(r), None)).collect()
        });
    });
    let count = move || pairs.with(|p| p.len());
    let row = move |at: Position| {
        dynamic(move || {
            let size = props.size.get();
            let (old, new) = pairs.with(|p| p.get(at.index()).cloned().unwrap_or_default());
            if split {
                view()
                    .flex_row()
                    .child(line(old, Side::Old, size))
                    .child(view().w(LINE).bg(move || theme().border))
                    .child(line(new, Side::New, size))
                    .into_element()
            } else {
                line(old, Side::Both, size)
            }
        })
    };
    let rows = virtual_list(count, row)
        .flex_1()
        .min_h(px(160.0))
        .content_padding_y(SPACE_SMALL)
        .estimated_item_size(px(metrics(props.size.get_untracked()).1))
        .role(AccessibilityRole::Region)
        .label(props.label)
        .focusable(move || count() > 0)
        .focus(|s| focus_inset(s, theme().ring));
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(label(props.label).accessibility_elements_hidden(true))
        .child(
            view()
                .flex_col()
                .flex_1()
                .min_h(px(160.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .overflow_hidden()
                .child(rows),
        )
}
