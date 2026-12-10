//! 0608 StoreSearchBar: generated from compose; renders and answers its checks.

use ely_commerce::{store_search_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_search_bar().scopes(vec!["ALL".into(), "HOME".into()]).on_photo(move || said.set("photo".into()))))
}

#[test]
fn store_search_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Search by photo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:photo").unwrap(), "missing {}; on screen: {:?}", "text:said:photo", app.screen().texts());
}
