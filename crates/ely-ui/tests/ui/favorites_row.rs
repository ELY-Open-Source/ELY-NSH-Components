//! 1529 FavoritesRow: generated from compose; renders and answers its checks.

use ely_home::{favorites_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(favorites_row().names(vec!["Porch".into()]).on_edit(move || said.set("edit".into())))))
}

#[test]
fn favorites_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}
