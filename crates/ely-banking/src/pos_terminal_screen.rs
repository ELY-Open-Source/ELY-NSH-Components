//! 0546 PosTerminalScreen: a card terminal face: an LCD of the amount and the prompt, four contactless lamps lit in turn, a keypad to key the sale. (compose e926d1c2)

use ely_nsh_base::{DevicePanelVariant, KeyCapVariant, LcdReadoutVariant, LedIndicatorVariant, Size, StackVariant, device_panel, key_cap, lcd_readout, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PosTerminalScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PosTerminalScreenProps {
    /// The terminal's serial number.
    #[prop(default)]
    pub serial: Prop<u32>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Bone or ink housing.
    #[prop(default)]
    pub variant: Prop<PosTerminalScreenVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PosTerminalScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PosTerminalScreenVariant {
    /// A bone housing.
    #[default]
    Bone,
    /// An ink housing.
    Ink,
}

/// What a [`PosTerminalScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PosTerminalScreenEvent {
    /// The sale was keyed and sent.
    #[args(amount)]
    Charge(f64),
    /// The sale was cancelled.
    Cancel,
}

/// a card terminal face: an LCD of the amount and the prompt, four contactless lamps lit in turn, a keypad to key the sale.
#[component]
pub fn PosTerminalScreen(props: PosTerminalScreenProps, cx: Scope<PosTerminalScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cents = signal(0u64);
            let armed = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let lines = move || vec![
                SharedString::from(format!("{} {:.2}", props.currency.get(), cents.get() as f64 / 100.0)),
                SharedString::from(if armed.get() { copy::POS_TAP() } else { copy::POS_KEY() }),
            ];
            let digit = move |d: u64| if !armed.get() && cents.get() < 10_000_000 { cents.set(cents.get() * 10 + d) };
            let keys = (1..=9u64).chain([0]).map(move |d| key_cap().label(d.to_string()).size(props.size).variant(KeyCapVariant::Outline).on_press(move || digit(d)).into_element())
                .chain([
                    key_cap().label(copy::POS_CLEAR()).size(props.size).variant(KeyCapVariant::Outline).on_press(move || { cents.set(0); armed.set(false); cx.emit(PosTerminalScreenEvent::Cancel) }).into_element(),
                    key_cap().label(copy::POS_OK()).size(props.size).variant(KeyCapVariant::Primary).on_press(move || if cents.get() > 0 { armed.set(true); cx.emit(PosTerminalScreenEvent::Charge(cents.get() as f64 / 100.0)) }).into_element(),
                ]);
            let lamps = (0..4).map(move |i| led_indicator().label(copy::POS_LAMP().replace("{n}", &(i + 1).to_string())).lit(Prop::bind(move || armed.get())).on(copy::POS_LAMP_ON()).off(copy::POS_LAMP_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small).into_element());
            device_panel().label(copy::POS_LABEL()).value(props.serial).labels(split(copy::POS_LEGENDS())).size(props.size)
                .variant(Prop::bind(move || match props.variant.get() { PosTerminalScreenVariant::Bone => DevicePanelVariant::Bone, PosTerminalScreenVariant::Ink => DevicePanelVariant::Ink }))
                .child(
                    lcd_readout().label(copy::POS_SCREEN()).lines(Prop::bind(lines)).labels(split(copy::POS_BACKLIGHT())).variant(LcdReadoutVariant::Backlit).size(props.size)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .children(lamps)
                )
                .child(
                    stack().variant(StackVariant::Grid).columns(3)
                        .children(keys)
                )
        })
    })
}
