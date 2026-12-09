//! 0087 Image: screen readers hear the alt text; a source that fails shows the fallback word.

use ely_base::image;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(image().src("asset:/missing.png").alt("front panel").caption("chassis").fallback("no signal"))
}

#[test]
fn reads_the_alt_and_fails_loudly() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:front panel").unwrap());
    assert!(app.shows("CHASSIS"), "{:?}", app.screen().texts());
}
