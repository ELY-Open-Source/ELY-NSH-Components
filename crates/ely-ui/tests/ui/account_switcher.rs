//! 0485 AccountSwitcher: generated from compose; renders and answers its checks.

use ely_nsh_banking::{account_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_switcher().names(vec!["CHECKING".into(), "SAVINGS".into()]).balances(vec!["$1".into(), "$2".into()])))
}

#[test]
fn account_switcher_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECKING").unwrap(), "missing {}; on screen: {:?}", "text:CHECKING", app.screen().texts());
    app.press("text:CHECKING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SAVINGS · $2").unwrap(), "missing {}; on screen: {:?}", "text:SAVINGS · $2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AW_CLOSE".into(), "QV0S0".into()), ("AW_LIST".into(), "QV1S0".into()), ("AW_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_switcher().names(vec!["CHECKING".into(), "SAVINGS".into()]).balances(vec!["$1".into(), "$2".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_switcher().names(vec!["CHECKING".into(), "SAVINGS".into()]).balances(vec!["$1".into(), "$2".into()])))
}

#[test]
fn account_switcher_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.press("text:CHECKING").unwrap();
    assert!(pre_app.settle(), "the app never settled");
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    live.press("text:CHECKING").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
