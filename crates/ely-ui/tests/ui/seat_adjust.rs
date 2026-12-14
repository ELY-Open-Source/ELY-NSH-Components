//! 1120 SeatAdjust: generated from compose; renders and answers its checks.

use ely_nsh_saas::{seat_adjust};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(seat_adjust().seats(10).used(8).price(12.0).currency("USD")))
}

#[test]
fn seat_adjust_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:120.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:12.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:12.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_CONFIRM".into(), "QV0S0".into()), ("SA_COST".into(), "QV1S0".into()), ("SA_MIN".into(), "QV2S0 {n}".into()), ("SA_SEATS".into(), "QV3S0".into()), ("SA_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(seat_adjust().seats(10).used(8).price(12.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(seat_adjust().seats(10).used(8).price(12.0).currency("USD")))
}

#[test]
fn seat_adjust_overrides_copy() {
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
