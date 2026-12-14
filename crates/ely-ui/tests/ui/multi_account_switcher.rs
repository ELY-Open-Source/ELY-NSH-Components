//! 0413 MultiAccountSwitcher: generated from compose; renders and answers its checks.

use ely_nsh_finance::{multi_account_switcher};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_account_switcher().accounts(vec!["INDIVIDUAL".into(), "IRA".into()]).kinds(vec!["MARGIN".into(), "CASH".into()]).values(vec!["$12,000".into(), "$48,000".into()])))
}

#[test]
fn multi_account_switcher_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$12,000").unwrap(), "missing {}; on screen: {:?}", "text:$12,000", app.screen().texts());
    assert!(app.screen().matches("text:MARGIN").unwrap(), "missing {}; on screen: {:?}", "text:MARGIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MA_CURRENT".into(), "QV0S0 {item}".into()), ("MA_TITLE".into(), "QV1S0".into()), ("MA_VALUE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_account_switcher().accounts(vec!["INDIVIDUAL".into(), "IRA".into()]).kinds(vec!["MARGIN".into(), "CASH".into()]).values(vec!["$12,000".into(), "$48,000".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_account_switcher().accounts(vec!["INDIVIDUAL".into(), "IRA".into()]).kinds(vec!["MARGIN".into(), "CASH".into()]).values(vec!["$12,000".into(), "$48,000".into()])))
}

#[test]
fn multi_account_switcher_overrides_copy() {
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
