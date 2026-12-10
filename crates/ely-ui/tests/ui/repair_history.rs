//! 2220 RepairHistory: generated from compose; renders and answers its checks.

use ely_industry::{repair_history};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(repair_history().repairs(vec!["Seal replaced".into(), "Impeller swap".into()]).dates(vec!["Mar 2".into(), "Jan 9".into()]).notes(vec!["".into(), "".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn repair_history_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Impeller swap$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
