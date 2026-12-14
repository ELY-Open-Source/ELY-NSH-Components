//! 0362 WatchlistTable: generated from compose; renders and answers its checks.

use ely_nsh_finance::{watchlist_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(watchlist_table().rows(vec![
    vec!["AAPL".into(), "189.30".into(), "+1.2%".into(), "52M".into()],
    vec!["MSFT".into(), "411.20".into(), "-0.4%".into(), "21M".into()],
]).on_select(move |i: &u32| said.set(format!("open {i}").into())).on_add(move || said.set("add".into()))))
}

#[test]
fn watchlist_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MSFT").unwrap(), "missing {}; on screen: {:?}", "text:MSFT", app.screen().texts());
    app.press("text:MSFT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
    app.press("label:Add symbol").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WL_ADD".into(), "QV0S0".into()), ("WL_CHANGE".into(), "QV1S0".into()), ("WL_CLEAR".into(), "QV2S0".into()), ("WL_EMPTY".into(), "QV3S0".into()), ("WL_FILTER".into(), "QV4S0".into()), ("WL_LAST".into(), "QV5S0".into()), ("WL_PLACEHOLDER".into(), "QV6S0".into()), ("WL_SYMBOL".into(), "QV7S0".into()), ("WL_TITLE".into(), "QV8S0".into()), ("WL_VOLUME".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(watchlist_table().rows(vec![
    vec!["AAPL".into(), "189.30".into(), "+1.2%".into(), "52M".into()],
    vec!["MSFT".into(), "411.20".into(), "-0.4%".into(), "21M".into()],
]).on_select(move |i: &u32| said.set(format!("open {i}").into())).on_add(move || said.set("add".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(watchlist_table().rows(vec![
    vec!["AAPL".into(), "189.30".into(), "+1.2%".into(), "52M".into()],
    vec!["MSFT".into(), "411.20".into(), "-0.4%".into(), "21M".into()],
]).on_select(move |i: &u32| said.set(format!("open {i}").into())).on_add(move || said.set("add".into()))))
}

#[test]
fn watchlist_table_overrides_copy() {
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
