//! 1271 ExtensionCard: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{extension_card};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("XC_FORMAT".into(), "QV0S0 {n} {total}".into()), ("XC_INSTALL".into(), "QV1S0".into()), ("XC_INSTALLS".into(), "QV2S0 {n}".into()), ("XC_META".into(), "QV3S0 {publisher} {version}".into()), ("XC_RATING".into(), "QV4S0".into()), ("XC_REMOVE".into(), "QV5S0".into()), ("XC_STEP".into(), "QV6S0 {n} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(extension_card().name("Rust Tools").publisher("ely").version("1.2.0").description("Lints").rating(4).installs(1_250_000.0).on_install(move || said.set("install".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(extension_card().name("Rust Tools").publisher("ely").version("1.2.0").description("Lints").rating(4).installs(1_250_000.0).on_install(move || said.set("install".into())))))
}

#[test]
fn extension_card_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
