//! 1345 ResampleButton: printing a track's sound to new audio: the source track, the sample rate, a progress bar while it renders, and the key to start. (compose 39f40aa2)

use ely_nsh_base::{LoadingButtonVariant, ProgressBarVariant, Size, StackVariant, dropdown_menu, loading_button, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResampleButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResampleButtonProps {
    /// The tracks that can be printed.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The sample rates.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// The render so far, 0 to 1; 0 when idle.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// A render runs.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Primary or accent key.
    #[prop(default)]
    pub variant: Prop<ResampleButtonVariant>,
}

/// The looks of [`ResampleButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResampleButtonVariant {
    /// A primary key.
    #[default]
    Primary,
    /// An accent key.
    Accent,
}

/// What a [`ResampleButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResampleButtonEvent {
    /// Resample was pressed.
    #[args(source, rate)]
    Resample(u32, u32),
}

/// printing a track's sound to new audio: the source track, the sample rate, a progress bar while it renders, and the key to start.
#[component]
pub fn ResampleButton(props: ResampleButtonProps, cx: Scope<ResampleButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(0u32);
            let rate = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::RS_SOURCE()).trigger(copy::RS_PICK()).checked(copy::RS_CHECKED()).items(props.sources).value(Prop::bind(move || from.get())).size(Size::Small).on_change(move |i: &u32| from.set(*i))
                )
                .child(
                    segmented_control().label(copy::RS_RATE()).items(props.rates).value(Prop::bind(move || rate.get())).size(Size::Small).on_change(move |i: &u32| rate.set(*i))
                )
                .child(
                    progress_bar().label(copy::RS_PROGRESS()).value(props.progress).format(copy::RS_PERCENT()).variant(ProgressBarVariant::Scan).size(Size::Small)
                )
                .child(
                    loading_button().label(copy::RS_GO()).loading(props.loading).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ResampleButtonVariant::Primary => LoadingButtonVariant::Primary, ResampleButtonVariant::Accent => LoadingButtonVariant::Accent }))
                        .on_press(move || cx.emit(ResampleButtonEvent::Resample(from.get(), rate.get())))
                )
        })
    })
}
