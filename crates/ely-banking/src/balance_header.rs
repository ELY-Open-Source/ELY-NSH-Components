//! 0475 BalanceHeader: the account's balance as a large figure that hides behind a mask on a press, what is available to spend under it. (compose e926d1c2)

use ely_nsh_base::{IconButtonVariant, IconGlyph, MonoReadoutVariant, PanelVariant, Size, StackVariant, TextVariant, icon_button, mono_readout, number_display, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BalanceHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BalanceHeaderProps {
    /// The account name.
    #[prop(default)]
    pub account: Prop<SharedString>,
    /// The ledger balance.
    #[prop(default)]
    pub balance: Prop<f64>,
    /// What can be spent now.
    #[prop(default)]
    pub available: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<BalanceHeaderVariant>,
    /// The figure's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BalanceHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BalanceHeaderVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inverted panel.
    Ink,
}

/// the account's balance as a large figure that hides behind a mask on a press, what is available to spend under it.
#[component]
pub fn BalanceHeader(props: BalanceHeaderProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(true);
            let figure = dynamic(move || if shown.get() {
                number_display().value(props.balance).decimals(2).label(copy::BH_BALANCE()).unit(props.currency).size(props.size).into_element()
            } else {
                mono_readout().label(copy::BH_BALANCE()).value(copy::BH_MASK()).unit(props.currency).variant(MonoReadoutVariant::Frame).size(props.size).into_element()
            });
            panel().title(props.account)
                .variant(Prop::bind(move || match props.variant.get() { BalanceHeaderVariant::Ruled => PanelVariant::Ruled, BalanceHeaderVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(figure)
                        .child(
                            icon_button().glyph(Prop::bind(move || if shown.get() { IconGlyph::EyeOff } else { IconGlyph::Eye })).variant(IconButtonVariant::Quiet)
                                .label(Prop::bind(move || SharedString::from(if shown.get() { copy::BH_HIDE() } else { copy::BH_SHOW() })))
                                .on_press(move || shown.set(!shown.get()))
                        )
                )
                .child(
                    text().variant(TextVariant::Muted)
                        .text(Prop::bind(move || SharedString::from(copy::BH_AVAILABLE().replace("{amount}", &format!("{:.2}", props.available.get())).replace("{currency}", &props.currency.get()))))
                )
        })
    })
}
