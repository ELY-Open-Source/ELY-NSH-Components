//! 2150 CurrencyPacks: packs of the premium currency: each with how much it holds, the bonus on top, the best value marked, and its price on a buy key. (compose d6285785)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CardVariant, HeadingVariant, Size, StackVariant, badge, button, card, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurrencyPacks`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurrencyPacksProps {
    /// What each pack holds.
    #[prop(default)]
    pub amounts: Prop<Vec<u32>>,
    /// The bonus on each.
    #[prop(default)]
    pub bonuses: Prop<Vec<u32>>,
    /// Each pack's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The best-value pack.
    #[prop(default)]
    pub best: Prop<u32>,
    /// Outline or ink cards.
    #[prop(default)]
    pub variant: Prop<CurrencyPacksVariant>,
}

/// The looks of [`CurrencyPacks`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurrencyPacksVariant {
    /// Outline cards.
    #[default]
    Outline,
    /// Ink cards.
    Ink,
}

/// What a [`CurrencyPacks`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurrencyPacksEvent {
    /// A pack was bought.
    #[args(pack)]
    Buy(u32),
}

/// packs of the premium currency: each with how much it holds, the bonus on top, the best value marked, and its price on a buy key.
#[component]
pub fn CurrencyPacks(props: CurrencyPacksProps, cx: Scope<CurrencyPacksEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(3).children(props.amounts.get().into_iter().enumerate().map(move |(i, a)| { let k = i as u32;
              let bonus = props.bonuses.with(|b| b.get(i).copied().unwrap_or(0));
              card().title(SharedString::from(copy::CK_AMOUNT().replace("{n}", &a.to_string())))
                .meta(if bonus > 0 { SharedString::from(copy::CK_BONUS().replace("{n}", &bonus.to_string())) } else { SharedString::default() })
                .variant(match props.variant.get() { CurrencyPacksVariant::Outline => CardVariant::Outline, CurrencyPacksVariant::Ink => CardVariant::Ink })
                .children((k == props.best.get()).then(|| badge().label(copy::CK_BEST()).variant(BadgeVariant::Accent).size(Size::Small)))
                .child(button().label(props.prices.with(|p| p.get(i).cloned().unwrap_or_default())).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(CurrencyPacksEvent::Buy(k))))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CK_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    grid
                )
        })
    })
}
