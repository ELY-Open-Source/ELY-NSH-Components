//! 2175 LootTableEditor: generated from compose; renders and answers its checks.

use ely_game::{loot_table_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loot_table_editor().rows(vec![vec!["Ore".into(), "90".into(), "1".into(), "3".into()], vec!["Gem".into(), "10".into(), "1".into(), "1".into()]]))))
}

#[test]
fn loot_table_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/10/").unwrap(), "missing {}; on screen: {:?}", "text:/10/", app.screen().texts());
    assert!(app.screen().matches("label:Drop chance").unwrap(), "missing {}; on screen: {:?}", "label:Drop chance", app.screen().texts());
}
