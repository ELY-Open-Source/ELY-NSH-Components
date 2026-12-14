//! 2149 CurrencyBalance: the coin held: each currency's amount on its own readout with a key to add more. (compose d6285785)

use ely_nsh_base::{IconButtonVariant, IconGlyph, MonoReadoutVariant, SilkscreenLabelVariant, Size, StackVariant, icon_button, mono_readout, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurrencyBalance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurrencyBalanceProps {
    /// The currencies.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How much of each is held.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// LCD or framed readouts.
    #[prop(default)]
    pub variant: Prop<CurrencyBalanceVariant>,
}

/// The looks of [`CurrencyBalance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurrencyBalanceVariant {
    /// LCD readouts.
    #[default]
    Lcd,
    /// Framed readouts.
    Frame,
}

/// What a [`CurrencyBalance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurrencyBalanceEvent {
    /// More of a currency was asked for.
    #[args(currency)]
    Add(u32),
}

/// the coin held: each currency's amount on its own readout with a key to add more.
#[component]
pub fn CurrencyBalance(props: CurrencyBalanceProps, cx: Scope<CurrencyBalanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let k = i as u32;
              stack().variant(StackVariant::Row)
                .child(mono_readout().label(n.clone()).value(SharedString::from(format!("{:.0}", props.amounts.with(|a| a.get(i).copied().unwrap_or(0.0))))).places(6u32).size(Size::Small)
                  .variant(match props.variant.get() { CurrencyBalanceVariant::Lcd => MonoReadoutVariant::Lcd, CurrencyBalanceVariant::Frame => MonoReadoutVariant::Frame }))
                .child(icon_button().glyph(IconGlyph::Plus).label(SharedString::from(copy::CY_ADD().replace("{currency}", &n))).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(CurrencyBalanceEvent::Add(k))))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(copy::CY_TITLE()).variant(SilkscreenLabelVariant::Rule).size(Size::Small)
                )
                .child(
                    rows
                )
        })
    })
}
