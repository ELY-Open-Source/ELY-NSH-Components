//! TreeSelect: one leaf of a tree, picked from an expanding outline under the trigger.

use nsh_base::{PopoverEvent, SelectValue, TreeApi, TreeEntry, TreeItem, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    select::trigger,
    tokens::{FONT_MONO, FONT_SANS, SPACE_SMALL, Size, WEIGHT_BODY},
    typography::label,
};
use crate::copy;

/// The look of a [`TreeSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TreeSelectVariant {
    /// A hairline frame showing the leaf's label.
    #[default]
    Default,
    /// An underline showing the leaf's whole path in monospace, `/` between levels.
    Path,
}

/// The props of [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeSelectProps {
    /// The name above it, uppercased; also what screen readers call the choice.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tree: folders hold items, leaves are the choices.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen leaf's `id`, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreeSelectVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeSelectEvent {
    /// Another leaf was chosen: its `id`.
    Change(SharedString),
}

/// The labels from the top down to the item of `id`, empty when no item has it.
pub(crate) fn path(items: &[TreeItem], id: &str) -> Vec<SharedString> {
    for item in items {
        if item.id == id {
            return vec![item.label.clone()];
        }
        let below = path(&item.children, id);
        if !below.is_empty() {
            return [vec![item.label.clone()], below].concat();
        }
    }
    Vec::new()
}

/// Whether the item of `id` holds items (a folder is opened, not chosen).
pub(crate) fn is_folder(items: &[TreeItem], id: &str) -> bool {
    items
        .iter()
        .any(|i| (i.id == id && !i.children.is_empty()) || is_folder(&i.children, id))
}

/// A row of the outline filling its item: indented by depth, a chevron before folders, an accent mark on the current value.
pub(crate) fn row(
    entry: TreeEntry,
    current: impl Fn() -> bool + Copy + 'static,
    mono: bool,
) -> View {
    view()
        .flex_row()
        .flex_1()
        .self_stretch()
        .items_center()
        .gap(px(8.0))
        .pl(px(12.0 + entry.depth as f32 * 16.0))
        .pr(px(12.0))
        .child(
            canvas(move || {
                let glyph = if entry.folder {
                    Glyph::ChevronDown
                } else {
                    Glyph::Minus
                };
                paint(glyph, 12.0, resolve(theme().muted_foreground))
            })
            .size(px(12.0)),
        )
        .child(
            text(entry.label)
                .flex_1()
                .font_family(if mono {
                    FONT_MONO.family
                } else {
                    FONT_SANS.family
                })
                .font_weight(WEIGHT_BODY),
        )
        .child(when(current, || {
            view().size(px(4.0)).bg(move || theme().primary)
        }))
}

/// Opens an outline that takes the focus. Desktop: the arrows move a highlight, Return or a press on a leaf chooses. Touch: nothing stays selected, so any tap on a leaf reports and chooses.
#[component]
pub fn TreeSelect(props: TreeSelectProps, cx: Scope<TreeSelectEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let open = signal(false);
    let focus_pending = signal(false);
    let path_look = move || props.variant.get() == TreeSelectVariant::Path;
    let shown = move || {
        let labels = path(&props.items.get(), &props.value.get());
        match (labels.last(), path_look()) {
            (None, _) => SharedString::from(copy::NONE),
            (Some(leaf), false) => leaf.clone(),
            (Some(_), true) => labels.join(" / ").into(),
        }
    };
    let face = trigger(
        shown,
        move || props.value.get().is_empty(),
        path_look,
        path_look,
        props.size,
        props.disabled,
    )
    .accessibility_label(move || Some(spoken()));
    let highlight = signal(SharedString::default());
    let choose = move |id: &SharedString| {
        if !is_folder(&props.items.get_untracked(), id) {
            cx.emit(TreeSelectEvent::Change(id.clone()));
            open.set(false);
        }
    };
    let outline_ref = component_ref::<nsh_base::Tree>();
    let outline = nsh_base::tree()
        .component_ref(&outline_ref)
        .items(props.items)
        .selected(move || {
            let at = highlight.get();
            SelectValue::Controlled((is_desktop() && !at.is_empty()).then_some(at))
        })
        .accessibility_label(move || Some(spoken()))
        .item_class(Some(SharedString::from(if is_desktop() {
            "h-9 rounded-sm text-muted-foreground transition-colors duration-120 focus:bg-muted selected:text-foreground"
        } else {
            "h-11 rounded-sm text-muted-foreground transition-colors duration-120"
        })))
        .render_item(move |entry: &TreeEntry| {
            let id = entry.id.clone();
            let mine = entry.id.clone();
            let current = computed(move || props.value.get() == mine);
            let face = row(entry.clone(), move || current.get(), false);
            if entry.folder { face } else { face.on_press(move || choose(&id)) }
        })
        .h(px(240.0))
        .min_w(px(240.0))
        .on_selected_change(move |id: &SharedString| {
            if is_desktop() {
                highlight.set(id.clone());
            } else {
                choose(id);
            }
        })
        .on_action(move |id: &SharedString| choose(id));
    let popover = nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(now, _) = event {
                open.set(*now);
                focus_pending.set(*now);
                let value = props.value.get_untracked();
                let first = props.items.get_untracked().first().map(|i| i.id.clone());
                highlight.set(if value.is_empty() { first.unwrap_or_default() } else { value });
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(
            "p-1 border border-border bg-popover rounded-lg",
        )))
        .trigger(face)
        .child(view().child(outline).on_layout(move |_: &Bounds<Points>| {
            if !focus_pending.get_untracked() {
                return;
            }
            focus_pending.set(false);
            match outline_ref.api::<TreeApi>() {
                Some(api) => api.focus(),
                None => log::error!(target: "ely_nsh::tree_select", "the outline laid out without its tree"),
            }
        }));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(popover)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<TreeItem> {
        vec![
            TreeItem::new("drums", "Drums").child(TreeItem::new("drums/kick", "kick.wav")),
            TreeItem::new("synths", "Synths").child(TreeItem::new("synths/pad", "pad.wav")),
        ]
    }

    #[test]
    fn a_leaf_reads_as_its_path_and_folders_are_not_choices() {
        assert_eq!(path(&tree(), "synths/pad"), ["Synths", "pad.wav"]);
        assert!(path(&tree(), "nowhere").is_empty());
        assert!(is_folder(&tree(), "drums"));
        assert!(!is_folder(&tree(), "drums/kick"));
    }
}
