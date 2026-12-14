//! 1749 DeparturesBoard: a station's departure board: the next departures scrolling on a dot matrix over a table of line, destination, due time and platform. (compose f117ead0)

use ely_nsh_base::{BadgeVariant, DataTableVariant, DotMatrixDisplayVariant, HeadingVariant, StackVariant, badge, data_table, dot_matrix_display, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeparturesBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeparturesBoardProps {
    /// The station's name.
    #[prop(default)]
    pub station: Prop<SharedString>,
    /// Each departure: line, destination, due and platform.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<DeparturesBoardVariant>,
}

/// The looks of [`DeparturesBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeparturesBoardVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// What a [`DeparturesBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeparturesBoardEvent {
    /// A departure was picked.
    #[args(row)]
    Select(u32),
}

/// a station's departure board: the next departures scrolling on a dot matrix over a table of line, destination, due time and platform.
#[component]
pub fn DeparturesBoard(props: DeparturesBoardProps, cx: Scope<DeparturesBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.station).variant(HeadingVariant::Display)
                        )
                        .child(
                            badge().label(copy::DB_LIVE()).variant(BadgeVariant::Live)
                        )
                )
                .child(
                    dot_matrix_display().label(copy::DB_NEXT()).messages(Prop::bind(move || props.rows.get().iter().map(|r| SharedString::from(r.iter().take(3).map(|c| c.to_uppercase()).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>())).value(Prop::bind(move || shown.get()))
                        .variant(Prop::bind(move || match props.variant.get() { DeparturesBoardVariant::Ink => DotMatrixDisplayVariant::Ink, DeparturesBoardVariant::Paper => DotMatrixDisplayVariant::Paper }))
                        .on_change(move |i: &u32| shown.set(*i))
                )
                .child(
                    data_table().label(copy::DB_TITLE()).columns(split(copy::DB_COLUMNS())).rows(props.rows).empty(copy::DB_EMPTY()).sort(copy::DB_SORT()).variant(DataTableVariant::Ledger)
                        .on_select(move |i: &u32| cx.emit(DeparturesBoardEvent::Select(*i)))
                )
        })
    })
}
