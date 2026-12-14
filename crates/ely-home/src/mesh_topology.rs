//! 1605 MeshTopology: the mesh network as an outline: the hub, the routers under it, and the devices under each, with link quality and hops. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, StackVariant, TreeTableVariant, heading, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MeshTopology`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MeshTopologyProps {
    /// The nodes in outline order: name, link quality and hops.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each node's depth: 0 the hub.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// A table or outline.
    #[prop(default)]
    pub variant: Prop<MeshTopologyVariant>,
}

/// The looks of [`MeshTopology`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MeshTopologyVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`MeshTopology`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MeshTopologyEvent {
    /// A node was picked.
    #[args(index)]
    Select(u32),
}

/// the mesh network as an outline: the hub, the routers under it, and the devices under each, with link quality and hops.
#[component]
pub fn MeshTopology(props: MeshTopologyProps, cx: Scope<MeshTopologyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::MT_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    tree_table().label(copy::MT_TITLE()).columns(split(copy::MT_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { MeshTopologyVariant::Table => TreeTableVariant::Table, MeshTopologyVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(MeshTopologyEvent::Select(*i)))
                )
        })
    })
}
