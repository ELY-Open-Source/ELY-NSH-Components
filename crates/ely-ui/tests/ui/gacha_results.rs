//! 2154 GachaResults: generated from compose; renders and answers its checks.

use ely_game::{gacha_results};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_results().names(vec!["Sora".into()]).rarities(vec![4]).fresh(vec![0]).on_again(move || said.set("again".into())))))
}

#[test]
fn gacha_results_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEGENDARY").unwrap(), "missing {}; on screen: {:?}", "text:LEGENDARY", app.screen().texts());
    app.press("text:PULL AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again").unwrap(), "missing {}; on screen: {:?}", "text:said:again", app.screen().texts());
}
