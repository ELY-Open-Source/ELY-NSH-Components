//! 0060 Heading: screen readers hear the title as a heading; the number shows in its cell.

use ely_base::heading;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(heading().text("routing").index("01"))
}

#[test]
fn it_reads_as_a_heading() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ROUTING") && app.shows("01"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:header[routing]").unwrap());
}
