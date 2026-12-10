//! 2121 SkinSelector: generated from compose; renders and answers its checks.

use ely_game::{skin_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(skin_selector().names(vec!["Ash".into(), "Frost".into()]).prices(vec!["".into(), "900".into()]).on_wear(move |i: &u32| said.set(format!("wear {i}").into())))))
}

#[test]
fn skin_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EQUIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wear 0").unwrap(), "missing {}; on screen: {:?}", "text:said:wear 0", app.screen().texts());
}
