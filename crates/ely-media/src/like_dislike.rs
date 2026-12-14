//! 1985 LikeDislike: liking or disliking a video: two keys that fill when chosen, each with its count, and a bar of the share of likes. (compose 91068e5b)

use ely_nsh_base::{ProgressBarVariant, Size, StackVariant, ToggleButtonVariant, progress_bar, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LikeDislike`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LikeDislikeProps {
    /// The likes.
    #[prop(default)]
    pub likes: Prop<u32>,
    /// The dislikes.
    #[prop(default)]
    pub dislikes: Prop<u32>,
    /// The reader's choice: 0 none, 1 like, 2 dislike.
    #[prop(default)]
    pub choice: Prop<u32>,
    /// Ink or accent fills.
    #[prop(default)]
    pub variant: Prop<LikeDislikeVariant>,
}

/// The looks of [`LikeDislike`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LikeDislikeVariant {
    /// Ink fills.
    #[default]
    Ink,
    /// Accent fills.
    Accent,
}

/// What a [`LikeDislike`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LikeDislikeEvent {
    /// The choice changed: 0 none, 1 like, 2 dislike.
    #[args(choice)]
    Change(u32),
}

/// liking or disliking a video: two keys that fill when chosen, each with its count, and a bar of the share of likes.
#[component]
pub fn LikeDislike(props: LikeDislikeProps, cx: Scope<LikeDislikeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(props.choice.get_untracked().min(2));
            effect(move || pick.set(props.choice.get().min(2)));
            let total = move |k: u32| match k { 1 => props.likes.get() + u32::from(pick.get() == 1) - u32::from(props.choice.get() == 1), _ => props.dislikes.get() + u32::from(pick.get() == 2) - u32::from(props.choice.get() == 2) };
            let look = move || match props.variant.get() { LikeDislikeVariant::Ink => ToggleButtonVariant::Ink, LikeDislikeVariant::Accent => ToggleButtonVariant::Accent };
            let set = move |k: u32, v: bool| { let c = if v { k } else { 0 }; pick.set(c); cx.emit(LikeDislikeEvent::Change(c)) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().pressed(Prop::bind(move || pick.get() == 1)).variant(Prop::bind(look)).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(copy::LD_LIKE().replace("{n}", &total(1).to_string()))))
                                .on_change(move |v: &bool| set(1, *v))
                        )
                        .child(
                            toggle_button().pressed(Prop::bind(move || pick.get() == 2)).variant(Prop::bind(look)).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(copy::LD_DISLIKE().replace("{n}", &total(2).to_string()))))
                                .on_change(move |v: &bool| set(2, *v))
                        )
                )
                .child(
                    progress_bar().label(copy::LD_SHARE()).format(copy::LD_FORMAT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || { let (l, d) = (total(1) as f64, total(2) as f64); if l + d == 0.0 { 0.0 } else { l * 100.0 / (l + d) } }))
                )
        })
    })
}
