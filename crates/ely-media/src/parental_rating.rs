//! 1993 ParentalRating: a title's age rating: the rating in a heavy box, the body that gave it, and the reasons as tags. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, CaptionVariant, Size, StackVariant, TagVariant, badge, caption, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParentalRating`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParentalRatingProps {
    /// The rating.
    #[prop(default)]
    pub rating: Prop<SharedString>,
    /// The body that rated it.
    #[prop(default)]
    pub board: Prop<SharedString>,
    /// Why it got that rating.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// An ink or outline box.
    #[prop(default)]
    pub variant: Prop<ParentalRatingVariant>,
    /// The box size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ParentalRating`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParentalRatingVariant {
    /// An ink box.
    #[default]
    Ink,
    /// An outline box.
    Outline,
}

/// a title's age rating: the rating in a heavy box, the body that gave it, and the reasons as tags.
#[component]
pub fn ParentalRating(props: ParentalRatingProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tags = dynamic(move || stack().variant(StackVariant::Row).children(props.reasons.get().into_iter().map(|r| tag().label(r).variant(TagVariant::Rail).size(Size::Small))).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    badge().label(props.rating).size(props.size)
                        .announce(Prop::bind(move || SharedString::from(copy::PR_ANNOUNCE().replace("{rating}", &props.rating.get()).replace("{board}", &props.board.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { ParentalRatingVariant::Ink => BadgeVariant::Ink, ParentalRatingVariant::Outline => BadgeVariant::Outline }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            caption().text(props.board).variant(CaptionVariant::Note)
                        )
                        .child(
                            tags
                        )
                )
        })
    })
}
