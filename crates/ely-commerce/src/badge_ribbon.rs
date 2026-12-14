//! 0679 BadgeRibbon: a product photo framed with its ribbon set into the edge and its marks, new, sale or a cut, as badges in a row under it. (compose bb3b4726)

use ely_nsh_base::{BadgeVariant, FrameVariant, ImageVariant, Size, StackVariant, badge, frame, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BadgeRibbon`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BadgeRibbonProps {
    /// The photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What the photo shows.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// The ribbon text set into the frame's edge.
    #[prop(default)]
    pub ribbon: Prop<SharedString>,
    /// The marks.
    #[prop(default)]
    pub badges: Prop<Vec<SharedString>>,
    /// A bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<BadgeRibbonVariant>,
}

/// The looks of [`BadgeRibbon`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BadgeRibbonVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// a product photo framed with its ribbon set into the edge and its marks, new, sale or a cut, as badges in a row under it.
#[component]
pub fn BadgeRibbon(props: BadgeRibbonProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = dynamic(move || stack().variant(StackVariant::Row).children(props.badges.get().into_iter().enumerate().map(|(i, b)|
                badge().label(b).variant(if i == 0 { BadgeVariant::Accent } else { BadgeVariant::Ink }).size(Size::Small))).into_element());
            frame().tag(props.ribbon)
                .variant(Prop::bind(move || match props.variant.get() { BadgeRibbonVariant::Bracket => FrameVariant::Bracket, BadgeRibbonVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    image().src(props.src).alt(props.alt).ratio(1.0).fallback(copy::BR_NO_PHOTO()).variant(ImageVariant::Plate)
                )
                .child(
                    marks
                )
        })
    })
}
