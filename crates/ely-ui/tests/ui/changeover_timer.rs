//! 2237 ChangeoverTimer: generated from compose; renders and answers its checks.

use ely_industry::{changeover_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(changeover_timer().elapsed(754).target(900).steps(vec!["Drain".into(), "Swap die".into()]).step(1).on_next(move || said.set("next".into())))))
}

#[test]
fn changeover_timer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/12:34/").unwrap(), "missing {}; on screen: {:?}", "label:/12:34/", app.screen().texts());
    app.press("text:NEXT STEP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:next").unwrap(), "missing {}; on screen: {:?}", "text:said:next", app.screen().texts());
}
