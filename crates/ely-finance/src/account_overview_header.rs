//! 0456 AccountOverviewHeader: the account holder with tier and account number, equity, cash, buying power and the day's P&L in a strip, settings one press away. (compose b5d59089)

use ely_nsh_base::{AvatarVariant, BadgeVariant, HeadingVariant, IconButtonVariant, IconGlyph, KpiStripVariant, StackVariant, avatar, badge, heading, icon_button, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountOverviewHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountOverviewHeaderProps {
    /// The account holder.
    #[prop(default)]
    pub holder: Prop<SharedString>,
    /// The masked account number.
    #[prop(default)]
    pub account: Prop<SharedString>,
    /// The account tier.
    #[prop(default)]
    pub tier: Prop<SharedString>,
    /// Equity, cash, buying power and day P&L, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Strip or ink.
    #[prop(default)]
    pub variant: Prop<AccountOverviewHeaderVariant>,
}

/// The looks of [`AccountOverviewHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountOverviewHeaderVariant {
    /// A ruled strip.
    #[default]
    Strip,
    /// An inverted strip.
    Ink,
}

/// What a [`AccountOverviewHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountOverviewHeaderEvent {
    /// Settings were asked for.
    Settings,
}

/// the account holder with tier and account number, equity, cash, buying power and the day's P&L in a strip, settings one press away.
#[component]
pub fn AccountOverviewHeader(props: AccountOverviewHeaderProps, cx: Scope<AccountOverviewHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.holder).variant(AvatarVariant::Square)
                        )
                        .child(
                            heading().text(props.holder).index(props.account).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().label(props.tier).variant(BadgeVariant::Accent)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Settings).label(copy::AH_SETTINGS()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(AccountOverviewHeaderEvent::Settings))
                        )
                )
                .child(
                    kpi_strip().label(copy::AH_FIGURES()).items(ely_nsh_base::copy::parts(copy::AH_FIGURE_NAMES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { AccountOverviewHeaderVariant::Strip => KpiStripVariant::Strip, AccountOverviewHeaderVariant::Ink => KpiStripVariant::Ink }))
                )
        })
    })
}
