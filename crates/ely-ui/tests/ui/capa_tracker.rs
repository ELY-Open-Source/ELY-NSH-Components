//! 2248 CapaTracker: generated from compose; renders and answers its checks.

use ely_industry::{capa_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capa_tracker().rows(vec![vec!["CAPA-88".into(), "Burr on edge".into(), "M. Chen".into(), "Apr 30".into()]]).counts(vec!["4".into(), "1".into(), "12".into()]).on_view(move |i: &u32| said.set(format!("view {i}").into())))))
}

#[test]
fn capa_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Burr on edge").unwrap(), "missing {}; on screen: {:?}", "text:Burr on edge", app.screen().texts());
    app.press("text:/OVERDUE/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}
