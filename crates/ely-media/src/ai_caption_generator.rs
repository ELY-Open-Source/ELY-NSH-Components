//! 2029 AiCaptionGenerator: drafting a caption with help: a tone to write in, a generate key that spins while it works, the drafts to choose from, and a copy key for the chosen one. (compose 91068e5b)

use ely_nsh_base::{CopyButtonVariant, LoadingButtonVariant, RadioGroupVariant, SegmentedControlVariant, Size, StackVariant, copy_button, loading_button, radio_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AiCaptionGenerator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AiCaptionGeneratorProps {
    /// The drafts written.
    #[prop(default)]
    pub drafts: Prop<Vec<SharedString>>,
    /// A draft is being written.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// An outline or accent key.
    #[prop(default)]
    pub variant: Prop<AiCaptionGeneratorVariant>,
}

/// The looks of [`AiCaptionGenerator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AiCaptionGeneratorVariant {
    /// An outline key.
    #[default]
    Outline,
    /// An accent key.
    Accent,
}

/// What a [`AiCaptionGenerator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AiCaptionGeneratorEvent {
    /// Drafts were asked for in a tone.
    #[args(tone)]
    Generate(u32),
    /// A draft was chosen.
    #[args(draft)]
    Pick(u32),
}

/// drafting a caption with help: a tone to write in, a generate key that spins while it works, the drafts to choose from, and a copy key for the chosen one.
#[component]
pub fn AiCaptionGenerator(props: AiCaptionGeneratorProps, cx: Scope<AiCaptionGeneratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tone = signal(0u32);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::AI_TONE()).items(split(copy::AI_TONES())).value(Prop::bind(move || tone.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| tone.set(*i))
                )
                .child(
                    loading_button().label(copy::AI_GENERATE()).loading(props.loading)
                        .variant(Prop::bind(move || match props.variant.get() { AiCaptionGeneratorVariant::Outline => LoadingButtonVariant::Outline, AiCaptionGeneratorVariant::Accent => LoadingButtonVariant::Accent }))
                        .on_press(move || cx.emit(AiCaptionGeneratorEvent::Generate(tone.get_untracked())))
                )
                .child(
                    radio_group().label(copy::AI_DRAFTS()).items(props.drafts).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::List).size(Size::Small)
                        .on_change(move |i: &u32| { pick.set(*i); cx.emit(AiCaptionGeneratorEvent::Pick(*i)) })
                )
                .child(
                    copy_button().label(copy::AI_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small)
                        .value(Prop::bind(move || props.drafts.with(|d| d.get(pick.get() as usize).cloned().unwrap_or_default())))
                )
        })
    })
}
