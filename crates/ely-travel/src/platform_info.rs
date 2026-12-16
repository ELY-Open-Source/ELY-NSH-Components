//! 1764 PlatformInfo: the platform to stand on: its number on a segment readout, where the train goes and stops, and a banner when the platform has changed. (compose cd2e5442)

use ely_nsh_base::{BannerVariant, BreadcrumbVariant, HeadingVariant, SegmentDisplayVariant, Size, SpacerVariant, StackVariant, banner, breadcrumb, heading, segment_display, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlatformInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlatformInfoProps {
    /// The platform number.
    #[prop(default)]
    pub platform: Prop<SharedString>,
    /// Where the train goes.
    #[prop(default)]
    pub towards: Prop<SharedString>,
    /// The stops it calls at.
    #[prop(default)]
    pub calling: Prop<Vec<SharedString>>,
    /// The change notice; empty shows none.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// A lit or LCD readout.
    #[prop(default)]
    pub variant: Prop<PlatformInfoVariant>,
}

/// The looks of [`PlatformInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlatformInfoVariant {
    /// A lit readout.
    #[default]
    Led,
    /// An LCD readout.
    Lcd,
}

/// the platform to stand on: its number on a segment readout, where the train goes and stops, and a banner when the platform has changed.
#[component]
pub fn PlatformInfo(props: PlatformInfoProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let notice = dynamic(move || if props.message.with(|m| m.is_empty()) { spacer().variant(SpacerVariant::Blank).into_element() } else { banner().message(props.message).variant(BannerVariant::Warning).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    notice
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::PI_PLATFORM()).value(props.platform).places(2u32).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { PlatformInfoVariant::Led => SegmentDisplayVariant::Led, PlatformInfoVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.towards).variant(HeadingVariant::Title)
                                )
                                .child(
                                    breadcrumb().items(props.calling).label(copy::PI_CALLING()).expand(copy::PI_MORE()).variant(BreadcrumbVariant::Arrow)
                                )
                        )
                )
        })
    })
}
