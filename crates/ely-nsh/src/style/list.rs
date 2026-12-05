//! List: rows of a title and a monospace value; only the rows in view exist, and the app serves pages of rows.

use nsh_base::{DataTableRange, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    tokens::{
        FONT_MONO, FONT_SANS, LINE, SPACE_SMALL, Size, WEIGHT_BODY, WEIGHT_VALUE, focus_ring,
    },
    typography::label,
};
use crate::{alias, headless::motion::QUICK_MS};

/// One row of a [`List`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ListItem {
    /// What the row is; also its screen-reader name.
    pub title: SharedString,
    /// A figure at its end, monospace.
    pub value: Option<SharedString>,
}

/// The look of a [`List`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ListVariant {
    /// A 1px rule between rows.
    #[default]
    Default,
    /// A five-digit monospace index before each row.
    Numbered,
}

/// The props of [`List`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// The name above it, uppercased; also what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The rows held, from `data_start`.
    #[prop(default)]
    pub items: Prop<Vec<ListItem>>,
    /// The index of the first held row.
    #[prop(default)]
    pub data_start: Prop<u32>,
    /// How many rows the list has in all; 0 means just the held ones.
    #[prop(default)]
    pub row_count: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ListVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`List`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListEvent {
    /// The rows in view changed: serve the rows in `range`.
    #[args(range)]
    VisibleRowsChange(DataTableRange),
    /// A row was pressed (a tap, a click, or Return on it), by index.
    Press(u32),
}

/// Row height and text size per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 14.0),
        Size::Large => (48.0, 16.0),
    }
}

/// The index the numbered look shows: five digits from 00001.
fn ordinal(index: usize) -> String {
    format!("{:05}", index + 1)
}

/// The held row at `index`, if the app has served it.
fn held(items: &[ListItem], start: u32, index: usize) -> Option<ListItem> {
    index
        .checked_sub(start as usize)
        .and_then(|i| items.get(i).cloned())
}

/// Recycled rows of NSH's virtual list in a bounded scroll.
#[component]
pub fn List(props: ListProps, cx: Scope<ListEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let count = move || {
        let held = props.items.with(|i| i.len()) + props.data_start.get() as usize;
        held.max(props.row_count.get() as usize)
    };
    let row = move |at: Position| {
        let item = move || {
            props
                .items
                .with(|i| held(i, props.data_start.get(), at.index()))
        };
        let numbered = move || props.variant.get() == ListVariant::Numbered;
        let face = move || {
            let item = move || item().unwrap_or_default();
            let face = view()
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .h(move || px(metric().0))
                .px(px(24.0))
                .border_b(move || if numbered() { px(0.0) } else { LINE })
                .border_color(move || theme().border)
                .role(AccessibilityRole::Button)
                .focusable(true)
                .label(move || item().title)
                .on_press(move || cx.emit(ListEvent::Press(at.index() as u32)))
                .transition_colors()
                .duration(QUICK_MS)
                .hover(|s| s.bg(move || theme().muted))
                .focus(focus_ring)
                .child(numbered().then(|| {
                    text(move || ordinal(at.index()))
                        .font_family(FONT_MONO.family)
                        .text_size(move || px(metric().1 - 2.0))
                        .text_color(move || theme().muted_foreground)
                }))
                .child(
                    text(move || item().title)
                        .flex_1()
                        .font_family(FONT_SANS.family)
                        .font_weight(WEIGHT_BODY)
                        .text_size(move || px(metric().1))
                        .text_color(move || theme().foreground),
                )
                .child(
                    text(move || item().value.unwrap_or_default())
                        .font_family(FONT_MONO.family)
                        .font_weight(WEIGHT_VALUE)
                        .text_size(move || px(metric().1))
                        .text_color(move || theme().muted_foreground),
                );
            touch_target(face)
        };
        // A row not served yet is blank space: no listener, so no platform exposes it as a button.
        let blank = move || {
            view()
                .h(move || px(metric().0))
                .accessibility_elements_hidden(true)
        };
        view()
            .child(when(move || item().is_some(), face))
            .child(when(move || item().is_none(), blank))
    };
    let rows = virtual_list(count, row)
        .flex_1()
        .min_h(px(0.0))
        .border_t(LINE)
        .border_color(move || theme().border)
        .estimated_item_size(px(metrics(props.size.get_untracked()).0))
        .on_viewable_items_change(move |v: &ViewableItems| {
            if let Some((first, last)) = v.viewable {
                let mut range = DataTableRange::default();
                range.start = first as u32;
                range.end = last as u32 + 1;
                cx.emit(ListEvent::VisibleRowsChange(range));
            }
        });
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(rows)
}

alias!(
    List,
    ListVariant::Default,
    #[doc = "Any number of rows, only the ones in view made; the app serves pages."]
    VirtualList
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_outside_the_served_page_are_empty() {
        let page = vec![ListItem {
            title: "a".into(),
            value: None,
        }];
        assert_eq!(held(&page, 10, 10).map(|i| i.title), Some("a".into()));
        assert!(held(&page, 10, 9).is_none());
        assert!(held(&page, 10, 11).is_none());
    }

    #[test]
    fn numbered_rows_count_from_one_in_five_digits() {
        assert_eq!(ordinal(41), "00042");
    }
}
