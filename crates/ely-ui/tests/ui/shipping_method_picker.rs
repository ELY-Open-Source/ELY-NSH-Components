//! 0636 ShippingMethodPicker: generated from compose; renders and answers its checks.

use ely_commerce::{shipping_method_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipping_method_picker().methods(vec!["STANDARD".into(), "NEXT DAY".into()]).prices(vec!["FREE".into(), "$12".into()]).on_change(move |i: &u32| said.set(format!("ship {i}").into()))))
}

#[test]
fn shipping_method_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NEXT DAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ship 1").unwrap(), "missing {}; on screen: {:?}", "text:said:ship 1", app.screen().texts());
}
