//! 2083 BuffIcons: generated from compose; renders and answers its checks.

use ely_game::{buff_icons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(buff_icons().names(vec!["Haste".into()]).seconds(vec![12.0]))))
}

#[test]
fn buff_icons_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HASTE").unwrap(), "missing {}; on screen: {:?}", "text:HASTE", app.screen().texts());
    assert!(app.screen().matches("text:ACTIVE EFFECTS").unwrap(), "missing {}; on screen: {:?}", "text:ACTIVE EFFECTS", app.screen().texts());
    assert!(app.screen().matches("text:/^12/").unwrap(), "missing {}; on screen: {:?}", "text:/^12/", app.screen().texts());
}
