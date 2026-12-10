//! 2109 InventoryGrid: generated from compose; renders and answers its checks.

use ely_game::{inventory_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inventory_grid().names(vec!["Rope".into(), "Torch".into()]).counts(vec![1, 3]).room(20).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn inventory_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TORCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
