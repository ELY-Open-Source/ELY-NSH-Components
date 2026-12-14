//! 1680 TrunkFrunk: the front and rear boots: a lamp for each that lights while open, and a key held to open each. (compose eaaaed5c)

use ely_nsh_base::{HoldButtonVariant, LedIndicatorVariant, StackVariant, hold_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrunkFrunk`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrunkFrunkProps {
    /// The open ones: 0 front, 1 rear.
    #[prop(default)]
    pub open: Prop<Vec<u32>>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<TrunkFrunkVariant>,
}

/// The looks of [`TrunkFrunk`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrunkFrunkVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// What a [`TrunkFrunk`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrunkFrunkEvent {
    /// A boot's key was held.
    #[args(boot)]
    Open(u32),
}

/// the front and rear boots: a lamp for each that lights while open, and a key held to open each.
#[component]
pub fn TrunkFrunk(props: TrunkFrunkProps, cx: Scope<TrunkFrunkEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::TK_BOOTS()).into_iter().collect::<Vec<_>>();
            let boot = move |i: u32| stack().variant(StackVariant::Column)
              .child(led_indicator().label(names[i as usize].clone()).lit(Prop::bind(move || props.open.with(|o| o.contains(&i)))).on(copy::TK_OPEN()).off(copy::TK_SHUT())
                .variant(Prop::bind(move || match props.variant.get() { TrunkFrunkVariant::Accent => LedIndicatorVariant::Accent, TrunkFrunkVariant::Signal => LedIndicatorVariant::Signal })))
              .child(hold_button().label(copy::TK_HOLD()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(TrunkFrunkEvent::Open(i))));
            stack().variant(StackVariant::Row)
                .child(
                    boot(0)
                )
                .child(
                    boot(1)
                )
        })
    })
}
