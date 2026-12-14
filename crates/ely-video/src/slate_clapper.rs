//! 1461 SlateClapper: the slate: production, roll, scene and take in cells, the timecode, and a key to clap that moves on to the next take. (compose dd463052)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, SegmentDisplayVariant, StackVariant, button, description_list, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SlateClapper`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SlateClapperProps {
    /// The production, roll, scene and director, as shown.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The take number.
    #[prop(default)]
    pub take: Prop<u32>,
    /// The timecode in frames at 24 a second.
    #[prop(default)]
    pub frames: Prop<u32>,
    /// LED or LCD timecode.
    #[prop(default)]
    pub variant: Prop<SlateClapperVariant>,
}

/// The looks of [`SlateClapper`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SlateClapperVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`SlateClapper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SlateClapperEvent {
    /// The slate was clapped on a take.
    #[args(take)]
    Clap(u32),
}

/// the slate: production, roll, scene and take in cells, the timecode, and a key to clap that moves on to the next take.
#[component]
pub fn SlateClapper(props: SlateClapperProps, cx: Scope<SlateClapperEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let take = signal(props.take.get_untracked());
            effect(move || take.set(props.take.get()));
            let code = move || { let f = props.frames.get() as u64; SharedString::from(format!("{:02}:{:02}:{:02}:{:02}", f / 86400, f / 1440 % 60, f / 24 % 60, f % 24)) };
            let facts = move || { let mut f = props.facts.get(); f.push(SharedString::from(take.get().to_string())); f };
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::SL_TITLE()).terms(split(copy::SL_TERMS())).details(Prop::bind(facts)).variant(DescriptionListVariant::Cells)
                )
                .child(
                    segment_display().label(copy::SL_TIMECODE()).value(Prop::bind(code)).places(11)
                        .variant(Prop::bind(move || match props.variant.get() { SlateClapperVariant::Led => SegmentDisplayVariant::Led, SlateClapperVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    button().label(copy::SL_CLAP()).variant(ButtonVariant::Accent).on_press(move || { cx.emit(SlateClapperEvent::Clap(take.get())); take.update(|t| *t += 1) })
                )
        })
    })
}
