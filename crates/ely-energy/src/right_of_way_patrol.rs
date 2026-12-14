//! 2410 RightOfWayPatrol: a right-of-way patrol: photos from the walk, the findings to tick, notes, and a key to file the report. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ImageGalleryVariant, StackVariant, button, checkbox_group, image_gallery, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RightOfWayPatrol`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RightOfWayPatrolProps {
    /// The photos taken.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each photo's caption.
    #[prop(default)]
    pub captions: Prop<Vec<SharedString>>,
    /// A grid or a strip.
    #[prop(default)]
    pub variant: Prop<RightOfWayPatrolVariant>,
}

/// The looks of [`RightOfWayPatrol`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RightOfWayPatrolVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`RightOfWayPatrol`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RightOfWayPatrolEvent {
    /// The report was filed.
    #[args(findings, notes)]
    File(Vec<String>, String),
}

/// a right-of-way patrol: photos from the walk, the findings to tick, notes, and a key to file the report.
#[component]
pub fn RightOfWayPatrol(props: RightOfWayPatrolProps, cx: Scope<RightOfWayPatrolEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let found = signal(Vec::<SharedString>::new());
            let notes = signal(SharedString::default());
            stack().variant(StackVariant::Column)
                .child(
                    image_gallery().label(copy::RW_PHOTOS()).images(props.photos).captions(props.captions).labels(split(copy::RW_GALLERY()))
                        .variant(Prop::bind(move || match props.variant.get() { RightOfWayPatrolVariant::Grid => ImageGalleryVariant::Grid, RightOfWayPatrolVariant::Strip => ImageGalleryVariant::Strip }))
                )
                .child(
                    checkbox_group().label(copy::RW_FINDINGS()).items(split(copy::RW_ITEMS())).value(Prop::bind(move || found.get())).variant(CheckboxGroupVariant::List)
                        .on_change(move |v: &Vec<String>| found.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    text_area().label(copy::RW_NOTES()).value(Prop::bind(move || notes.get())).placeholder(copy::RW_NOTES_HINT()).max(800).on_change(move |v: &String| notes.set(SharedString::from(v.clone())))
                )
                .child(
                    button().label(copy::RW_FILE()).variant(ButtonVariant::Primary)
                        .on_press(move || cx.emit(RightOfWayPatrolEvent::File(found.get_untracked().iter().map(|s| s.to_string()).collect(), notes.get_untracked().to_string())))
                )
        })
    })
}
