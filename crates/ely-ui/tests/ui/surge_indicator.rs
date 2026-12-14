//! 1747 SurgeIndicator: generated from compose; renders and answers its checks.

use ely_nsh_travel::{surge_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(surge_indicator().value(1.8).on_notify(move || said.set("notify".into())))))
}

#[test]
fn surge_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOTIFY WHEN LOWER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify").unwrap(), "missing {}; on screen: {:?}", "text:said:notify", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_DEMAND".into(), "QV0S0".into()), ("SU_LABEL".into(), "QV1S0".into()), ("SU_NOTIFY".into(), "QV2S0".into()), ("SU_PERIOD".into(), "QV3S0".into()), ("SU_TIMES".into(), "QV4S0 {value}".into()), ("SU_UNIT".into(), "QV5S0".into()), ("SU_WHY".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(surge_indicator().value(1.8).on_notify(move || said.set("notify".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(surge_indicator().value(1.8).on_notify(move || said.set("notify".into())))))
}

#[test]
fn surge_indicator_overrides_copy() {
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
