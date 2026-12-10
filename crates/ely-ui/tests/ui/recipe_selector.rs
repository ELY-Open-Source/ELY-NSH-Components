//! 2203 RecipeSelector: generated from compose; renders and answers its checks.

use ely_industry::{recipe_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(recipe_selector().recipes(vec!["Lager".into(), "Stout".into()]).versions(vec!["v3".into(), "v7".into()]).terms(vec!["Mash".into()]).values(vec![vec!["65 °C".into()], vec!["68 °C".into()]]).on_load(move |i: &u32| said.set(format!("load {i}").into())))))
}

#[test]
fn recipe_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Stout$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^68 °C$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^68 °C$/i", app.screen().texts());
    app.press("text:LOAD RECIPE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:load 1").unwrap(), "missing {}; on screen: {:?}", "text:said:load 1", app.screen().texts());
}
