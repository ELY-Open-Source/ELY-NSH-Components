//! 0556 CreditReportSummary: a credit report at a glance: accounts, utilisation, late payments and inquiries in a strip, the score's factors on a radar, the accounts in a table. (compose e926d1c2)

use ely_nsh_base::{DataTableVariant, KpiStripVariant, PanelVariant, RadarChartVariant, Size, data_table, kpi_strip, panel, radar_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditReportSummary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditReportSummaryProps {
    /// Open accounts, utilisation, late payments and hard inquiries, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Each factor's standing, 0 to 100.
    #[prop(default)]
    pub factors: Prop<Vec<f64>>,
    /// Lender, type, balance and status per account.
    #[prop(default)]
    pub accounts: Prop<Vec<Vec<SharedString>>>,
    /// Filled or outlined radar.
    #[prop(default)]
    pub variant: Prop<CreditReportSummaryVariant>,
}

/// The looks of [`CreditReportSummary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditReportSummaryVariant {
    /// A filled radar.
    #[default]
    Filled,
    /// An outlined radar.
    Outline,
}

/// What a [`CreditReportSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CreditReportSummaryEvent {
    /// An account was opened.
    #[args(index)]
    Select(u32),
}

/// a credit report at a glance: accounts, utilisation, late payments and inquiries in a strip, the score's factors on a radar, the accounts in a table.
#[component]
pub fn CreditReportSummary(props: CreditReportSummaryProps, cx: Scope<CreditReportSummaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CR_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::CR_FIGURES()).items(split(copy::CR_FIGURE_NAMES())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    radar_chart().label(copy::CR_FACTORS()).axes(split(copy::CR_AXES())).series(split(copy::CR_SERIES())).values(Prop::bind(move || vec![props.factors.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { CreditReportSummaryVariant::Filled => RadarChartVariant::Filled, CreditReportSummaryVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    data_table().label(copy::CR_ACCOUNTS()).columns(split(copy::CR_COLUMNS())).rows(props.accounts).empty(copy::CR_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(CreditReportSummaryEvent::Select(*i)))
                )
        })
    })
}
