//! 2514 LibraryCatalog: generated from compose; renders and answers its checks.

use ely_gov::{library_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(library_catalog().titles(vec!["River Town".into(), "Night Bus".into()]).authors(vec!["He Wei".into(), "A. Lund".into()]).details(vec![vec!["2001".into()], vec!["2019".into()]]).free(vec![0, 2]).on_reserve(move |i: &u32| said.set(format!("reserve {i}").into())))))
}

#[test]
fn library_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Night Bus$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^2019$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^2019$/i", app.screen().texts());
    app.press("text:RESERVE COPY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reserve 1").unwrap(), "missing {}; on screen: {:?}", "text:said:reserve 1", app.screen().texts());
}
