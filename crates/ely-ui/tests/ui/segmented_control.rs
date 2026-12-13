//! 0033 SegmentedControl: a press chooses a segment and reports its index; segments too many to fit scroll whole.

use ely_base::segmented_control;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let index = signal(0_u32);
    view()
        .child(segmented_control().label("zoom").items(vec!["1x".into(), "2x".into(), "4x".into()]).on_change(move |i: &u32| index.set(*i)))
        .child(segmented_control().label("stage").items(["monitor", "playback", "record", "mixdown", "master"].map(SharedString::from).to_vec()))
        .child(text(move || format!("index:{}", index.get())))
}

#[test]
fn a_press_chooses_a_segment() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4x").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("index:2"), "{:?}", app.screen().texts());
}
