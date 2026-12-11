//! 2499 LostAndFound: generated from compose; renders and answers its checks.

use ely_gov::{lost_and_found};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lost_and_found().photos(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Black wallet, Line 2".into()]).on_report(move || said.set("report".into())))))
}

#[test]
fn lost_and_found_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Black wallet, Line 2$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Black wallet, Line 2$/i", app.screen().texts());
    app.press("text:REPORT LOST ITEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report").unwrap(), "missing {}; on screen: {:?}", "text:said:report", app.screen().texts());
}
