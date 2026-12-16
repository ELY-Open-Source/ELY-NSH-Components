//! 2579 OntologyBrowser: an ontology: the path to the class open, the classes as an outline with their instances and properties, to open one. (compose 20975926)

use ely_nsh_base::{BreadcrumbVariant, StackVariant, TreeTableVariant, breadcrumb, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OntologyBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OntologyBrowserProps {
    /// The classes above the one open.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// Each class, in outline order.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Each class's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each class's instances.
    #[prop(default)]
    pub instances: Prop<Vec<SharedString>>,
    /// Each class's properties.
    #[prop(default)]
    pub properties: Prop<Vec<SharedString>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<OntologyBrowserVariant>,
}

/// The looks of [`OntologyBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OntologyBrowserVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`OntologyBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OntologyBrowserEvent {
    /// A class was opened.
    #[args(class_index)]
    Open(u32),
    /// A level of the path was opened.
    #[args(level)]
    Up(u32),
}

/// an ontology: the path to the class open, the classes as an outline with their instances and properties, to open one.
#[component]
pub fn OntologyBrowser(props: OntologyBrowserProps, cx: Scope<OntologyBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    breadcrumb().items(props.path).label(copy::OB_PATH()).expand(copy::OB_EXPAND()).variant(BreadcrumbVariant::Arrow).on_navigate(move |i: &u32| cx.emit(OntologyBrowserEvent::Up(*i)))
                )
                .child(
                    tree_table().label(copy::OB_TITLE()).columns(split(copy::OB_COLUMNS())).depths(props.depths)
                        .rows(Prop::bind(move || props.classes.with(|c| c.iter().enumerate().map(|(i, n)| vec![n.clone(), at(props.instances, i), at(props.properties, i)]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { OntologyBrowserVariant::Table => TreeTableVariant::Table, OntologyBrowserVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(OntologyBrowserEvent::Open(*i)))
                )
        })
    })
}
