//! 0378 MarketStatusBadge: generated from compose; renders and answers its checks.

use ely_nsh_finance::{market_status_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_status_badge().market("NYSE").open(true)))
}

#[test]
fn market_status_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NYSE").unwrap(), "missing {}; on screen: {:?}", "text:NYSE", app.screen().texts());
    assert!(app.screen().matches("text:OPEN").unwrap(), "missing {}; on screen: {:?}", "text:OPEN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_CHANGING".into(), "QV0S0".into()), ("MS_CLOSED".into(), "QV1S0".into()), ("MS_CLOSES_IN".into(), "QV2S0".into()), ("MS_HOURS".into(), "QV3S0".into()), ("MS_MINUTES".into(), "QV4S0".into()), ("MS_OPEN".into(), "QV5S0".into()), ("MS_OPENS_IN".into(), "QV6S0".into()), ("MS_SECONDS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_status_badge().market("NYSE").open(true)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_status_badge().market("NYSE").open(true)))
}

#[test]
fn market_status_badge_overrides_copy() {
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
