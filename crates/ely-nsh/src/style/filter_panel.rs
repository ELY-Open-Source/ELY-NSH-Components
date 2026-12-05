//! FilterPanel: groups of filter checkboxes edited as a draft; Apply sends the draft, Reset clears it.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    checkbox_group::checkbox_group,
    stack::space,
    tokens::{SPACE_SMALL, Size},
};
use crate::copy;

/// The props of [`FilterPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterPanelProps {
    /// What screen readers say for the panel.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The groups' names, in order.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// How many options each group takes, in order, from `options`.
    #[prop(default)]
    pub sizes: Prop<Vec<u32>>,
    /// Every group's options, one group after another.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The filters applied.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The checkboxes' and buttons' size, and the gap between groups.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Nothing takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FilterPanel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterPanelEvent {
    /// Apply was pressed: the filters on.
    Apply(Vec<SharedString>),
}

/// Each group's options: `sizes` cut `options` in order; a group past the options is empty.
pub(crate) fn slices(options: &[SharedString], sizes: &[u32]) -> Vec<Vec<SharedString>> {
    let mut start = 0;
    sizes
        .iter()
        .map(|n| {
            let end = (start + *n as usize).min(options.len());
            let part = options[start.min(end)..end].to_vec();
            start = end;
            part
        })
        .collect()
}

/// The draft follows the app's `value` until edited; a group's change replaces only that group's options in it.
#[component]
pub fn FilterPanel(props: FilterPanelProps, cx: Scope<FilterPanelEvent>) -> impl IntoElement {
    let draft = signal(props.value.get_untracked());
    effect(move || {
        let applied = props.value.get();
        untracked(|| draft.set(applied));
    });
    let group = move |at: usize| {
        let own = move || {
            props
                .options
                .with(|o| props.sizes.with(|s| slices(o, s)))
                .get(at)
                .cloned()
                .unwrap_or_default()
        };
        checkbox_group()
            .label(move || {
                props
                    .groups
                    .with(|g| g.get(at).cloned().unwrap_or_default())
            })
            .options(own)
            .value(move || {
                let own = own();
                draft.with(|d| {
                    d.iter()
                        .filter(|v| own.contains(v))
                        .cloned()
                        .collect::<Vec<_>>()
                })
            })
            .size(props.size)
            .disabled(props.disabled)
            .on_change(move |next: &Vec<SharedString>| {
                let own = own();
                draft.update(|d| {
                    d.retain(|v| !own.contains(v));
                    d.extend(next.iter().cloned());
                });
            })
    };
    view()
        .flex_col()
        .gap(move || space(props.size.get()))
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(
            move || (0..props.groups.with(Vec::len)).collect::<Vec<_>>(),
            |at| *at,
            move |at: ReadSignal<usize>, _: ReadSignal<usize>| group(at.get_untracked()),
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_end()
                .gap(SPACE_SMALL)
                .child(
                    button()
                        .label(SharedString::from(copy::FILTER_RESET))
                        .variant(ButtonVariant::Ghost)
                        .size(props.size)
                        .disabled(props.disabled)
                        .on_press(move || draft.set(Vec::new())),
                )
                .child(
                    button()
                        .label(SharedString::from(copy::FILTER_APPLY))
                        .variant(ButtonVariant::Primary)
                        .size(props.size)
                        .disabled(props.disabled)
                        .on_press(move || cx.emit(FilterPanelEvent::Apply(draft.get_untracked()))),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_cut_the_options_in_order() {
        let o: Vec<SharedString> = ["a", "b", "c", "d"].map(SharedString::from).to_vec();
        assert_eq!(slices(&o, &[1, 3]), [vec![o[0].clone()], o[1..].to_vec()]);
        assert_eq!(slices(&o, &[3, 3]), [o[..3].to_vec(), o[3..].to_vec()]);
        assert_eq!(slices(&o, &[4, 2]), [o.clone(), vec![]]);
    }
}
