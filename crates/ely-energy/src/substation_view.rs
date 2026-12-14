//! 2300 SubstationView: a substation at a glance: its readings in a strip and its bays and equipment in an outline to open. (compose df1b3680)

use ely_nsh_base::{KpiStripVariant, PanelVariant, TreeTableVariant, kpi_strip, panel, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubstationView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubstationViewProps {
    /// The substation.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Power, reactive power, voltage and frequency.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Each bay or device: name, state and load.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each row's depth: 0 for a bay, 1 for its devices.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<SubstationViewVariant>,
}

/// The looks of [`SubstationView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubstationViewVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`SubstationView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubstationViewEvent {
    /// A row was opened.
    #[args(row)]
    Open(u32),
}

/// a substation at a glance: its readings in a strip and its bays and equipment in an outline to open.
#[component]
pub fn SubstationView(props: SubstationViewProps, cx: Scope<SubstationViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.name).meta(copy::SV_META()).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::SV_READINGS()).items(split(copy::SV_ITEMS())).values(props.readings).variant(KpiStripVariant::Strip)
                )
                .child(
                    tree_table().label(copy::SV_BAYS()).columns(split(copy::SV_COLUMNS())).rows(props.rows).depths(props.depths)
                        .variant(Prop::bind(move || match props.variant.get() { SubstationViewVariant::Table => TreeTableVariant::Table, SubstationViewVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(SubstationViewEvent::Open(*i)))
                )
        })
    })
}
