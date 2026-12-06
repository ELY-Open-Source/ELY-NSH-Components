//! Comparison: features down the side, options across the top; each cell a check, a dash or a monospace value.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    glyph::{Glyph, paint},
    resolve,
    scroll_area::{ScrollAreaVariant, scroll_area},
    tokens::{LINE, SPACE, Size},
    typography::{body, label, value},
};
use crate::copy;

/// One cell of a [`Comparison`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ComparisonCell {
    /// The option has the feature: a check, else a dash.
    pub included: bool,
    /// A figure shown instead of the mark.
    pub value: Option<SharedString>,
}

/// One feature of a [`Comparison`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ComparisonRow {
    /// The feature.
    pub feature: SharedString,
    /// One cell per column, in the columns' order.
    pub cells: Vec<ComparisonCell>,
}

/// The look of a [`Comparison`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ComparisonVariant {
    /// Every column alike.
    #[default]
    Default,
    /// The last column's name and marks in the accent, as the one to pick.
    Recommend,
}

/// The props of [`Comparison`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComparisonProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The options compared, left to right.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The features, top to bottom.
    #[prop(default)]
    pub rows: Prop<Vec<ComparisonRow>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ComparisonVariant>,
    /// Small, default or large rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Row height per step.
fn height(size: Size) -> f32 {
    match size {
        Size::Small => 32.0,
        Size::Default => 40.0,
        Size::Large => 48.0,
    }
}

/// What a screen reader says for a cell.
fn spoken(column: &str, cell: &ComparisonCell) -> String {
    let mark = match (&cell.value, cell.included) {
        (Some(v), _) => v.to_string(),
        (None, true) => copy::COMPARE_YES.to_owned(),
        (None, false) => copy::COMPARE_NO.to_owned(),
    };
    format!("{column}, {mark}")
}

/// A grid on spacing alone, one rule under the column names; it scrolls sideways when wider than its room; a feature without one value per column is an error shown in its place.
#[component]
pub fn Comparison(props: ComparisonProps) -> impl IntoElement {
    let feature_w = px(if is_desktop() { 200.0 } else { 128.0 });
    let column_w = px(if is_desktop() { 120.0 } else { 88.0 });
    let count = move || props.columns.with(|c| c.len());
    let marked =
        move |at: usize| props.variant.get() == ComparisonVariant::Recommend && at + 1 == count();
    let head = view()
        .flex_row()
        .items_end()
        .h(px(32.0))
        .border_b(LINE)
        .border_color(move || theme().border)
        .child(view().w(feature_w).flex_shrink_0())
        .child(each(
            move || (0..count()).collect::<Vec<_>>(),
            |i| *i,
            move |_: ReadSignal<usize>, at: ReadSignal<usize>| {
                label(move || {
                    props
                        .columns
                        .with(|c| c.get(at.get()).cloned().unwrap_or_default())
                })
                .w(column_w)
                .number_of_lines(1u32)
                .pb(px(8.0))
                .text_center()
                .text_color(move || {
                    if marked(at.get()) {
                        theme().primary
                    } else {
                        theme().muted_foreground
                    }
                })
            },
        ));
    let row = move |_: ReadSignal<usize>, place: ReadSignal<usize>| {
        let item = move || {
            props
                .rows
                .with(|r| r.get(place.get()).cloned().unwrap_or_default())
        };
        let cell = move |at: ReadSignal<usize>| {
            let current = move || item().cells.get(at.get()).cloned().unwrap_or_default();
            let ink = move || {
                if marked(at.get()) {
                    theme().primary
                } else if current().included {
                    theme().foreground
                } else {
                    theme().muted_foreground
                }
            };
            let mark = move || {
                canvas(move || {
                    let glyph = if current().included {
                        Glyph::Check
                    } else {
                        Glyph::Minus
                    };
                    paint(glyph, 16.0, resolve(ink()))
                })
                .size(px(16.0))
            };
            view()
                .w(column_w)
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .role(AccessibilityRole::Text)
                .label(move || {
                    let column = props
                        .columns
                        .with(|c| c.get(at.get()).cloned().unwrap_or_default());
                    SharedString::from(spoken(&column, &current()))
                })
                .child(when(
                    move || current().value.is_some(),
                    move || value(move || current().value.unwrap_or_default()).text_color(ink),
                ))
                .child(when(move || current().value.is_none(), mark))
        };
        view()
            .flex_row()
            .items_center()
            .h(move || px(height(props.size.get())))
            .role(AccessibilityRole::Group)
            .label(move || item().feature)
            .child(
                body(move || item().feature)
                    .w(feature_w)
                    .number_of_lines(1u32)
                    .flex_shrink_0()
                    .text_color(move || theme().foreground),
            )
            .child(each(
                move || (0..count()).collect::<Vec<_>>(),
                |i| *i,
                move |_: ReadSignal<usize>, at: ReadSignal<usize>| cell(at),
            ))
    };
    let checked = computed(move || {
        let total = count();
        let out = props
            .rows
            .with(|rows| match rows.iter().find(|r| r.cells.len() != total) {
                Some(r) => Err(copy::COMPARISON_MISSING
                    .replace("{feature}", &r.feature)
                    .replace("{n}", &r.cells.len().to_string())
                    .replace("{total}", &total.to_string())),
                None => Ok(()),
            });
        if let Err(e) = &out {
            log::error!("Comparison: {e}");
        }
        out
    });
    let problem = move || {
        body(move || SharedString::from(checked.with(|c| c.clone().err().unwrap_or_default())))
            .role(AccessibilityRole::Text)
            .text_color(move || theme().foreground)
    };
    view()
        .flex_col()
        .gap(SPACE)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(when(move || checked.with(|c| c.is_err()), problem))
        .child(when(
            move || checked.with(|c| c.is_ok()),
            move || {
                view().flex_row().child(
                    scroll_area()
                        .label(props.label)
                        .variant(ScrollAreaVariant::Horizontal)
                        .child(view().flex_col().child(head.clone()).child(each(
                            move || (0..props.rows.with(|r| r.len())).collect::<Vec<_>>(),
                            |i| *i,
                            row,
                        ))),
                )
            },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_speaks_its_value_or_its_mark() {
        let check = ComparisonCell {
            included: true,
            value: None,
        };
        let figure = ComparisonCell {
            included: true,
            value: Some("24".into()),
        };
        assert_eq!(spoken("Pro", &check), format!("Pro, {}", copy::COMPARE_YES));
        assert_eq!(spoken("Pro", &figure), "Pro, 24");
        assert_eq!(
            spoken("Pro", &ComparisonCell::default()),
            format!("Pro, {}", copy::COMPARE_NO)
        );
    }
}
