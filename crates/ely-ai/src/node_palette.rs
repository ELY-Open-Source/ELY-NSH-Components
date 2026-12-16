//! 2604 NodePalette: the nodes to add: a search, and the node kinds grouped by category, each added to the board when picked. (compose 20975926)

use ely_nsh_base::{SideBarVariant, Size, StackVariant, search_field, side_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NodePalette`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NodePaletteProps {
    /// The categories.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The node kinds.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// Each node's category.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// A panel or ink.
    #[prop(default)]
    pub variant: Prop<NodePaletteVariant>,
}

/// The looks of [`NodePalette`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NodePaletteVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// What a [`NodePalette`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodePaletteEvent {
    /// A node was added.
    #[args(node)]
    Add(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the nodes to add: a search, and the node kinds grouped by category, each added to the board when picked.
#[component]
pub fn NodePalette(props: NodePaletteProps, cx: Scope<NodePaletteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::NP_SEARCH()).placeholder(copy::NP_HINT()).clear(copy::NP_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(NodePaletteEvent::Search(q.clone())))
                )
                .child(
                    side_bar().label(copy::NP_TITLE()).sections(props.groups).items(props.nodes).members(props.members).current(u32::MAX).toggle(split(copy::NP_TOGGLE())).footer(copy::NP_FOOTER())
                        .variant(Prop::bind(move || match props.variant.get() { NodePaletteVariant::Panel => SideBarVariant::Panel, NodePaletteVariant::Ink => SideBarVariant::Ink }))
                        .on_navigate(move |i: &u32| cx.emit(NodePaletteEvent::Add(*i)))
                )
        })
    })
}
