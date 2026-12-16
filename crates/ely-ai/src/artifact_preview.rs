//! 2540 ArtifactPreview: a file the agent made: its title and version, a switch between the rendered preview and its source, and a key to download it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CodeBlockVariant, HeadingVariant, ImageVariant, Size, StackVariant, button, code_block, heading, image, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArtifactPreview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArtifactPreviewProps {
    /// The artifact's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its version.
    #[prop(default)]
    pub version: Prop<SharedString>,
    /// Where the preview loads from.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Its source.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Its file name.
    #[prop(default)]
    pub file: Prop<SharedString>,
    /// A frame or a plate.
    #[prop(default)]
    pub variant: Prop<ArtifactPreviewVariant>,
}

/// The looks of [`ArtifactPreview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArtifactPreviewVariant {
    /// A frame.
    #[default]
    Frame,
    /// A plate.
    Plate,
}

/// What a [`ArtifactPreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArtifactPreviewEvent {
    /// Preview or source was picked.
    #[args(view)]
    View(u32),
    /// Download was pressed.
    Download,
}

/// a file the agent made: its title and version, a switch between the rendered preview and its source, and a key to download it.
#[component]
pub fn ArtifactPreview(props: ArtifactPreviewProps, cx: Scope<ArtifactPreviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            let pane = dynamic(move || if view.get() == 0 {
              image().src(props.src.get()).alt(props.title.get()).fallback(copy::AP_MISSING())
                .variant(match props.variant.get() { ArtifactPreviewVariant::Frame => ImageVariant::Frame, ArtifactPreviewVariant::Plate => ImageVariant::Plate }).into_element()
              } else { code_block().code(props.code.get()).title(props.file.get()).copy(copy::AP_COPY()).variant(CodeBlockVariant::Panel).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(props.version).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::AP_VIEW()).items(split(copy::AP_VIEWS())).value(Prop::bind(move || view.get())).size(Size::Small)
                        .on_change(move |i: &u32| { view.set(*i); cx.emit(ArtifactPreviewEvent::View(*i)) })
                )
                .child(
                    pane
                )
                .child(
                    button().label(copy::AP_DOWNLOAD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ArtifactPreviewEvent::Download))
                )
        })
    })
}
