//! Select: one choice from a list under a small label; NativeSelect is its plain alias.

use nsh_base::{SelectItem, SelectValue, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    text_field::metrics,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE},
    typography::label,
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// The look of a [`Select`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SelectVariant {
    /// A hairline frame with a chevron; a search field above long lists.
    #[default]
    Default,
    /// A hairline underline and a monospace value, as a system picker (NativeSelect).
    Native,
}

/// The props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// The name above it, uppercased; also what screen readers call the choice.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The choices, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen option, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SelectVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// Another option was chosen.
    Change(SharedString),
}

/// Lists longer than this get a search field (Default look).
const SEARCH_FROM: usize = 8;

/// The classes of the open list's popup and its rows; rows are 44pt on touch screens.
pub(crate) fn list_classes(desktop: bool) -> (&'static str, &'static str) {
    let row = if desktop {
        "h-9 px-3 flex-row items-center rounded-sm text-sm font-light text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground selected:font-medium disabled:opacity-40"
    } else {
        "h-11 px-4 flex-row items-center rounded-sm text-base font-light text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground selected:font-medium disabled:opacity-40"
    };
    ("p-1 border border-border bg-popover rounded-lg", row)
}

/// The closed face of a choice: the shown text (muted while `empty`, monospace while `mono`), a chevron at its end; `native` draws an underline.
pub(crate) fn trigger(
    shown: impl Fn() -> SharedString + Copy + 'static,
    empty: impl Fn() -> bool + Copy + 'static,
    native: impl Fn() -> bool + Copy + 'static,
    mono: impl Fn() -> bool + Copy + 'static,
    size: Prop<Size>,
    disabled: Prop<bool>,
) -> nsh_base::ButtonElement {
    let metric = move || metrics(size.get());
    nsh_base::button()
        .disabled(disabled)
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || px(touch_height(metric().0)))
        .px(move || px(if native() { 0.0 } else { metric().1 }))
        .rounded(move || if native() { px(0.0) } else { RADIUS })
        .border(move || if native() { px(0.0) } else { LINE })
        .border_b(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus(|s| s.border_color(move || theme().ring))
        .child(
            text(shown)
                .flex_1()
                .font_family(move || {
                    if mono() {
                        FONT_MONO.family
                    } else {
                        FONT_SANS.family
                    }
                })
                .font_weight(WEIGHT_VALUE)
                .text_size(move || px(metric().2))
                .text_color(move || {
                    if empty() {
                        theme().muted_foreground
                    } else {
                        theme().foreground
                    }
                }),
        )
        .child(
            canvas(move || {
                paint(
                    Glyph::ChevronDown,
                    metric().2,
                    resolve(theme().muted_foreground),
                )
            })
            .size(move || px(metric().2)),
        )
}

/// A trigger showing the choice (or "None"), a chevron at its end; the list opens as a popup on desktops and a sheet on phones.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = move || props.variant.get();
    let native = move || variant() == SelectVariant::Native;
    let metric = move || metrics(props.size.get());
    let (popup, row) = list_classes(is_desktop());
    let shown = move || {
        let value = props.value.get();
        if value.is_empty() {
            SharedString::from(copy::NONE)
        } else {
            value
        }
    };
    let trigger = trigger(
        shown,
        move || props.value.get().is_empty(),
        native,
        native,
        props.size,
        props.disabled,
    );
    let select = nsh_base::select()
        .items(move || {
            props
                .options
                .get()
                .iter()
                .map(|o| SelectItem::new(o.clone(), o.clone()))
                .collect::<Vec<_>>()
        })
        .value(move || {
            let value = props.value.get();
            SelectValue::Controlled((!value.is_empty()).then_some(value))
        })
        .searchable(move || !native() && props.options.get().len() > SEARCH_FROM)
        .search_accessibility_label(Some(SharedString::from(copy::SEARCH_OPTIONS)))
        .disabled(props.disabled)
        .accessibility_label(move || Some(spoken()))
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(popup)))
        .item_class(Some(SharedString::from(row)))
        .empty(
            view().h(px(36.0)).px(px(12.0)).justify_center().child(
                text(copy::NO_MATCH)
                    .text_size(px(12.0))
                    .text_color(move || theme().muted_foreground),
            ),
        )
        .trigger(trigger)
        .on_change(move |value: &Option<SharedString>| {
            cx.emit(SelectEvent::Change(value.clone().unwrap_or_default()))
        });
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(select)
}

alias!(
    Select,
    SelectVariant::Native,
    #[doc = "A plain picker: an underline and a monospace value; the list follows the platform as Select's does."]
    NativeSelect
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_rows_meet_the_target() {
        assert!(list_classes(false).1.starts_with("h-11"));
        assert!(list_classes(true).1.starts_with("h-9"));
        assert!(list_classes(true).0.contains("rounded-lg"));
    }
}
