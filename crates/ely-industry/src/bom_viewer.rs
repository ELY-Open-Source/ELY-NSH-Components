//! 2231 BomViewer: a bill of materials: the product and its revision, the parts nested by assembly with quantity and unit, and how many lines it holds. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, HeadingVariant, StackVariant, TreeTableVariant, caption, heading, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BomViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BomViewerProps {
    /// The product.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// The revision.
    #[prop(default)]
    pub revision: Prop<SharedString>,
    /// Each line: part, quantity, unit.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each line's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<BomViewerVariant>,
}

/// The looks of [`BomViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BomViewerVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`BomViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BomViewerEvent {
    /// A line was opened.
    #[args(line)]
    Open(u32),
}

/// a bill of materials: the product and its revision, the parts nested by assembly with quantity and unit, and how many lines it holds.
#[component]
pub fn BomViewer(props: BomViewerProps, cx: Scope<BomViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.product).index(props.revision).variant(HeadingVariant::Title)
                )
                .child(
                    tree_table().label(copy::BV_TITLE()).columns(split(copy::BV_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { BomViewerVariant::Table => TreeTableVariant::Table, BomViewerVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(BomViewerEvent::Open(*i)))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::BV_LINES().replace("{n}", &props.rows.with(|r| r.len()).to_string()))))
                )
        })
    })
}
