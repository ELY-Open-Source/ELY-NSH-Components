//! 2482 TollPlaza: generated from compose; renders and answers its checks.

use ely_gov::{toll_plaza};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(toll_plaza().lanes(vec!["Lane 1".into(), "Lane 2".into()]).open(vec!["Lane 1".into()]).vehicles(vec![220.0, 0.0]).takings(48210.0).on_open(move |v: &Vec<String>| said.set(format!("open {}", v.len()).into())))))
}

#[test]
fn toll_plaza_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lane 2$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 2").unwrap(), "missing {}; on screen: {:?}", "text:said:open 2", app.screen().texts());
}
