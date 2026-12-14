//! 0669 LoyaltyPointsCard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{loyalty_points_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loyalty_points_card().points(1200.0).goal(1000.0).on_redeem(move || said.set("redeem".into()))))
}

#[test]
fn loyalty_points_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1200").unwrap(), "missing {}; on screen: {:?}", "text:1200", app.screen().texts());
    app.press("text:REDEEM POINTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:redeem").unwrap(), "missing {}; on screen: {:?}", "text:said:redeem", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LP_FORMAT".into(), "QV0S0 {value}".into()), ("LP_LEFT".into(), "QV1S0 {n}".into()), ("LP_NEXT".into(), "QV2S0".into()), ("LP_PERIOD".into(), "QV3S0".into()), ("LP_POINTS".into(), "QV4S0".into()), ("LP_REDEEM".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loyalty_points_card().points(1200.0).goal(1000.0).on_redeem(move || said.set("redeem".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loyalty_points_card().points(1200.0).goal(1000.0).on_redeem(move || said.set("redeem".into()))))
}

#[test]
fn loyalty_points_card_overrides_copy() {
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
