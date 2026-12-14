//! 1670 WallpaperPicker: the screen's wallpaper: a plate for each, the one in use framed, and which screens it goes on. (compose eaaaed5c)

use ely_nsh_base::{HeadingVariant, Size, StackVariant, ThumbnailVariant, heading, segmented_control, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WallpaperPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WallpaperPickerProps {
    /// The wallpapers.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// Each wallpaper's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The one in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Where it goes: 0 home screen, 1 cluster, 2 both.
    #[prop(default)]
    pub target: Prop<u32>,
    /// Framed or film plates.
    #[prop(default)]
    pub variant: Prop<WallpaperPickerVariant>,
}

/// The looks of [`WallpaperPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WallpaperPickerVariant {
    /// Framed plates.
    #[default]
    Frame,
    /// Film plates.
    Film,
}

/// What a [`WallpaperPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WallpaperPickerEvent {
    /// A wallpaper was pressed.
    #[args(wallpaper)]
    Pick(u32),
    /// Where it goes changed.
    #[args(target)]
    Target(u32),
}

/// the screen's wallpaper: a plate for each, the one in use framed, and which screens it goes on.
#[component]
pub fn WallpaperPicker(props: WallpaperPickerProps, cx: Scope<WallpaperPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let plates = dynamic(move || {
              let look = match props.variant.get() { WallpaperPickerVariant::Frame => ThumbnailVariant::Frame, WallpaperPickerVariant::Film => ThumbnailVariant::Film };
              let names = props.names.get();
              let current = props.current.get();
              stack().variant(StackVariant::Grid).columns(3).children(props.images.get().into_iter().enumerate().map(move |(i, src)| {
                let name = names.get(i).cloned().unwrap_or_default();
                thumbnail().src(src).label(name.clone()).selected(i as u32 == current).announce(SharedString::from(copy::WA_PICK().replace("{name}", &name))).variant(look).on_press(move || cx.emit(WallpaperPickerEvent::Pick(i as u32))).into_element()
              }).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::WA_LABEL()).variant(HeadingVariant::Section)
                )
                .child(
                    plates
                )
                .child(
                    segmented_control().label(copy::WA_TARGET()).items(split(copy::WA_TARGETS())).value(props.target).size(Size::Small).on_change(move |i: &u32| cx.emit(WallpaperPickerEvent::Target(*i)))
                )
        })
    })
}
