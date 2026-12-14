//! 0759 StocktakeReport: the result of a full count: counted, variance and value adrift as readings, accuracy on a ring, the biggest variances in a table, and approval held to post. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, HoldButtonVariant, KpiStripVariant, PanelVariant, ProgressRingVariant, Size, StackVariant, data_table, hold_button, kpi_strip, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StocktakeReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StocktakeReportProps {
    /// Locations counted, units adrift and value adrift.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Locations counted right, 0 to 100.
    #[prop(default)]
    pub accuracy: Prop<f64>,
    /// The variances: SKU, system, counted, difference.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A tick or segment ring.
    #[prop(default)]
    pub variant: Prop<StocktakeReportVariant>,
}

/// The looks of [`StocktakeReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StocktakeReportVariant {
    /// A tick ring.
    #[default]
    Ticks,
    /// A segment ring.
    Segments,
}

/// What a [`StocktakeReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StocktakeReportEvent {
    /// A variance was opened.
    #[args(variance)]
    Open(u32),
    /// The count was approved.
    Approve,
}

/// the result of a full count: counted, variance and value adrift as readings, accuracy on a ring, the biggest variances in a table, and approval held to post.
#[component]
pub fn StocktakeReport(props: StocktakeReportProps, cx: Scope<StocktakeReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::ST_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            progress_ring().label(copy::ST_ACCURACY()).value(props.accuracy).format(copy::ST_FORMAT()).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { StocktakeReportVariant::Ticks => ProgressRingVariant::Ticks, StocktakeReportVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            kpi_strip().label(copy::ST_READINGS()).items(split(copy::ST_NAMES())).values(props.values).variant(KpiStripVariant::Strip)
                        )
                )
                .child(
                    data_table().label(copy::ST_VARIANCES()).columns(split(copy::ST_COLUMNS())).rows(props.rows).empty(copy::ST_EMPTY()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(StocktakeReportEvent::Open(*i)))
                )
                .child(
                    hold_button().label(copy::ST_APPROVE()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(StocktakeReportEvent::Approve))
                )
        })
    })
}
