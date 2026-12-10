//! 2144 SeasonPass: generated from compose; renders and answers its checks.

use ely_game::{season_pass};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(season_pass().season("Ember").level(14).on_upgrade(move || said.set("upgrade".into())))))
}

#[test]
fn season_pass_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPGRADE PASS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}
