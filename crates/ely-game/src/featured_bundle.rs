//! 2148 FeaturedBundle: a bundle on show: its picture and name, what is inside, the price against buying each part alone, the saving, and a buy key. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CardVariant, ImageVariant, ListVariant, NumberDisplayVariant, Size, StackVariant, TagVariant, button, caption, card, image, list, number_display, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeaturedBundle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeaturedBundleProps {
    /// The bundle's picture.
    #[prop(default)]
    pub picture: Prop<SharedString>,
    /// The bundle.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What is inside.
    #[prop(default)]
    pub contents: Prop<Vec<SharedString>>,
    /// The bundle's price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The parts' price bought alone.
    #[prop(default)]
    pub alone: Prop<f64>,
    /// Bleed or framed picture.
    #[prop(default)]
    pub variant: Prop<FeaturedBundleVariant>,
}

/// The looks of [`FeaturedBundle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeaturedBundleVariant {
    /// Bleed.
    #[default]
    Bleed,
    /// Framed.
    Frame,
}

/// What a [`FeaturedBundle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeaturedBundleEvent {
    /// Buy was pressed.
    Buy,
}

/// a bundle on show: its picture and name, what is inside, the price against buying each part alone, the saving, and a buy key.
#[component]
pub fn FeaturedBundle(props: FeaturedBundleProps, cx: Scope<FeaturedBundleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).variant(CardVariant::Outline)
                .child(
                    image().src(props.picture).alt(props.name).fallback(copy::FB_NO_PICTURE()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { FeaturedBundleVariant::Bleed => ImageVariant::Bleed, FeaturedBundleVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    list().label(copy::FB_CONTENTS()).items(props.contents).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::FB_PRICE()).value(props.price).decimals(0u32).variant(NumberDisplayVariant::Plain).size(Size::Large)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::FB_ALONE().replace("{n}", &format!("{:.0}", props.alone.get()))))).variant(CaptionVariant::Note)
                        )
                        .child(
                            tag().variant(TagVariant::Ink).size(Size::Small)
                                .label(Prop::bind(move || { let a = props.alone.get(); SharedString::from(copy::FB_SAVE().replace("{n}", &format!("{:.0}", if a <= 0.0 { 0.0 } else { (1.0 - props.price.get() / a) * 100.0 }))) }))
                        )
                )
                .child(
                    button().label(copy::FB_BUY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(FeaturedBundleEvent::Buy))
                )
        })
    })
}
