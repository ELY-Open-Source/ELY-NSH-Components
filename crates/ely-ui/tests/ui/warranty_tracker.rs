//! 2352 WarrantyTracker: generated from compose; renders and answers its checks.

use ely_energy::{warranty_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(warranty_tracker().terms(vec!["2022-03-01".into()]).used(vec![28.0, 24.0, 31.0]))))
}

#[test]
fn warranty_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2022-03-01").unwrap(), "missing {}; on screen: {:?}", "text:2022-03-01", app.screen().texts());
    assert!(app.screen().matches("label:/Years/i").unwrap(), "missing {}; on screen: {:?}", "label:/Years/i", app.screen().texts());
}
