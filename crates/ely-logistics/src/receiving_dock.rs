//! 0724 ReceivingDock: the receiving dock: a lamp per door lit while a truck is at it, and the trucks due as a table; one picked is sent to a free door. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DataTableVariant, LedIndicatorVariant, PanelVariant, Size, StackVariant, button, data_table, led_indicator, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReceivingDock`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReceivingDockProps {
    /// The dock doors.
    #[prop(default)]
    pub doors: Prop<Vec<SharedString>>,
    /// The doors with a truck at them.
    #[prop(default)]
    pub busy: Prop<Vec<u32>>,
    /// Each truck due: truck, carrier, due, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Signal or accent lamps.
    #[prop(default)]
    pub variant: Prop<ReceivingDockVariant>,
}

/// The looks of [`ReceivingDock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReceivingDockVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Accent lamps.
    Accent,
}

/// What a [`ReceivingDock`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReceivingDockEvent {
    /// A truck was sent to a door.
    #[args(truck)]
    Assign(u32),
}

/// the receiving dock: a lamp per door lit while a truck is at it, and the trucks due as a table; one picked is sent to a free door.
#[component]
pub fn ReceivingDock(props: ReceivingDockProps, cx: Scope<ReceivingDockEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lamps = dynamic(move || stack().variant(StackVariant::Fold).children(props.doors.get().into_iter().enumerate().map(|(i, door)|
                led_indicator().label(door).lit(props.busy.with(|b| b.contains(&(i as u32)))).on(copy::RD_TAKEN()).off(copy::RD_FREE()).size(Size::Small)
                    .variant(match props.variant.get() { ReceivingDockVariant::Signal => LedIndicatorVariant::Signal, ReceivingDockVariant::Accent => LedIndicatorVariant::Accent })
            )).into_element());
            panel().title(copy::RD_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    lamps
                )
                .child(
                    data_table().label(copy::RD_DUE()).columns(split(copy::RD_COLUMNS())).rows(props.rows).empty(copy::RD_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| picked.set(Some(*i)))
                )
                .child(
                    button().label(copy::RD_ASSIGN()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.get().is_none()))
                        .on_press(move || if let Some(i) = picked.get() { cx.emit(ReceivingDockEvent::Assign(i)) })
                )
        })
    })
}
