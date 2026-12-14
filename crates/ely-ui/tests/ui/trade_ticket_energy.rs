//! 2370 TradeTicketEnergy: generated from compose; renders and answers its checks.

use ely_nsh_energy::{trade_ticket_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_ticket_energy().products(vec!["Base Jan-27".into()]))))
}

#[test]
fn trade_ticket_energy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK TRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a product").unwrap(), "missing {}; on screen: {:?}", "text:Choose a product", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_BOOK".into(), "QV0S0".into()), ("TT_CHOOSE".into(), "QV1S0".into()), ("TT_CURRENCY".into(), "QV2S0".into()), ("TT_DATE".into(), "QV3S0".into()), ("TT_DELIVERY".into(), "QV4S0".into()), ("TT_KEYS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("TT_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("TT_MW".into(), "QV7S0".into()), ("TT_PICK".into(), "QV8S0".into()), ("TT_PRICE".into(), "QV9S0".into()), ("TT_PRODUCT".into(), "QV10S0".into()), ("TT_SIDE".into(), "QV11S0".into()), ("TT_SIDES".into(), "QV12S0 | QV12S1".into()), ("TT_TITLE".into(), "QV13S0".into()), ("TT_VOLUME".into(), "QV14S0".into()), ("TT_WEEKDAYS".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3 | QV15S4 | QV15S5 | QV15S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_ticket_energy().products(vec!["Base Jan-27".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_ticket_energy().products(vec!["Base Jan-27".into()]))))
}

#[test]
fn trade_ticket_energy_overrides_copy() {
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
