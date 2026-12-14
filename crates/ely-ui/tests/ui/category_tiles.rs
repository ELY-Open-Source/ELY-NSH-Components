//! 0615 CategoryTiles: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{category_tiles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_tiles().images(vec!["a.png".into(), "b.png".into()]).names(vec!["HOME".into(), "GARDEN".into()])))
}

#[test]
fn category_tiles_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SHOP BY CATEGORY").unwrap(), "missing {}; on screen: {:?}", "text:SHOP BY CATEGORY", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_CONTROLS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CT_TITLE".into(), "QV1S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_tiles().images(vec!["a.png".into(), "b.png".into()]).names(vec!["HOME".into(), "GARDEN".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(category_tiles().images(vec!["a.png".into(), "b.png".into()]).names(vec!["HOME".into(), "GARDEN".into()])))
}

#[test]
fn category_tiles_overrides_copy() {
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
