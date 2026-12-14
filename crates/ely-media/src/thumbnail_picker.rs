//! 2015 ThumbnailPicker: choosing a video's cover: frames pulled from the video to pick from, the chosen one marked, and a key to upload a picture instead. (compose 91068e5b)

use ely_nsh_base::{HeadingVariant, ImageUploaderVariant, StackVariant, ThumbnailVariant, heading, image_uploader, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ThumbnailPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ThumbnailPickerProps {
    /// The frames on offer.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// The chosen frame.
    #[prop(default)]
    pub value: Prop<u32>,
    /// An uploaded cover; empty for none.
    #[prop(default)]
    pub custom: Prop<SharedString>,
    /// Framed or film frames.
    #[prop(default)]
    pub variant: Prop<ThumbnailPickerVariant>,
}

/// The looks of [`ThumbnailPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ThumbnailPickerVariant {
    /// Frames.
    #[default]
    Frame,
    /// Film frames.
    Film,
}

/// What a [`ThumbnailPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThumbnailPickerEvent {
    /// A frame was chosen.
    #[args(frame)]
    Pick(u32),
    /// An upload was asked for.
    Upload,
}

/// choosing a video's cover: frames pulled from the video to pick from, the chosen one marked, and a key to upload a picture instead.
#[component]
pub fn ThumbnailPicker(props: ThumbnailPickerProps, cx: Scope<ThumbnailPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            let row = dynamic(move || { let look = match props.variant.get() { ThumbnailPickerVariant::Frame => ThumbnailVariant::Frame, ThumbnailPickerVariant::Film => ThumbnailVariant::Film };
              stack().variant(StackVariant::Row).children(props.frames.get().into_iter().enumerate().map(move |(i, f)| { let name = SharedString::from(copy::TP_FRAME().replace("{n}", &(i + 1).to_string()));
                thumbnail().src(f).label(name).selected(at.get() == i as u32).announce(copy::TP_CHOSEN()).variant(look).on_press(move || { at.set(i as u32); cx.emit(ThumbnailPickerEvent::Pick(i as u32)) }) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::TP_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    row
                )
                .child(
                    image_uploader().label(copy::TP_CUSTOM()).src(props.custom).labels(split(copy::TP_UPLOAD_WORDS())).variant(ImageUploaderVariant::Wide)
                        .on_choose(move || cx.emit(ThumbnailPickerEvent::Upload))
                )
        })
    })
}
