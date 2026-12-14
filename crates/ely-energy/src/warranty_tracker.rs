//! 2352 WarrantyTracker: the battery warranty: its terms, and how much of the warranted years, cycles and throughput are used, each on a bar. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, ProgressBarVariant, StackVariant, description_list, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WarrantyTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WarrantyTrackerProps {
    /// Start, end, health floor and supplier.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Years, cycles and throughput used, in percent.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// A fill, cells or a scan.
    #[prop(default)]
    pub variant: Prop<WarrantyTrackerVariant>,
}

/// The looks of [`WarrantyTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WarrantyTrackerVariant {
    /// A fill.
    #[default]
    Fill,
    /// Cells.
    Cells,
    /// A scan.
    Scan,
}

/// the battery warranty: its terms, and how much of the warranted years, cycles and throughput are used, each on a bar.
#[component]
pub fn WarrantyTracker(props: WarrantyTrackerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(split(copy::WT_LIMITS()).into_iter().enumerate().map(move |(i, l)|
              progress_bar().label(l).value(props.used.with(|u| u.get(i).copied().unwrap_or(0.0))).format(copy::WT_FORMAT())
                .variant(match props.variant.get() { WarrantyTrackerVariant::Fill => ProgressBarVariant::Fill, WarrantyTrackerVariant::Cells => ProgressBarVariant::Cells, WarrantyTrackerVariant::Scan => ProgressBarVariant::Scan }).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::WT_TITLE()).terms(split(copy::WT_TERMS())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    bars
                )
        })
    })
}
