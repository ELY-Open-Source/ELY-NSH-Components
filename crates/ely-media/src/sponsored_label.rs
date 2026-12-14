//! 2042 SponsoredLabel: the mark that a post is paid for: a sponsored tag naming the brand, and a key whose hint says what the mark means. (compose 91068e5b)

use ely_nsh_base::{Size, StackVariant, TagVariant, TooltipVariant, stack, tag, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SponsoredLabel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SponsoredLabelProps {
    /// Who paid.
    #[prop(default)]
    pub brand: Prop<SharedString>,
    /// An ink or outline hint.
    #[prop(default)]
    pub variant: Prop<SponsoredLabelVariant>,
    /// The tag size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SponsoredLabel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SponsoredLabelVariant {
    /// An ink hint.
    #[default]
    Ink,
    /// An outline hint.
    Outline,
}

/// What a [`SponsoredLabel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SponsoredLabelEvent {
    /// The hint was pinned or let go.
    #[args(pinned)]
    Pin(bool),
}

/// the mark that a post is paid for: a sponsored tag naming the brand, and a key whose hint says what the mark means.
#[component]
pub fn SponsoredLabel(props: SponsoredLabelProps, cx: Scope<SponsoredLabelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    tag().size(props.size).variant(TagVariant::Rail)
                        .label(Prop::bind(move || SharedString::from(copy::SG_TAG().replace("{brand}", &props.brand.get()))))
                )
                .child(
                    tooltip().label(copy::SG_WHAT()).text(copy::SG_HINT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SponsoredLabelVariant::Ink => TooltipVariant::Ink, SponsoredLabelVariant::Outline => TooltipVariant::Outline }))
                        .on_pin(move |v: &bool| cx.emit(SponsoredLabelEvent::Pin(*v)))
                )
        })
    })
}
