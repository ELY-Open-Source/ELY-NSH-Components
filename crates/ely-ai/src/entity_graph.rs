//! 2580 EntityGraph: entities and how they relate: a search, the entities plotted by kind and how linked they are, and each relation as subject, relation and object. (compose 56501100)

use ely_nsh_base::{DataTableVariant, ScatterChartVariant, Size, StackVariant, data_table, scatter_chart, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EntityGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EntityGraphProps {
    /// The entity kinds.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each entity: kind, x, y, links.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each relation: subject, relation, object.
    #[prop(default)]
    pub relations: Prop<Vec<Vec<SharedString>>>,
    /// Bubbles or points.
    #[prop(default)]
    pub variant: Prop<EntityGraphVariant>,
}

/// The looks of [`EntityGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EntityGraphVariant {
    /// Bubbles.
    #[default]
    Bubble,
    /// Points.
    Scatter,
}

/// What a [`EntityGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EntityGraphEvent {
    /// A relation was opened.
    #[args(relation)]
    Open(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// entities and how they relate: a search, the entities plotted by kind and how linked they are, and each relation as subject, relation and object.
#[component]
pub fn EntityGraph(props: EntityGraphProps, cx: Scope<EntityGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::EG_SEARCH()).placeholder(copy::EG_HINT()).clear(copy::EG_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(EntityGraphEvent::Search(q.clone())))
                )
                .child(
                    scatter_chart().label(copy::EG_MAP()).series(props.kinds).points(props.points).units(split(copy::EG_AXES()))
                        .variant(Prop::bind(move || match props.variant.get() { EntityGraphVariant::Bubble => ScatterChartVariant::Bubble, EntityGraphVariant::Scatter => ScatterChartVariant::Scatter }))
                )
                .child(
                    data_table().label(copy::EG_TABLE()).columns(split(copy::EG_COLUMNS())).rows(props.relations).empty(copy::EG_EMPTY()).sort(copy::EG_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(EntityGraphEvent::Open(*i)))
                )
        })
    })
}
