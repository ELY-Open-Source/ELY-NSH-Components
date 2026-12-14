//! 2317 GridAlarmPanel: generated from compose; renders and answers its checks.

use ely_nsh_energy::{grid_alarm_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_alarm_panel().alarms(vec!["Bus 3 undervoltage".into()]).active(vec![0]).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn grid_alarm_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Bus 3 undervoltage Active/i").unwrap(), "missing {}; on screen: {:?}", "label:/Bus 3 undervoltage Active/i", app.screen().texts());
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GA_ACTIONS".into(), "QV0S0".into()), ("GA_ACTIVE".into(), "QV1S0".into()), ("GA_CLEAR".into(), "QV2S0".into()), ("GA_KEYS".into(), "QV3S0 | QV3S1".into()), ("GA_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_alarm_panel().alarms(vec!["Bus 3 undervoltage".into()]).active(vec![0]).on_acknowledge(move || said.set("ack".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_alarm_panel().alarms(vec!["Bus 3 undervoltage".into()]).active(vec![0]).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn grid_alarm_panel_overrides_copy() {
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
