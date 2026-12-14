//! 0598 ProductDescription: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product_description};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_description().text("A LAMP.").lines(3).highlights(vec!["DIMMABLE".into(), "OAK BASE".into()])))
}

#[test]
fn product_description_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OAK BASE").unwrap(), "missing {}; on screen: {:?}", "text:OAK BASE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PD_HIGHLIGHTS".into(), "QV0S0".into()), ("PD_LESS".into(), "QV1S0".into()), ("PD_MORE".into(), "QV2S0".into()), ("PD_NONE".into(), "QV3S0".into()), ("PD_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_description().text("A LAMP.").lines(3).highlights(vec!["DIMMABLE".into(), "OAK BASE".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_description().text("A LAMP.").lines(3).highlights(vec!["DIMMABLE".into(), "OAK BASE".into()])))
}

#[test]
fn product_description_overrides_copy() {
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
