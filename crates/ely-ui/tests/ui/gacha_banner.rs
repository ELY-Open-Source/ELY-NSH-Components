//! 2153 GachaBanner: generated from compose; renders and answers its checks.

use ely_game::{gacha_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_banner().featured("Sora").cost(160).on_pull(move |n: &u32| said.set(format!("pull {n}").into())))))
}

#[test]
fn gacha_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/1600/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pull 10").unwrap(), "missing {}; on screen: {:?}", "text:said:pull 10", app.screen().texts());
}
