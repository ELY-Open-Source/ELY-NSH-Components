//! 2366 HedgeBook: the hedge book: the share of exposure hedged in a ring, and each hedge with its instrument, tenor, volume and price, to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, ProgressRingVariant, Size, StackVariant, data_table, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HedgeBook`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HedgeBookProps {
    /// The share hedged, in percent.
    #[prop(default)]
    pub ratio: Prop<f64>,
    /// Each hedge: instrument, tenor, volume and price.
    #[prop(default)]
    pub hedges: Prop<Vec<Vec<SharedString>>>,
    /// Segments or ticks.
    #[prop(default)]
    pub variant: Prop<HedgeBookVariant>,
}

/// The looks of [`HedgeBook`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HedgeBookVariant {
    /// Segments.
    #[default]
    Segments,
    /// Ticks.
    Ticks,
}

/// What a [`HedgeBook`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HedgeBookEvent {
    /// A hedge was opened.
    #[args(hedge)]
    Open(u32),
}

/// the hedge book: the share of exposure hedged in a ring, and each hedge with its instrument, tenor, volume and price, to open.
#[component]
pub fn HedgeBook(props: HedgeBookProps, cx: Scope<HedgeBookEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::HB_RATIO()).value(props.ratio).format(copy::HB_FORMAT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { HedgeBookVariant::Segments => ProgressRingVariant::Segments, HedgeBookVariant::Ticks => ProgressRingVariant::Ticks }))
                )
                .child(
                    data_table().label(copy::HB_TITLE()).columns(split(copy::HB_COLUMNS())).rows(props.hedges).empty(copy::HB_EMPTY()).sort(copy::HB_SORT()).variant(DataTableVariant::Outline)
                        .on_select(move |i: &u32| cx.emit(HedgeBookEvent::Open(*i)))
                )
        })
    })
}
