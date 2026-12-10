//! 1123 BrandingSettings: generated from compose; renders and answers its checks.

use ely_saas::{branding_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(branding_settings().name("Acme").color("#ff5a1f").on_save(move |v: &String| said.set(format!("save {v}").into())))))
}

#[test]
fn branding_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:#ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:#ff5a1f", app.screen().texts());
    app.press("text:SAVE BRANDING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save #ff5a1f").unwrap(), "missing {}; on screen: {:?}", "text:said:save #ff5a1f", app.screen().texts());
}
