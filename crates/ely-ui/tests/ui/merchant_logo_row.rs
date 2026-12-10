//! 0531 MerchantLogoRow: generated from compose; renders and answers its checks.

use ely_banking::{merchant_logo_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(merchant_logo_row().names(vec!["NORD".into(), "VELD".into()]).on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn merchant_logo_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VELD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
