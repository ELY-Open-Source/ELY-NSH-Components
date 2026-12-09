//! 0062 Caption: the figure number and the line show in both looks.

use ely_base::{CaptionVariant, caption};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(caption().text("response").index("fig. 4")).child(caption().text("leader").variant(CaptionVariant::Note))
}

#[test]
fn both_looks_show_their_lines() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("response") && app.shows("FIG. 4") && app.shows("leader"), "{:?}", app.screen().texts());
}
