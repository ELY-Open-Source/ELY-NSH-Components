//! 0793 ShiftStartCheck: the checks before a shift: the items ticked under one parent box, a switch that says the driver is fit to drive, and the shift started by holding once all is ticked. (compose ad5a89da)

use ely_nsh_base::{HoldButtonVariant, PanelVariant, SwitchVariant, hold_button, panel, switch, tri_state_checkbox};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShiftStartCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShiftStartCheckProps {
    /// The checks.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<ShiftStartCheckVariant>,
}

/// The looks of [`ShiftStartCheck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShiftStartCheckVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`ShiftStartCheck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftStartCheckEvent {
    /// The shift was started.
    Start,
}

/// the checks before a shift: the items ticked under one parent box, a switch that says the driver is fit to drive, and the shift started by holding once all is ticked.
#[component]
pub fn ShiftStartCheck(props: ShiftStartCheckProps, cx: Scope<ShiftStartCheckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<SharedString>::new());
            let fit = signal(false);
            let ready = move || fit.get() && ticked.with(|t| t.len()) == props.items.with(|i| i.len());
            panel().title(copy::SH_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    tri_state_checkbox().label(copy::SH_ALL()).items(props.items).value(Prop::bind(move || ticked.get())).mixed(copy::SH_MIXED())
                        .on_change(move |v: &Vec<String>| ticked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    switch().label(copy::SH_FIT()).hint(copy::SH_FIT_HINT()).on(copy::SH_YES()).off(copy::SH_NO()).checked(Prop::bind(move || fit.get())).on_change(move |v: &bool| fit.set(*v))
                        .variant(Prop::bind(move || match props.variant.get() { ShiftStartCheckVariant::Fill => SwitchVariant::Fill, ShiftStartCheckVariant::Dot => SwitchVariant::Dot }))
                )
                .child(
                    hold_button().label(copy::SH_START()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || !ready())).on_confirm(move || cx.emit(ShiftStartCheckEvent::Start))
                )
        })
    })
}
