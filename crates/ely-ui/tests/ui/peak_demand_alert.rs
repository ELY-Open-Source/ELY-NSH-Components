//! 1575 PeakDemandAlert: generated from compose; renders and answers its checks.

use ely_nsh_home::{peak_demand_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_demand_alert().draw("9.4 of 10 kW").share(0.94).on_shed(move || said.set("shed".into())))))
}

#[test]
fn peak_demand_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REDUCE LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shed").unwrap(), "missing {}; on screen: {:?}", "text:said:shed", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PK_DISMISS".into(), "QV0S0".into()), ("PK_LOAD".into(), "QV1S0".into()), ("PK_PERCENT".into(), "QV2S0 {value}".into()), ("PK_SHED".into(), "QV3S0".into()), ("PK_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_demand_alert().draw("9.4 of 10 kW").share(0.94).on_shed(move || said.set("shed".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(peak_demand_alert().draw("9.4 of 10 kW").share(0.94).on_shed(move || said.set("shed".into())))))
}

#[test]
fn peak_demand_alert_overrides_copy() {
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
