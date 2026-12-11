//! 2510 RecyclingGuide: generated from compose; renders and answers its checks.

use ely_gov::{recycling_guide};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recycling_guide().items(vec!["Glass bottle".into(), "Battery".into()]).bins(vec![0, 2]).notes(vec!["Rinse first".into(), "Tape the ends".into()]))))
}

#[test]
fn recycling_guide_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Glass bottle$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Glass bottle$/i", app.screen().texts());
    assert!(!app.screen().matches("text:/^Battery$/i").unwrap(), "still shows {}; on screen: {:?}", "text:/^Battery$/i", app.screen().texts());
    app.press("text:HAZARDOUS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Tape the ends$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Tape the ends$/i", app.screen().texts());
}
