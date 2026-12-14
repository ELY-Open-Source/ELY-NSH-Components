//! 0678 CampaignLanding: the top of a campaign page: a bled photo, the campaign's headline and line, the time left, its offers as a strip of readings and the key to shop it. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CountdownVariant, HeadingVariant, ImageVariant, KpiStripVariant, Size, StackVariant, TextVariant, button, countdown, heading, image, kpi_strip, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CampaignLanding`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CampaignLandingProps {
    /// The headline.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The line under it.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// The offers' names.
    #[prop(default)]
    pub offers: Prop<Vec<SharedString>>,
    /// Each offer's figure.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// A strip or ink strip of offers.
    #[prop(default)]
    pub variant: Prop<CampaignLandingVariant>,
}

/// The looks of [`CampaignLanding`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CampaignLandingVariant {
    /// A plain strip.
    #[default]
    Strip,
    /// An ink strip.
    Ink,
}

/// What a [`CampaignLanding`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CampaignLandingEvent {
    /// Shopping the campaign was asked for.
    Shop,
}

/// the top of a campaign page: a bled photo, the campaign's headline and line, the time left, its offers as a strip of readings and the key to shop it.
#[component]
pub fn CampaignLanding(props: CampaignLandingProps, cx: Scope<CampaignLandingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.title).ratio(2.0).fallback(copy::CL_NO_PHOTO()).variant(ImageVariant::Bleed)
                )
                .child(
                    heading().text(props.title).variant(HeadingVariant::Display)
                )
                .child(
                    text().text(props.body).variant(TextVariant::Body)
                )
                .child(
                    countdown().label(copy::CL_ENDS()).target(props.ends).units(split(copy::CL_UNITS())).done(copy::CL_OVER()).variant(CountdownVariant::Segments)
                )
                .child(
                    kpi_strip().label(copy::CL_OFFERS()).items(props.offers).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { CampaignLandingVariant::Strip => KpiStripVariant::Strip, CampaignLandingVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    button().label(copy::CL_SHOP()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(CampaignLandingEvent::Shop))
                )
        })
    })
}
