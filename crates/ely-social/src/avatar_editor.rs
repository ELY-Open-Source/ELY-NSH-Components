//! 1890 AvatarEditor: where a profile photo is set: the crop frame over the picture, the avatar it makes in both shapes, and choose, remove and save keys. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, ImageCropperVariant, Size, StackVariant, avatar, button, image_cropper, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AvatarEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AvatarEditorProps {
    /// The picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Whose avatar it is, for the initials.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Thirds or a plain frame.
    #[prop(default)]
    pub variant: Prop<AvatarEditorVariant>,
}

/// The looks of [`AvatarEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AvatarEditorVariant {
    /// Thirds over the frame.
    #[default]
    Thirds,
    /// A plain frame.
    Plain,
}

/// What a [`AvatarEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarEditorEvent {
    /// The crop was saved: left, top, width, height.
    #[args(frame)]
    Save(Vec<f64>),
    /// Another picture was asked for.
    Choose,
    /// The photo was removed.
    Remove,
}

/// where a profile photo is set: the crop frame over the picture, the avatar it makes in both shapes, and choose, remove and save keys.
#[component]
pub fn AvatarEditor(props: AvatarEditorProps, cx: Scope<AvatarEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let frame = signal(vec![0.0, 0.0, 1.0, 1.0]);
            stack().variant(StackVariant::Column)
                .child(
                    image_cropper().src(props.src).label(copy::AE_ASPECT()).aspects(split(copy::AE_ASPECTS())).labels(split(copy::AE_WORDS())).value(frame)
                        .variant(Prop::bind(move || match props.variant.get() { AvatarEditorVariant::Thirds => ImageCropperVariant::Thirds, AvatarEditorVariant::Plain => ImageCropperVariant::Plain }))
                        .on_change(move |v: &Vec<f64>| frame.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Round).size(Size::Large)
                        )
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Square)
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::AE_CHOOSE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(AvatarEditorEvent::Choose))
                        )
                        .child(
                            button().label(copy::AE_REMOVE()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(AvatarEditorEvent::Remove))
                        )
                        .child(
                            button().label(copy::AE_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(AvatarEditorEvent::Save(frame.get_untracked())))
                        )
                )
        })
    })
}
