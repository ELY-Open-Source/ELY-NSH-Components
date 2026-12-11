//! 2366 HedgeBook: generated from compose; renders and answers its checks.

use ely_energy::{hedge_book};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hedge_book().ratio(68.0).hedges(vec![vec!["Swap".into(), "Cal-27".into(), "20 MW".into(), "€71.40".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn hedge_book_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Cal-27").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
