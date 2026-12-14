//! 2164 ParentalSpendLimit: generated from compose; renders and answers its checks.

use ely_nsh_game::{parental_spend_limit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_spend_limit().limit(20.0).spent(5.0).currency("EUR"))))
}

#[test]
fn parental_spend_limit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/5\\.00/").unwrap(), "missing {}; on screen: {:?}", "label:/5\\.00/", app.screen().texts());
    assert!(app.screen().matches("label:Parent PIN").unwrap(), "missing {}; on screen: {:?}", "label:Parent PIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_APPROVE".into(), "QV0S0".into()), ("PL_APPROVE_HINT".into(), "QV1S0".into()), ("PL_CAP".into(), "QV2S0".into()), ("PL_CAP_HINT".into(), "QV3S0".into()), ("PL_PIN".into(), "QV4S0".into()), ("PL_SAVE".into(), "QV5S0".into()), ("PL_SPENT".into(), "QV6S0 {n} {currency}".into()), ("PL_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_spend_limit().limit(20.0).spent(5.0).currency("EUR"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parental_spend_limit().limit(20.0).spent(5.0).currency("EUR"))))
}

#[test]
fn parental_spend_limit_overrides_copy() {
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
