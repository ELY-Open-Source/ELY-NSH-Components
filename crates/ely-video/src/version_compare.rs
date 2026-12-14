//! 1468 VersionCompare: two versions side by side: the versions to set left and right, and a divider to wipe between their frames. (compose dd463052)

use ely_nsh_base::{ImageCompareVariant, Size, StackVariant, dropdown_menu, image_compare, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VersionCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VersionCompareProps {
    /// The versions.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Each version's frame at the playhead.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// A wipe or fade.
    #[prop(default)]
    pub variant: Prop<VersionCompareVariant>,
}

/// The looks of [`VersionCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VersionCompareVariant {
    /// A wipe.
    #[default]
    Wipe,
    /// A fade.
    Fade,
}

/// What a [`VersionCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VersionCompareEvent {
    /// The left version changed.
    #[args(version)]
    Left(u32),
    /// The right version changed.
    #[args(version)]
    Right(u32),
}

/// two versions side by side: the versions to set left and right, and a divider to wipe between their frames.
#[component]
pub fn VersionCompare(props: VersionCompareProps, cx: Scope<VersionCompareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let left = signal(0u32);
            let right = signal(1u32);
            let pick = move |i: u32| props.frames.with(|f| f.get(i as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::VC_LEFT()).trigger(copy::VC_PICK()).checked(copy::VC_CHECKED()).items(props.versions).value(Prop::bind(move || left.get())).size(Size::Small).on_change(move |i: &u32| { left.set(*i); cx.emit(VersionCompareEvent::Left(*i)) })
                        )
                        .child(
                            dropdown_menu().label(copy::VC_RIGHT()).trigger(copy::VC_PICK()).checked(copy::VC_CHECKED()).items(props.versions).value(Prop::bind(move || right.get())).size(Size::Small).on_change(move |i: &u32| { right.set(*i); cx.emit(VersionCompareEvent::Right(*i)) })
                        )
                )
                .child(
                    image_compare().before(Prop::bind(move || pick(left.get()))).after(Prop::bind(move || pick(right.get()))).labels(split(copy::VC_SIDES())).value(0.5).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { VersionCompareVariant::Wipe => ImageCompareVariant::Wipe, VersionCompareVariant::Fade => ImageCompareVariant::Fade }))
                )
        })
    })
}
