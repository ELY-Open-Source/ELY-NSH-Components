//! 1090 SeatUsage: generated from compose; renders and answers its checks.

use ely_nsh_saas::{seat_usage};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(seat_usage().used(8).total(10).pending(vec!["ola@nord.io".into()]).on_buy(move || said.set("buy".into())))))
}

#[test]
fn seat_usage_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1").unwrap(), "missing {}; on screen: {:?}", "text:1", app.screen().texts());
    app.press("text:BUY SEATS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SQ_BUY".into(), "QV0S0".into()), ("SQ_COUNTS".into(), "QV1S0".into()), ("SQ_GAUGE".into(), "QV2S0".into()), ("SQ_ITEMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("SQ_MARKS".into(), "QV4S0 | QV4S1".into()), ("SQ_NONE".into(), "QV5S0".into()), ("SQ_PENDING".into(), "QV6S0".into()), ("SQ_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(seat_usage().used(8).total(10).pending(vec!["ola@nord.io".into()]).on_buy(move || said.set("buy".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(seat_usage().used(8).total(10).pending(vec!["ola@nord.io".into()]).on_buy(move || said.set("buy".into())))))
}

#[test]
fn seat_usage_overrides_copy() {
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
