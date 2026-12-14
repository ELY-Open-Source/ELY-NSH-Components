//! 2153 GachaBanner: a summoning banner: the featured character's art and name, the boosted rate, when the banner ends, and keys to summon once or ten times with what each costs. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CountdownVariant, HeadingVariant, ImageVariant, Size, StackVariant, TagVariant, button, countdown, heading, image, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GachaBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GachaBannerProps {
    /// The featured art.
    #[prop(default)]
    pub art: Prop<SharedString>,
    /// The featured character.
    #[prop(default)]
    pub featured: Prop<SharedString>,
    /// The boosted rate.
    #[prop(default)]
    pub rate: Prop<SharedString>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// What one summon costs.
    #[prop(default)]
    pub cost: Prop<u32>,
    /// Bleed or plate art.
    #[prop(default)]
    pub variant: Prop<GachaBannerVariant>,
}

/// The looks of [`GachaBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GachaBannerVariant {
    /// Bleed.
    #[default]
    Bleed,
    /// Plate.
    Plate,
}

/// What a [`GachaBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GachaBannerEvent {
    /// A summon of 1 or 10 was asked for.
    #[args(count)]
    Pull(u32),
}

/// a summoning banner: the featured character's art and name, the boosted rate, when the banner ends, and keys to summon once or ten times with what each costs.
#[component]
pub fn GachaBanner(props: GachaBannerProps, cx: Scope<GachaBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let key = move |n: u32| SharedString::from(copy::GB_PULL().replace("{n}", &n.to_string()).replace("{cost}", &(props.cost.get() * n).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.art).alt(props.featured).fallback(copy::GB_NO_ART()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { GachaBannerVariant::Bleed => ImageVariant::Bleed, GachaBannerVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.featured).variant(HeadingVariant::Title)
                        )
                        .child(
                            tag().label(Prop::bind(move || SharedString::from(copy::GB_RATE().replace("{rate}", &props.rate.get())))).variant(TagVariant::Ink).size(Size::Small)
                        )
                )
                .child(
                    countdown().label(copy::GB_ENDS()).target(props.ends).units(split(copy::GB_UNITS())).done(copy::GB_OVER()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(Prop::bind(move || key(1))).variant(ButtonVariant::Outline).on_press(move || cx.emit(GachaBannerEvent::Pull(1)))
                        )
                        .child(
                            button().label(Prop::bind(move || key(10))).variant(ButtonVariant::Primary).on_press(move || cx.emit(GachaBannerEvent::Pull(10)))
                        )
                )
        })
    })
}
