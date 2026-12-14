//! 0617 HeroBanner: the home page's lead: a campaign photo across the width with its headline, a line and a key over it, the campaigns paged by dots. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ImageVariant, PageDotsVariant, Size, StackVariant, TextVariant, button, heading, image, page_dots, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeroBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeroBannerProps {
    /// Each campaign's photo.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each campaign's headline.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each campaign's line.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// Each campaign's key.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Dots or bars to page.
    #[prop(default)]
    pub variant: Prop<HeroBannerVariant>,
}

/// The looks of [`HeroBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeroBannerVariant {
    /// Paged by dots.
    #[default]
    Dots,
    /// Paged by bars.
    Bars,
}

/// What a [`HeroBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeroBannerEvent {
    /// A campaign's key was pressed.
    #[args(campaign)]
    Action(u32),
    /// Another campaign was shown.
    #[args(campaign)]
    Change(u32),
}

/// the home page's lead: a campaign photo across the width with its headline, a line and a key over it, the campaigns paged by dots.
#[component]
pub fn HeroBanner(props: HeroBannerProps, cx: Scope<HeroBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let pick = move |v: Vec<SharedString>| v.get(at.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    image().ratio(2.4).fallback(copy::HB_NO_PHOTO()).variant(ImageVariant::Bleed)
                        .src(Prop::bind(move || pick(props.images.get()))).alt(Prop::bind(move || pick(props.titles.get())))
                )
                .child(
                    heading().variant(HeadingVariant::Display).text(Prop::bind(move || pick(props.titles.get())))
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || pick(props.bodies.get())))
                )
                .child(
                    button().variant(ButtonVariant::Primary).size(Size::Large).label(Prop::bind(move || pick(props.actions.get()))).on_press(move || cx.emit(HeroBannerEvent::Action(at.get())))
                )
                .child(
                    page_dots().label(copy::HB_PAGES()).item_label(copy::HB_PAGE()).value(Prop::bind(move || at.get())).total(Prop::bind(move || props.titles.with(|t| t.len() as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { HeroBannerVariant::Dots => PageDotsVariant::Dots, HeroBannerVariant::Bars => PageDotsVariant::Bars }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(HeroBannerEvent::Change(*i)) })
                )
        })
    })
}
