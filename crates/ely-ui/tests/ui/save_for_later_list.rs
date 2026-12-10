//! 0641 SaveForLaterList: generated from compose; renders and answers its checks.

use ely_commerce::{save_for_later_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(save_for_later_list().names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_move(move |i: &u32| said.set(format!("move {i}").into()))))
}

#[test]
fn save_for_later_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MOVE TO CART").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:move 0").unwrap(), "missing {}; on screen: {:?}", "text:said:move 0", app.screen().texts());
}
