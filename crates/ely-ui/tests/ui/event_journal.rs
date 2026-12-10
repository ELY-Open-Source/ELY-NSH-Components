//! 2267 EventJournal: generated from compose; renders and answers its checks.

use ely_industry::{event_journal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_journal().lines(vec!["10:42 WARN TI-201 high".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[test]
fn event_journal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/TI-201 high/").unwrap(), "missing {}; on screen: {:?}", "text:/TI-201 high/", app.screen().texts());
}
