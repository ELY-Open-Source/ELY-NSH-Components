//! 2325 TurbineCard: one wind turbine: its output against rating on a ring, its state, wind, rotor speed, pitch and yaw, and a key to open it. (compose df1b3680)

use ely_nsh_base::{CardVariant, DescriptionListVariant, LedRingVariant, Size, card, description_list, led_ring};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TurbineCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TurbineCardProps {
    /// The turbine.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its state.
    #[prop(default)]
    pub state: Prop<SharedString>,
    /// Output over rating, 0 to 1.
    #[prop(default)]
    pub load: Prop<f32>,
    /// Wind speed, rotor speed, pitch and yaw.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// An outline or ink.
    #[prop(default)]
    pub variant: Prop<TurbineCardVariant>,
}

/// The looks of [`TurbineCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TurbineCardVariant {
    /// An outline.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`TurbineCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TurbineCardEvent {
    /// Open was pressed.
    Open,
}

/// one wind turbine: its output against rating on a ring, its state, wind, rotor speed, pitch and yaw, and a key to open it.
#[component]
pub fn TurbineCard(props: TurbineCardProps, cx: Scope<TurbineCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).meta(props.state).action(copy::TC_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { TurbineCardVariant::Outline => CardVariant::Outline, TurbineCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(TurbineCardEvent::Open))
                .child(
                    led_ring().label(copy::TC_LOAD()).modes(split(copy::TC_MODES())).value(props.load).mode(1).readout(copy::TC_READOUT()).variant(LedRingVariant::Signal).size(Size::Small)
                )
                .child(
                    description_list().terms(split(copy::TC_TERMS())).details(props.readings).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
