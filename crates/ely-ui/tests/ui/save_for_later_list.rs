//! 0641 SaveForLaterList: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{save_for_later_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(save_for_later_list().names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_move(move |i: &u32| said.set(format!("move {i}").into()))))
}

#[test]
fn save_for_later_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MOVE TO CART").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:move 0").unwrap(), "missing {}; on screen: {:?}", "text:said:move 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LT_COUNT".into(), "QV0S0 {n}".into()), ("LT_DROP".into(), "QV1S0 {name}".into()), ("LT_EMPTY".into(), "QV2S0".into()), ("LT_MOVE".into(), "QV3S0".into()), ("LT_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(save_for_later_list().names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_move(move |i: &u32| said.set(format!("move {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(save_for_later_list().names(vec!["LAMP".into()]).prices(vec!["$49".into()]).on_move(move |i: &u32| said.set(format!("move {i}").into()))))
}

#[test]
fn save_for_later_list_overrides_copy() {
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
