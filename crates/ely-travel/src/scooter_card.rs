//! 1768 ScooterCard: one scooter: its number, the battery in cells, the range and price, a key to ring it and a key to unlock it. (compose f117ead0)

use ely_nsh_base::{BatteryGaugeVariant, ButtonVariant, CardVariant, Size, StackVariant, battery_gauge, button, card, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScooterCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScooterCardProps {
    /// The scooter's number.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// The battery, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// The range, as shown.
    #[prop(default)]
    pub range: Prop<SharedString>,
    /// The price, as shown.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// Cells or a bar.
    #[prop(default)]
    pub variant: Prop<ScooterCardVariant>,
}

/// The looks of [`ScooterCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScooterCardVariant {
    /// Battery cells.
    #[default]
    Cells,
    /// A battery bar.
    Bar,
}

/// What a [`ScooterCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScooterCardEvent {
    /// Ring was pressed.
    Ring,
    /// Unlock was pressed.
    Unlock,
}

/// one scooter: its number, the battery in cells, the range and price, a key to ring it and a key to unlock it.
#[component]
pub fn ScooterCard(props: ScooterCardProps, cx: Scope<ScooterCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.id).body(props.range).meta(props.price).action(copy::SC_UNLOCK()).variant(CardVariant::Outline)
                .on_action(move || cx.emit(ScooterCardEvent::Unlock))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            battery_gauge().label(copy::SC_BATTERY()).value(props.charge).labels(split(copy::SC_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { ScooterCardVariant::Cells => BatteryGaugeVariant::Cells, ScooterCardVariant::Bar => BatteryGaugeVariant::Bar }))
                        )
                        .child(
                            button().label(copy::SC_RING()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ScooterCardEvent::Ring))
                        )
                )
        })
    })
}
