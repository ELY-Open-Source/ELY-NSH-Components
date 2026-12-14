//! 0429 InstitutionalHoldings: who owns the stock: the top holders' shares on a pie, each holder's position and quarter change in a table. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, PanelVariant, PieChartVariant, Size, data_table, panel, pie_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InstitutionalHoldings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InstitutionalHoldingsProps {
    /// Holder names, largest first.
    #[prop(default)]
    pub holders: Prop<Vec<SharedString>>,
    /// Percent held per holder.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// Holder, shares, value and change per holder.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Pie or donut.
    #[prop(default)]
    pub variant: Prop<InstitutionalHoldingsVariant>,
}

/// The looks of [`InstitutionalHoldings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InstitutionalHoldingsVariant {
    /// A pie.
    #[default]
    Pie,
    /// A ring.
    Donut,
}

/// who owns the stock: the top holders' shares on a pie, each holder's position and quarter change in a table.
#[component]
pub fn InstitutionalHoldings(props: InstitutionalHoldingsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::IH_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    pie_chart().label(copy::IH_TITLE()).slices(props.holders).values(props.shares).unit(copy::IH_UNIT()).total(copy::IH_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { InstitutionalHoldingsVariant::Pie => PieChartVariant::Pie, InstitutionalHoldingsVariant::Donut => PieChartVariant::Donut }))
                )
                .child(
                    data_table().label(copy::IH_TABLE()).columns(split(copy::IH_COLUMNS())).rows(props.rows).size(Size::Small).variant(DataTableVariant::Outline)
                )
        })
    })
}
