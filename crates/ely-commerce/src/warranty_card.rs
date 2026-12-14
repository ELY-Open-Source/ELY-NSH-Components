//! 0660 WarrantyCard: a product's warranty: its serial in a window, a ring of how much of the cover has run, when it ends, and a key to make a claim. (compose bb3b4726)

use ely_nsh_base::{CardVariant, MonoReadoutVariant, ProgressRingVariant, Size, StackVariant, card, mono_readout, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WarrantyCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WarrantyCardProps {
    /// The product covered.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// Its serial number.
    #[prop(default)]
    pub serial: Prop<SharedString>,
    /// The share of the cover gone, 0 to 1.
    #[prop(default)]
    pub used: Prop<f64>,
    /// When the cover ends.
    #[prop(default)]
    pub ends: Prop<SharedString>,
    /// A ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<WarrantyCardVariant>,
}

/// The looks of [`WarrantyCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WarrantyCardVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`WarrantyCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WarrantyCardEvent {
    /// A claim was started.
    Claim,
}

/// a product's warranty: its serial in a window, a ring of how much of the cover has run, when it ends, and a key to make a claim.
#[component]
pub fn WarrantyCard(props: WarrantyCardProps, cx: Scope<WarrantyCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.product).meta(Prop::bind(move || SharedString::from(copy::WC_ENDS().replace("{when}", &props.ends.get())))).action(copy::WC_CLAIM()).variant(CardVariant::Outline)
                .on_action(move || cx.emit(WarrantyCardEvent::Claim))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::WC_SERIAL()).value(props.serial).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            progress_ring().label(copy::WC_USED()).value(props.used).format(copy::WC_FORMAT())
                                .variant(Prop::bind(move || match props.variant.get() { WarrantyCardVariant::Ticks => ProgressRingVariant::Ticks, WarrantyCardVariant::Segments => ProgressRingVariant::Segments }))
                        )
                )
        })
    })
}
