//! 2124 AchievementList: generated from compose; renders and answers its checks.

use ely_game::{achievement_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(achievement_list().names(vec!["First blood".into(), "Pacifist".into()]).progress(vec![100.0, 20.0]).on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn achievement_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOCKED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 2").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 2", app.screen().texts());
    assert!(!app.screen().matches("text:First blood").unwrap(), "still shows {}; on screen: {:?}", "text:First blood", app.screen().texts());
}
