//! 0886 PathologySlideViewer: a pathology slide under two stains: a divider wiped across to compare the stains, the magnification picked from five to forty times, and the case and stain named. (compose 3d84b62d)

use ely_nsh_base::{ImageCompareVariant, PanelVariant, image_compare, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PathologySlideViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PathologySlideViewerProps {
    /// The case and block.
    #[prop(default)]
    pub case: Prop<SharedString>,
    /// The slide in the first stain.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The slide in the second stain.
    #[prop(default)]
    pub after: Prop<SharedString>,
    /// Wipe or fade.
    #[prop(default)]
    pub variant: Prop<PathologySlideViewerVariant>,
}

/// The looks of [`PathologySlideViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PathologySlideViewerVariant {
    /// A wipe.
    #[default]
    Wipe,
    /// A fade.
    Fade,
}

/// What a [`PathologySlideViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PathologySlideViewerEvent {
    /// The magnification changed.
    #[args(magnification)]
    Zoom(u32),
}

/// a pathology slide under two stains: a divider wiped across to compare the stains, the magnification picked from five to forty times, and the case and stain named.
#[component]
pub fn PathologySlideViewer(props: PathologySlideViewerProps, cx: Scope<PathologySlideViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let zoom = signal(1u32);
            panel().title(props.case).meta(Prop::bind(move || split(copy::PV_ZOOMS())[zoom.get() as usize].clone())).variant(PanelVariant::Ink)
                .child(
                    image_compare().before(props.before).after(props.after).labels(split(copy::PV_STAINS())).value(0.5).ratio(1.33)
                        .variant(Prop::bind(move || match props.variant.get() { PathologySlideViewerVariant::Wipe => ImageCompareVariant::Wipe, PathologySlideViewerVariant::Fade => ImageCompareVariant::Fade }))
                )
                .child(
                    segmented_control().label(copy::PV_ZOOM()).items(split(copy::PV_ZOOMS())).value(Prop::bind(move || zoom.get())).on_change(move |i: &u32| { zoom.set(*i); cx.emit(PathologySlideViewerEvent::Zoom(*i)) })
                )
        })
    })
}
