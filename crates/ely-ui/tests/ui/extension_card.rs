//! 1271 ExtensionCard: generated from compose; renders and answers its checks.

use ely_devtools::{extension_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(extension_card().name("Rust Tools").publisher("ely").version("1.2.0").description("Lints").rating(4).installs(1_250_000.0).on_install(move || said.set("install".into())))))
}

#[test]
fn extension_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.2M installs").unwrap(), "missing {}; on screen: {:?}", "text:1.2M installs", app.screen().texts());
    app.press("text:INSTALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:install").unwrap(), "missing {}; on screen: {:?}", "text:said:install", app.screen().texts());
}
