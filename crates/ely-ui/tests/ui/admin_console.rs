//! 1156 AdminConsole: generated from compose; renders and answers its checks.

use ely_nsh_saas::{admin_console};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(admin_console().accounts(vec!["Acme".into()]).owners(vec!["ana@acme.io".into()]).plans(vec!["Team".into()]).seats(vec![12]).lines(vec!["INFO: trial extended".into()]))))
}

#[test]
fn admin_console_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ana@acme\\.io/").unwrap(), "missing {}; on screen: {:?}", "text:/ana@acme\\.io/", app.screen().texts());
    assert!(app.screen().matches("text:/trial extended/").unwrap(), "missing {}; on screen: {:?}", "text:/trial extended/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AC_ACCOUNT_ACTIONS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AC_ACTIONS".into(), "QV1S0".into()), ("AC_CARD_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("AC_DANGER".into(), "QV3S0".into()), ("AC_FIND".into(), "QV4S0".into()), ("AC_FIND_HINT".into(), "QV5S0".into()), ("AC_FOLLOW".into(), "QV6S0".into()), ("AC_GROUPS".into(), "QV7S0 | QV7S1".into()), ("AC_LEVELS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("AC_LOG".into(), "QV9S0".into()), ("AC_LOG_HINT".into(), "QV10S0".into()), ("AC_NONE".into(), "QV11S0".into()), ("AC_PAUSED".into(), "QV12S0".into()), ("AC_STATS".into(), "QV13S0 | QV13S1".into()), ("AC_USER_ACTIONS".into(), "QV14S0 | QV14S1 | QV14S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(admin_console().accounts(vec!["Acme".into()]).owners(vec!["ana@acme.io".into()]).plans(vec!["Team".into()]).seats(vec![12]).lines(vec!["INFO: trial extended".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(admin_console().accounts(vec!["Acme".into()]).owners(vec!["ana@acme.io".into()]).plans(vec!["Team".into()]).seats(vec![12]).lines(vec!["INFO: trial extended".into()]))))
}

#[test]
fn admin_console_overrides_copy() {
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
