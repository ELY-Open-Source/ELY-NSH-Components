//! 1758 TapCardBalance: generated from compose; renders and answers its checks.

use ely_nsh_travel::{tap_card_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tap_card_balance().balance(3.2).on_top_up(move |i: &u32| said.set(format!("top {i}").into())))))
}

#[test]
fn tap_card_balance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:£50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:top 2").unwrap(), "missing {}; on screen: {:?}", "text:said:top 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TB_AMOUNTS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("TB_AUTO".into(), "QV1S0".into()), ("TB_AUTO_HINT".into(), "QV2S0".into()), ("TB_BALANCE".into(), "QV3S0".into()), ("TB_CURRENCY".into(), "QV4S0".into()), ("TB_LOW".into(), "QV5S0".into()), ("TB_LOW_OFF".into(), "QV6S0".into()), ("TB_LOW_ON".into(), "QV7S0".into()), ("TB_OFF".into(), "QV8S0".into()), ("TB_ON".into(), "QV9S0".into()), ("TB_TITLE".into(), "QV10S0".into()), ("TB_TOP_UP".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tap_card_balance().balance(3.2).on_top_up(move |i: &u32| said.set(format!("top {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tap_card_balance().balance(3.2).on_top_up(move |i: &u32| said.set(format!("top {i}").into())))))
}

#[test]
fn tap_card_balance_overrides_copy() {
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
