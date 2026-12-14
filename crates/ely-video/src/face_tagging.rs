//! 1431 FaceTagging: people found in a clip: the frame, chips for the people to tag in it, and a field to add a new name. (compose dd463052)

use ely_nsh_base::{ChipSelectVariant, ImageVariant, Size, StackVariant, chip_select, image, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FaceTagging`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FaceTaggingProps {
    /// The frame with the faces.
    #[prop(default)]
    pub frame: Prop<SharedString>,
    /// The people known.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// The people tagged in this clip.
    #[prop(default)]
    pub tagged: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<FaceTaggingVariant>,
}

/// The looks of [`FaceTagging`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FaceTaggingVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`FaceTagging`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaceTaggingEvent {
    /// The tags changed.
    #[args(people)]
    Tag(Vec<String>),
    /// A new name was added.
    #[args(name)]
    Add(String),
}

/// people found in a clip: the frame, chips for the people to tag in it, and a field to add a new name.
#[component]
pub fn FaceTagging(props: FaceTaggingProps, cx: Scope<FaceTaggingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.frame).alt(copy::FT_FRAME()).ratio(1.78).variant(ImageVariant::Frame)
                )
                .child(
                    chip_select().label(copy::FT_PEOPLE()).items(props.people).value(props.tagged).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FaceTaggingVariant::Outline => ChipSelectVariant::Outline, FaceTaggingVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(FaceTaggingEvent::Tag(v.clone())))
                )
                .child(
                    text_field().label(copy::FT_NEW()).placeholder(copy::FT_PLACEHOLDER()).hint(copy::FT_HINT()).size(Size::Small).on_submit(move |t: &String| cx.emit(FaceTaggingEvent::Add(t.clone())))
                )
        })
    })
}
