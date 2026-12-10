//! 2115 CraftingPanel: generated from compose; renders and answers its checks.

use ely_game::{crafting_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(crafting_panel().materials(vec!["Iron".into()]).have(vec![4]).need(vec![2]).on_craft(move |n: &u32| said.set(format!("craft {n}").into())))))
}

#[test]
fn crafting_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CRAFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:craft 1").unwrap(), "missing {}; on screen: {:?}", "text:said:craft 1", app.screen().texts());
}
