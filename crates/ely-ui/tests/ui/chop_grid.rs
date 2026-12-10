//! 1338 ChopGrid: generated from compose; renders and answers its checks.

use ely_audio::{chop_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chop_grid().peaks(vec![0.9, 0.2, 0.7, 0.3]).cuts(vec![0.25, 0.5, 0.75]).duration(2.0))))
}

#[test]
fn chop_grid_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/4/").unwrap(), "missing {}; on screen: {:?}", "label:/4/", app.screen().texts());
}
