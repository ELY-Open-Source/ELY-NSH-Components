//! 1602 SignalStrength: how well a device hears the hub: bars, the level in dBm, and a word for it. (compose 7fde77d6)

use ely_nsh_base::{BadgeVariant, MonoReadoutVariant, SignalBarsVariant, Size, StackVariant, badge, mono_readout, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SignalStrength`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SignalStrengthProps {
    /// The bars lit, 0 to 5.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// The signal level, as shown.
    #[prop(default)]
    pub dbm: Prop<SharedString>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<SignalStrengthVariant>,
}

/// The looks of [`SignalStrength`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignalStrengthVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// how well a device hears the hub: bars, the level in dBm, and a word for it.
#[component]
pub fn SignalStrength(props: SignalStrengthProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let word = move || SharedString::from(ely_nsh_base::copy::parts(copy::SG_WORDS()).into_iter().nth(match props.bars.get() { 0..=1 => 0, 2..=3 => 1, _ => 2 }).unwrap_or_default());
            stack().variant(StackVariant::Row)
                .child(
                    signal_bars().label(copy::SG_LABEL()).value(props.bars).total(5).labels(split(copy::SG_BARS()))
                        .variant(Prop::bind(move || match props.variant.get() { SignalStrengthVariant::Signal => SignalBarsVariant::Signal, SignalStrengthVariant::Ink => SignalBarsVariant::Ink }))
                )
                .child(
                    mono_readout().label(copy::SG_LEVEL()).value(props.dbm).unit(copy::SG_UNIT()).places(4).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
                .child(
                    badge().label(Prop::bind(word)).announce(Prop::bind(word)).variant(BadgeVariant::Outline).size(Size::Small)
                )
        })
    })
}
