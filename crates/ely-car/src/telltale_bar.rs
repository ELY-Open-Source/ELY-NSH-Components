//! 1621 TelltaleBar: the warning lamps across the cluster foot, the lit ones bright, with a count of the warnings on. (compose eaaaed5c)

use ely_nsh_base::{LedIndicatorVariant, Size, StackVariant, TextVariant, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TelltaleBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TelltaleBarProps {
    /// The lamps lit, by index.
    #[prop(default)]
    pub lit: Prop<Vec<u32>>,
    /// Signal or accent lamps.
    #[prop(default)]
    pub variant: Prop<TelltaleBarVariant>,
}

/// The looks of [`TelltaleBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TelltaleBarVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Accent lamps.
    Accent,
}

/// the warning lamps across the cluster foot, the lit ones bright, with a count of the warnings on.
#[component]
pub fn TelltaleBar(props: TelltaleBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamps = dynamic(move || {
              let look = match props.variant.get() { TelltaleBarVariant::Signal => LedIndicatorVariant::Signal, TelltaleBarVariant::Accent => LedIndicatorVariant::Accent };
              let on = props.lit.get();
              stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::TT_LAMPS()).into_iter().enumerate().map(move |(i, n)| led_indicator().label(n).lit(on.contains(&(i as u32))).on(copy::TT_ON()).off(copy::TT_OFF()).variant(look).size(Size::Small).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    lamps
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::TT_COUNT().replace("{n}", &props.lit.with(|l| l.len()).to_string())))).variant(TextVariant::Muted)
                )
        })
    })
}
