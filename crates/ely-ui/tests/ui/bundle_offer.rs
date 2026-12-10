//! 0602 BundleOffer: generated from compose; renders and answers its checks.

use ely_commerce::{bundle_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_offer().items(vec!["LAMP".into(), "BULB".into()]).prices(vec![80.0, 20.0]).discount(0.1).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("add {}", v.len()).into()))))
}

#[test]
fn bundle_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Bundle total 90.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Bundle total 90.00 USD", app.screen().texts());
    app.press("text:BULB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Bundle total 80.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Bundle total 80.00 USD", app.screen().texts());
    app.press("text:ADD BUNDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 1", app.screen().texts());
}
