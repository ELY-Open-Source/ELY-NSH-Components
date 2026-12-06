//! Tree: an outline of folders and items; the arrows move, Right and Left open and close, Return acts on an item.

use nsh_base::{SelectValue, TreeEntry, TreeItem};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    tokens::{SPACE_SMALL, Size},
    tree_select::row,
    typography::label,
};

/// The look of a [`Tree`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TreeVariant {
    /// Labels in the grotesk.
    #[default]
    Default,
    /// Labels in monospace, for paths and files.
    Mono,
}

/// The props of [`Tree`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeProps {
    /// The name above it, uppercased; also what screen readers call the tree.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Folders hold items; leaves are what the app acts on.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The selected item's `id`, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The folders open at first.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreeVariant>,
    /// Small, default or large rows.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No row takes presses or keys; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Tree`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeEvent {
    /// Another item was selected: its `id`.
    Change(SharedString),
    /// The user acted on an item (Return on a leaf, a double press): its `id`.
    Action(SharedString),
}

/// The row classes: 32, 36 or 40 pt rows on a desktop, 44 pt on touch.
fn rows(size: Size, desktop: bool) -> &'static str {
    match (desktop, size) {
        (false, _) => {
            "h-11 rounded-sm text-muted-foreground transition-colors duration-120 selected:text-foreground disabled:opacity-50"
        }
        (true, Size::Small) => {
            "h-8 rounded-sm text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground disabled:opacity-50"
        }
        (true, Size::Default) => {
            "h-9 rounded-sm text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground disabled:opacity-50"
        }
        (true, Size::Large) => {
            "h-10 rounded-sm text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground disabled:opacity-50"
        }
    }
}

/// NSH's tree with its keys and screen-reader outline; rows indent by depth, the selected item carries the accent mark.
#[component]
pub fn Tree(props: TreeProps, cx: Scope<TreeEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let mono = props.variant.get_untracked() == TreeVariant::Mono;
    let outline = nsh_base::tree()
        .items(props.items)
        .default_expanded(props.default_expanded)
        .selected(move || {
            let at = props.value.get();
            SelectValue::Controlled((!at.is_empty()).then_some(at))
        })
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .item_class(move || Some(SharedString::from(rows(props.size.get(), desktop))))
        .render_item(move |entry: &TreeEntry| {
            let mine = entry.id.clone();
            let current = computed(move || props.value.get() == mine);
            row(entry.clone(), move || current.get(), mono)
        })
        .flex_1()
        .min_h(px(240.0))
        .on_selected_change(move |id: &SharedString| cx.emit(TreeEvent::Change(id.clone())))
        .on_action(move |id: &SharedString| cx.emit(TreeEvent::Action(id.clone())));
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(outline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_rows_are_44pt_whatever_the_size() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert!(rows(size, false).starts_with("h-11 "));
        }
        assert!(rows(Size::Small, true).starts_with("h-8 "));
    }
}
