//! 2512 PotholeReport: reporting a pothole: photos dropped in, where it is, how big it is, a note, and a send key. (compose 5fb7f096)

use ely_nsh_base::{DropzoneVariant, dropzone, form, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PotholeReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PotholeReportProps {
    /// A plate or a strip drop area.
    #[prop(default)]
    pub variant: Prop<PotholeReportVariant>,
}

/// The looks of [`PotholeReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PotholeReportVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`PotholeReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PotholeReportEvent {
    /// The report was sent.
    #[args(place, size, note, photos)]
    Report(String, u32, String, Vec<String>),
}

/// reporting a pothole: photos dropped in, where it is, how big it is, a note, and a send key.
#[component]
pub fn PotholeReport(props: PotholeReportProps, cx: Scope<PotholeReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let photos = signal(Vec::<SharedString>::new());
            let place = signal(SharedString::default());
            let size = signal(1u32);
            let note = signal(SharedString::default());
            let missing = move || if place.get().trim().is_empty() { copy::PZ_NEED_PLACE() } else { SharedString::default() };
            form().title(copy::PZ_TITLE()).submit(copy::PZ_SEND()).invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing())))
                .on_submit(move || if missing().is_empty() { cx.emit(PotholeReportEvent::Report(place.get().to_string(), size.get(), note.get().to_string(), photos.with(|p| p.iter().map(|x| x.to_string()).collect()))) })
                .child(
                    dropzone().label(Prop::bind(move || SharedString::from(copy::PZ_PHOTOS().replace("{n}", &photos.with(|p| p.len()).to_string())))).labels(split(copy::PZ_DROP_WORDS())).accept(vec!["jpg".into(), "png".into(), "heic".into()])
                        .variant(Prop::bind(move || match props.variant.get() { PotholeReportVariant::Plate => DropzoneVariant::Plate, PotholeReportVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| photos.update(|p| p.extend(f.iter().cloned())))
                )
                .child(
                    text_field().label(copy::PZ_PLACE()).value(Prop::bind(move || place.get())).placeholder(copy::PZ_PLACE_HINT()).on_change(move |v: &String| place.set(SharedString::from(v.clone())))
                )
                .child(
                    segmented_control().label(copy::PZ_SIZE()).items(split(copy::PZ_SIZES())).value(Prop::bind(move || size.get())).on_change(move |i: &u32| size.set(*i))
                )
                .child(
                    text_area().label(copy::PZ_NOTE()).value(Prop::bind(move || note.get())).placeholder(copy::PZ_NOTE_HINT()).max(300).on_change(move |v: &String| note.set(SharedString::from(v.clone())))
                )
        })
    })
}
