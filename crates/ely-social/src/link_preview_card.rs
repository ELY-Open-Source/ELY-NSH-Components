//! 1866 LinkPreviewCard: a link pasted into a post: the page's picture, its site, title and summary folded to two lines, and the address as an outside link. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, HeadingVariant, ImageVariant, LinkVariant, StackVariant, caption, heading, image, link, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LinkPreviewCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LinkPreviewCardProps {
    /// The address.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// The site's name.
    #[prop(default)]
    pub site: Prop<SharedString>,
    /// The page's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The page's summary.
    #[prop(default)]
    pub summary: Prop<SharedString>,
    /// The page's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// A plate or a bleeding picture.
    #[prop(default)]
    pub variant: Prop<LinkPreviewCardVariant>,
}

/// The looks of [`LinkPreviewCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LinkPreviewCardVariant {
    /// A plate.
    #[default]
    Plate,
    /// A bleeding picture.
    Bleed,
}

/// What a [`LinkPreviewCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkPreviewCardEvent {
    /// The link was opened.
    Open,
}

/// a link pasted into a post: the page's picture, its site, title and summary folded to two lines, and the address as an outside link.
#[component]
pub fn LinkPreviewCard(props: LinkPreviewCardProps, cx: Scope<LinkPreviewCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.title).fallback(copy::LP_NO_IMAGE()).ratio(1.91)
                        .variant(Prop::bind(move || match props.variant.get() { LinkPreviewCardVariant::Plate => ImageVariant::Plate, LinkPreviewCardVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    caption().text(props.site).variant(CaptionVariant::Figure)
                )
                .child(
                    heading().text(props.title).variant(HeadingVariant::Section)
                )
                .child(
                    truncate().text(props.summary).lines(2u32).more(copy::LP_MORE()).less(copy::LP_LESS())
                )
                .child(
                    link().text(props.url).href(props.url).variant(LinkVariant::External).on_press(move || cx.emit(LinkPreviewCardEvent::Open))
                )
        })
    })
}
