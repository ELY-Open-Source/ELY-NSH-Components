//! 1457 FormatResolution: the recording format: the resolution from a menu, the frame rate, and the codec with what each is for. (compose dd463052)

use ely_nsh_base::{RadioGroupVariant, Size, StackVariant, dropdown_menu, radio_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FormatResolution`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FormatResolutionProps {
    /// The resolutions.
    #[prop(default)]
    pub resolutions: Prop<Vec<SharedString>>,
    /// The codecs.
    #[prop(default)]
    pub codecs: Prop<Vec<SharedString>>,
    /// A line under each codec, what it is for.
    #[prop(default)]
    pub uses: Prop<Vec<SharedString>>,
    /// A list or cards of codecs.
    #[prop(default)]
    pub variant: Prop<FormatResolutionVariant>,
}

/// The looks of [`FormatResolution`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FormatResolutionVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`FormatResolution`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormatResolutionEvent {
    /// Another resolution was chosen.
    #[args(resolution)]
    Resolution(u32),
    /// Another frame rate was chosen.
    #[args(rate)]
    Rate(u32),
    /// Another codec was chosen.
    #[args(codec)]
    Codec(u32),
}

/// the recording format: the resolution from a menu, the frame rate, and the codec with what each is for.
#[component]
pub fn FormatResolution(props: FormatResolutionProps, cx: Scope<FormatResolutionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::FR_RESOLUTION()).trigger(copy::FR_PICK()).checked(copy::FR_CHECKED()).items(props.resolutions).size(Size::Small).on_change(move |i: &u32| cx.emit(FormatResolutionEvent::Resolution(*i)))
                )
                .child(
                    segmented_control().label(copy::FR_RATE()).items(split(copy::FR_RATES())).value(1).size(Size::Small).on_change(move |i: &u32| cx.emit(FormatResolutionEvent::Rate(*i)))
                )
                .child(
                    radio_group().label(copy::FR_CODEC()).items(props.codecs).hints(props.uses).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FormatResolutionVariant::List => RadioGroupVariant::List, FormatResolutionVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(FormatResolutionEvent::Codec(*i)))
                )
        })
    })
}
