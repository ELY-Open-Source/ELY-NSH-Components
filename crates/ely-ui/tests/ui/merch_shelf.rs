//! 2044 MerchShelf: generated from compose; renders and answers its checks.

use ely_nsh_media::{MerchShelfEvent, merch_shelf};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(merch_shelf().names(vec!["Tee".into()]).sizes(vec!["S".into(), "M".into()]).on_add(move |e: &MerchShelfEvent| { let MerchShelfEvent::Add(i, s) = e; said.set(format!("add {i} {s}").into()) }))))
}

#[test]
fn merch_shelf_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:M").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD TO BAG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_ADD".into(), "QV0S0".into()), ("MS_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 {index} {count}".into()), ("MS_LABEL".into(), "QV2S0".into()), ("MS_SIZE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(merch_shelf().names(vec!["Tee".into()]).sizes(vec!["S".into(), "M".into()]).on_add(move |e: &MerchShelfEvent| { let MerchShelfEvent::Add(i, s) = e; said.set(format!("add {i} {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(merch_shelf().names(vec!["Tee".into()]).sizes(vec!["S".into(), "M".into()]).on_add(move |e: &MerchShelfEvent| { let MerchShelfEvent::Add(i, s) = e; said.set(format!("add {i} {s}").into()) }))))
}

#[test]
fn merch_shelf_overrides_copy() {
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
