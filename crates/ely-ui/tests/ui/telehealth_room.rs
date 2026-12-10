//! 0845 TelehealthRoom: generated from compose; renders and answers its checks.

use ely_medical::{telehealth_room};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(telehealth_room().names(vec!["Dr. Lund".into(), "Ingrid".into()]).on_end(move || said.set("end".into()))))
}

#[test]
fn telehealth_room_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:End call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}
