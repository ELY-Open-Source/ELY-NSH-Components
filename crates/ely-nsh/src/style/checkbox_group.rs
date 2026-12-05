//! CheckboxGroup: any number of a set's items; CheckCard and TriStateCheckbox are its card and nested aliases.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    checkbox::{check_row, mark, metrics},
    chip_select::flip,
    form_field::named,
    tokens::{
        FONT_MONO, FONT_SANS, LABEL_TRACKING, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_LABEL,
        focus_ring,
    },
    typography::label,
};
use crate::{alias, headless::motion::QUICK_MS};

/// The look of a [`CheckboxGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckboxGroupVariant {
    /// A column of boxes under the group's name.
    #[default]
    Default,
    /// Framed cells in a row, each its name uppercased and a monospace detail (CheckCard).
    Card,
    /// The name as a box of its own that checks or clears every item and shows mixed between, the items indented under it (TriStateCheckbox).
    Nested,
}

/// The props of [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxGroupProps {
    /// The group's name; the nested look makes it the parent box.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The items, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// One detail per item, in the same order, shown by the card look.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The checked items, in the options' order; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<CheckboxGroupVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`CheckboxGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxGroupEvent {
    /// The checked items as they would be, in the options' order.
    Change(Vec<SharedString>),
}

/// How much of the set is checked: none, some (mixed) or all.
pub(crate) fn coverage(options: &[SharedString], value: &[SharedString]) -> (bool, bool) {
    let some = options.iter().any(|o| value.contains(o));
    let all = !options.is_empty() && options.iter().all(|o| value.contains(o));
    (all, some && !all)
}

/// Each item is its own Tab stop (NSH's checkbox: Space toggles).
#[component]
pub fn CheckboxGroup(props: CheckboxGroupProps, cx: Scope<CheckboxGroupEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = props.variant.get_untracked();
    let press = move |item: SharedString| {
        cx.emit(CheckboxGroupEvent::Change(flip(
            &props.options.get_untracked(),
            &props.value.get_untracked(),
            &item,
        )))
    };
    let item = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || props.value.get().contains(&item.get());
        if variant != CheckboxGroupVariant::Card {
            return check_row(
                move || item.get(),
                on,
                || false,
                props.size,
                props.disabled,
                move |_| press(item.get_untracked()),
            )
            .into_element();
        }
        let text_size = move || px(metrics(props.size.get()).1);
        nsh_base::checkbox()
            .checked(on)
            .disabled(props.disabled)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |_: &bool| press(item.get_untracked()))
            .flex_col()
            .gap(px(8.0))
            .min_w(px(120.0))
            .p(SPACE_SMALL)
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || {
                if on() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
            .transition_colors()
            .duration(QUICK_MS)
            .focus(focus_ring)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(mark(on, || false, props.size))
                    .child(
                        text(move || item.get())
                            .font_family(FONT_SANS.family)
                            .uppercase()
                            .font_weight(WEIGHT_LABEL)
                            .text_size(text_size)
                            .letter_spacing(
                                move || px(metrics(props.size.get()).1 * LABEL_TRACKING),
                            )
                            .text_color(move || theme().foreground),
                    ),
            )
            .child(
                text(move || {
                    props
                        .details
                        .get()
                        .get(index.get())
                        .cloned()
                        .unwrap_or_default()
                })
                .font_family(FONT_MONO.family)
                .text_size(px(12.0))
                .text_color(move || theme().muted_foreground),
            )
            .into_element()
    };
    let items = view()
        .gap(if variant == CheckboxGroupVariant::Card {
            px(12.0)
        } else {
            SPACE_SMALL
        })
        .pl(if variant == CheckboxGroupVariant::Nested {
            px(28.0)
        } else {
            px(0.0)
        })
        .child(each(move || props.options.get(), |o| o.clone(), item));
    let items = if variant == CheckboxGroupVariant::Card {
        items.flex_row().flex_wrap()
    } else {
        items.flex_col()
    };
    let head = if variant == CheckboxGroupVariant::Nested {
        let covered = move || coverage(&props.options.get(), &props.value.get());
        check_row(
            spoken,
            move || covered().0,
            move || covered().1,
            props.size,
            props.disabled,
            move |all| {
                cx.emit(CheckboxGroupEvent::Change(if all {
                    props.options.get_untracked()
                } else {
                    Vec::new()
                }))
            },
        )
        .into_element()
    } else {
        label(props.label).into_element()
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(spoken)
        .child(head)
        .child(items)
}

alias!(
    CheckboxGroup,
    CheckboxGroupVariant::Card,
    #[doc = "Framed cells, each a name and a monospace detail, any number checked."]
    CheckCard
);

alias!(
    CheckboxGroup,
    CheckboxGroupVariant::Nested,
    #[doc = "A parent box over its items: checked, clear, or mixed between."]
    TriStateCheckbox
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parent_reads_all_some_or_none() {
        let options: Vec<SharedString> = ["Kick", "Snare"].map(Into::into).to_vec();
        assert_eq!(coverage(&options, &[]), (false, false));
        assert_eq!(coverage(&options, &["Kick".into()]), (false, true));
        assert_eq!(coverage(&options, &options), (true, false));
    }
}
