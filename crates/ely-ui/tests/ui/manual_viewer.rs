//! 1725 ManualViewer: generated from compose; renders and answers its checks.

use ely_car::{manual_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(manual_viewer().chapters(vec!["Charging".into()]).levels(vec![0]))))
}

#[test]
fn manual_viewer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/charging/i").unwrap(), "missing {}; on screen: {:?}", "text:/charging/i", app.screen().texts());
}
