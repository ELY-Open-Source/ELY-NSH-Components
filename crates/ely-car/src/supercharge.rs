//! 1707 Supercharge: a fast charge in progress: a ring of the charge, the power now in big digits, and the energy and cost so far. (compose eaaaed5c)

use ely_nsh_base::{KpiStripVariant, MonoReadoutVariant, ProgressRingVariant, Size, StackVariant, kpi_strip, mono_readout, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Supercharge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuperchargeProps {
    /// The charge, 0 to 100.
    #[prop(default)]
    pub charge: Prop<f64>,
    /// The power now, as shown.
    #[prop(default)]
    pub power: Prop<SharedString>,
    /// The energy added and the cost so far, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// A ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<SuperchargeVariant>,
}

/// The looks of [`Supercharge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuperchargeVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// a fast charge in progress: a ring of the charge, the power now in big digits, and the energy and cost so far.
#[component]
pub fn Supercharge(props: SuperchargeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::SC_CHARGE()).value(props.charge).format(copy::SC_PERCENT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { SuperchargeVariant::Ticks => ProgressRingVariant::Ticks, SuperchargeVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            mono_readout().label(copy::SC_POWER()).value(props.power).unit(copy::SC_UNIT()).places(3).variant(MonoReadoutVariant::Lcd).size(Size::Large)
                        )
                        .child(
                            kpi_strip().label(copy::SC_SESSION()).items(split(copy::SC_ITEMS())).values(props.figures).variant(KpiStripVariant::Ink)
                        )
                )
        })
    })
}
