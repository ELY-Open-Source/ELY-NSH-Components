//! 0756 KitAssembly: building kits from parts: each part with how many a kit needs and how many are on hand, the most kits the parts allow, and how many to build. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, ListVariant, NumberFieldVariant, NumberRange, PanelVariant, button, list, number_display, number_field, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KitAssembly`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KitAssemblyProps {
    /// The kit.
    #[prop(default)]
    pub kit: Prop<SharedString>,
    /// The parts.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// How many of each part one kit takes.
    #[prop(default)]
    pub need: Prop<Vec<f64>>,
    /// How many of each part are on hand.
    #[prop(default)]
    pub have: Prop<Vec<f64>>,
    /// A spin or stepper count.
    #[prop(default)]
    pub variant: Prop<KitAssemblyVariant>,
}

/// The looks of [`KitAssembly`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KitAssemblyVariant {
    /// A spin field.
    #[default]
    Spin,
    /// A stepper.
    Stepper,
}

/// What a [`KitAssembly`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KitAssemblyEvent {
    /// Building was asked for.
    #[args(kits)]
    Build(f64),
}

/// building kits from parts: each part with how many a kit needs and how many are on hand, the most kits the parts allow, and how many to build.
#[component]
pub fn KitAssembly(props: KitAssemblyProps, cx: Scope<KitAssemblyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let build = signal(1.0f64);
            let most = move || props.need.with(|n| props.have.with(|h| n.iter().enumerate().filter(|(_, x)| **x > 0.0).map(|(i, x)| (h.get(i).copied().unwrap_or_default() / x).floor()).fold(f64::INFINITY, f64::min)));
            let most = move || { let m = most(); if m.is_finite() { m } else { 0.0 } };
            let lines = move || props.need.with(|n| props.have.with(|h| n.iter().enumerate().map(|(i, x)| SharedString::from(copy::KA_LINE().replace("{need}", &format!("{x:.0}")).replace("{have}", &format!("{:.0}", h.get(i).copied().unwrap_or_default())))).collect::<Vec<_>>()));
            panel().title(props.kit).variant(PanelVariant::Ruled)
                .child(
                    list().label(copy::KA_PARTS()).items(props.parts).descriptions(Prop::bind(lines)).empty(copy::KA_EMPTY()).variant(ListVariant::Rows)
                )
                .child(
                    number_display().label(copy::KA_MOST()).value(Prop::bind(most)).decimals(0).unit(copy::KA_UNIT())
                )
                .child(
                    number_field().label(copy::KA_BUILD()).value(Prop::bind(move || build.get())).range(NumberRange::new(1.0, 9999.0, 1.0))
                        .variant(Prop::bind(move || match props.variant.get() { KitAssemblyVariant::Spin => NumberFieldVariant::Spin, KitAssemblyVariant::Stepper => NumberFieldVariant::Stepper }))
                        .on_change(move |x: &f64| build.set(*x))
                )
                .child(
                    button().label(copy::KA_GO()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || build.get() > most())).on_press(move || cx.emit(KitAssemblyEvent::Build(build.get())))
                )
        })
    })
}
