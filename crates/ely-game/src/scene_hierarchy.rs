//! 2170 SceneHierarchy: the scene's objects as an outline: each with its kind and whether it shows, children folded under parents, a filter, and a key to add an object. (compose d6285785)

use ely_nsh_base::{HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, TreeTableVariant, heading, icon_button, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SceneHierarchy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SceneHierarchyProps {
    /// Each object: name, kind, shown.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each object's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// A table or outline.
    #[prop(default)]
    pub variant: Prop<SceneHierarchyVariant>,
}

/// The looks of [`SceneHierarchy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SceneHierarchyVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`SceneHierarchy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SceneHierarchyEvent {
    /// An object was picked.
    #[args(object)]
    Pick(u32),
    /// Add was pressed.
    Add,
}

/// the scene's objects as an outline: each with its kind and whether it shows, children folded under parents, a filter, and a key to add an object.
#[component]
pub fn SceneHierarchy(props: SceneHierarchyProps, cx: Scope<SceneHierarchyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SH_TITLE()).variant(HeadingVariant::Section)
                                .index(Prop::bind(move || SharedString::from(copy::SH_COUNT().replace("{n}", &props.rows.with(|r| r.len()).to_string()))))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::SH_ADD()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(SceneHierarchyEvent::Add))
                        )
                )
                .child(
                    tree_table().label(copy::SH_TITLE()).columns(split(copy::SH_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { SceneHierarchyVariant::Table => TreeTableVariant::Table, SceneHierarchyVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(SceneHierarchyEvent::Pick(*i)))
                )
        })
    })
}
