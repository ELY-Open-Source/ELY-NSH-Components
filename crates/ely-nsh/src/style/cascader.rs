//! Cascader: one leaf of a tree, reached level by level in side-by-side columns.

use std::f32::consts::FRAC_PI_2;

use nsh_base::{PopoverEvent, TreeItem, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_target,
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    select::trigger,
    tokens::{FONT_SANS, LINE, SPACE_SMALL, Size, WEIGHT_BODY, focus_ring},
    tree_select::path,
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The look of a [`Cascader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CascaderVariant {
    /// The trigger shows the leaf's whole path, `/` between levels.
    #[default]
    Default,
    /// The trigger shows the leaf's label alone.
    Leaf,
}

/// The props of [`Cascader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CascaderProps {
    /// The name above it, uppercased; also what screen readers call the choice.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tree: folders open the next column, leaves are the choices.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen leaf's `id`, empty for none; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CascaderVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Cascader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CascaderEvent {
    /// Another leaf was chosen: its `id`.
    Change(SharedString),
}

/// The columns shown for the opened folders `trail`: the top level, then each opened folder's items.
pub(crate) fn columns(items: &[TreeItem], trail: &[SharedString]) -> Vec<Vec<TreeItem>> {
    let mut shown = vec![items.to_vec()];
    for id in trail {
        let Some(folder) = shown.last().and_then(|c| c.iter().find(|i| &i.id == id)) else {
            break;
        };
        if folder.children.is_empty() {
            break;
        }
        let next = folder.children.clone();
        shown.push(next);
    }
    shown
}

/// Folders open their column to the right; on phones only the deepest column shows, with Back above it.
#[component]
pub fn Cascader(props: CascaderProps, cx: Scope<CascaderEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let open = signal(false);
    let trail = signal(Vec::<SharedString>::new());
    let desktop = is_desktop();
    let shown = move || {
        let labels = path(&props.items.get(), &props.value.get());
        match (labels.last(), props.variant.get()) {
            (None, _) => SharedString::from(copy::NONE),
            (Some(leaf), CascaderVariant::Leaf) => leaf.clone(),
            (Some(_), CascaderVariant::Default) => labels.join(" / ").into(),
        }
    };
    let face = trigger(
        shown,
        move || props.value.get().is_empty(),
        || false,
        || false,
        props.size,
        props.disabled,
    )
    .accessibility_label(move || Some(spoken()));
    let pick = move |depth: usize, item: TreeItem| {
        if item.children.is_empty() {
            cx.emit(CascaderEvent::Change(item.id.clone()));
            open.set(false);
            trail.set(Vec::new());
        } else {
            trail.update(|t| {
                t.truncate(depth);
                t.push(item.id.clone());
            });
        }
    };
    let entry = move |depth: usize, item: TreeItem| {
        let id = item.id.clone();
        let on_trail = {
            let id = id.clone();
            move || trail.get().get(depth) == Some(&id)
        };
        let folder = !item.children.is_empty();
        let name = item.label.clone();
        let face = nsh_base::button()
            .accessibility_label(Some(name.clone()))
            .on_press(move |_: &()| pick(depth, item.clone()))
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .h(px(36.0))
            .px(px(12.0))
            .rounded(px(4.0))
            .bg(move || {
                if on_trail() {
                    theme().muted
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(
                text(name)
                    .flex_1()
                    .font_family(FONT_SANS.family)
                    .font_weight(WEIGHT_BODY)
                    .text_size(px(14.0))
                    .text_color(move || theme().foreground),
            )
            .child(if folder {
                Some(
                    canvas(move || {
                        paint(Glyph::ChevronDown, 12.0, resolve(theme().muted_foreground))
                    })
                    .size(px(12.0))
                    .rotate(Radians(-FRAC_PI_2)),
                )
            } else {
                None
            });
        touch_target(face)
    };
    let column = move |depth: usize, items: Vec<TreeItem>| {
        view()
            .flex_col()
            .min_w(px(160.0))
            .p(px(4.0))
            .border_l(if depth == 0 { px(0.0) } else { LINE })
            .border_color(move || theme().border)
            .children(
                items
                    .into_iter()
                    .map(move |i| entry(depth, i))
                    .collect::<Vec<_>>(),
            )
    };
    let back = move || {
        nsh_base::button()
            .accessibility_label(Some(SharedString::from(copy::BACK)))
            .on_press(move |_: &()| {
                trail.update(|t| {
                    t.pop();
                })
            })
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .h(px(44.0))
            .px(px(12.0))
            .focus(focus_ring)
            .child(
                canvas(move || paint(Glyph::ChevronDown, 12.0, resolve(theme().muted_foreground)))
                    .size(px(12.0))
                    .rotate(Radians(FRAC_PI_2)),
            )
            .child(
                text(copy::BACK)
                    .uppercase()
                    .text_size(px(12.0))
                    .text_color(move || theme().muted_foreground),
            )
    };
    let panel = move || {
        let all = columns(&props.items.get(), &trail.get());
        let deepest = all.len() - 1;
        let shown: Vec<_> = all
            .into_iter()
            .enumerate()
            .filter(|(depth, _)| desktop || *depth == deepest)
            .map(|(depth, items)| column(depth, items))
            .collect();
        view().flex_row().children(shown)
    };
    let content = view()
        .flex_col()
        .child(if desktop {
            None
        } else {
            Some(when(move || !trail.get().is_empty(), back))
        })
        .child(dynamic(panel));
    let popover = nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |event: &PopoverEvent| {
            if let PopoverEvent::OpenChange(now, _) = event {
                open.set(*now);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(
            "border border-border bg-popover rounded-lg",
        )))
        .trigger(face)
        .child(content);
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
            TreeItem::new("drums", "Drums").child(TreeItem::new("kick", "Kick")),
            TreeItem::new("synths", "Synths")
                .child(TreeItem::new("lead", "Lead"))
                .child(TreeItem::new("pad", "Pad")),
        ]
    }

    #[test]
    fn each_opened_folder_adds_its_column() {
        assert_eq!(columns(&tree(), &[]).len(), 1);
        let shown = columns(&tree(), &["synths".into()]);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[1].len(), 2);
        assert_eq!(columns(&tree(), &["synths".into(), "lead".into()]).len(), 2);
        assert_eq!(columns(&tree(), &["nowhere".into()]).len(), 1);
    }
}
