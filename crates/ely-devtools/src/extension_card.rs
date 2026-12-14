//! 1271 ExtensionCard: one editor extension on a card: its name, publisher and version, what it does, its rating and installs, and a key to install or remove it. (compose 849b3d11)

use ely_nsh_base::{CardVariant, RatingVariant, Size, TextVariant, card, rating, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExtensionCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExtensionCardProps {
    /// The extension.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Who publishes it.
    #[prop(default)]
    pub publisher: Prop<SharedString>,
    /// Its version.
    #[prop(default)]
    pub version: Prop<SharedString>,
    /// What it does.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// Its rating out of 5.
    #[prop(default)]
    pub rating: Prop<u32>,
    /// How many installed it.
    #[prop(default)]
    pub installs: Prop<f64>,
    /// It is installed.
    #[prop(default)]
    pub done: Prop<bool>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<ExtensionCardVariant>,
}

/// The looks of [`ExtensionCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExtensionCardVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`ExtensionCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExtensionCardEvent {
    /// Install was pressed.
    Install,
    /// Remove was pressed.
    Remove,
}

/// one editor extension on a card: its name, publisher and version, what it does, its rating and installs, and a key to install or remove it.
#[component]
pub fn ExtensionCard(props: ExtensionCardProps, cx: Scope<ExtensionCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let count = move || { let n = props.installs.get(); if n >= 1e6 { format!("{:.1}M", n / 1e6) } else if n >= 1e3 { format!("{:.0}K", n / 1e3) } else { format!("{n:.0}") } };
            card().title(props.name).body(props.description)
                .meta(Prop::bind(move || SharedString::from(copy::XC_META().replace("{publisher}", &props.publisher.get()).replace("{version}", &props.version.get()))))
                .action(Prop::bind(move || SharedString::from(if props.done.get() { copy::XC_REMOVE() } else { copy::XC_INSTALL() })))
                .variant(Prop::bind(move || match props.variant.get() { ExtensionCardVariant::Outline => CardVariant::Outline, ExtensionCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || if props.done.get() { cx.emit(ExtensionCardEvent::Remove) } else { cx.emit(ExtensionCardEvent::Install) })
                .child(
                    rating().label(copy::XC_RATING()).value(props.rating).total(5).step(copy::XC_STEP()).format(copy::XC_FORMAT()).variant(RatingVariant::Bars).size(Size::Small).disabled(true)
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::XC_INSTALLS().replace("{n}", &count()))))
                )
        })
    })
}
