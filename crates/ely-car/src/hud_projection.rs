//! 1629 HudProjection: what the windscreen shows: the speed, the limit, and the next turn with its distance. (compose eaaaed5c)

use ely_nsh_base::{BadgeVariant, FrameVariant, IconGlyph, Size, StackVariant, TextVariant, badge, frame, icon, number_display, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HudProjection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HudProjectionProps {
    /// The speed.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The speed limit.
    #[prop(default)]
    pub limit: Prop<SharedString>,
    /// The next turn.
    #[prop(default)]
    pub turn: Prop<SharedString>,
    /// The distance to it.
    #[prop(default)]
    pub distance: Prop<SharedString>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<HudProjectionVariant>,
}

/// The looks of [`HudProjection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HudProjectionVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// what the windscreen shows: the speed, the limit, and the next turn with its distance.
#[component]
pub fn HudProjection(props: HudProjectionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            frame().tag(copy::HU_TAG()).variant(Prop::bind(move || match props.variant.get() { HudProjectionVariant::Bracket => FrameVariant::Bracket, HudProjectionVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::HU_SPEED()).value(props.speed).unit(copy::HU_UNIT()).size(Size::Large)
                        )
                        .child(
                            badge().label(props.limit).announce(Prop::bind(move || SharedString::from(copy::HU_LIMIT().replace("{limit}", &props.limit.get())))).variant(BadgeVariant::Outline).size(Size::Large)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    icon().glyph(IconGlyph::ArrowUpRight).label(Some(SharedString::from(copy::HU_NEXT())))
                                )
                                .child(
                                    text().text(props.turn)
                                )
                                .child(
                                    text().text(props.distance).variant(TextVariant::Muted)
                                )
                        )
                )
        })
    })
}
