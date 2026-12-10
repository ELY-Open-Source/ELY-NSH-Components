//! 1765 LastTrainWarning: generated from compose; renders and answers its checks.

use ely_travel::{last_train_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(last_train_warning().line("Red line to Airport").on_night_bus(move || said.set("night".into())))))
}

#[test]
fn last_train_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:View night bus options").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:night").unwrap(), "missing {}; on screen: {:?}", "text:said:night", app.screen().texts());
}
