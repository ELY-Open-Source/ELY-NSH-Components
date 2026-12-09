//! 0063 Code: the code shows as written, case kept.

use ely_base::{CodeVariant, code};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(code().text("ely-ctl --all")).child(code().text("Make").variant(CodeVariant::Ink))
}

#[test]
fn it_keeps_the_case() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ely-ctl --all") && app.shows("Make"), "{:?}", app.screen().texts());
}
