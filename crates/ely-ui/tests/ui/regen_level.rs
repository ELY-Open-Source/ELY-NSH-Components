//! 1685 RegenLevel: generated from compose; renders and answers its checks.

use ely_nsh_car::{regen_level};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regen_level().level(1).power(0.4).on_one_pedal(move |v: &bool| said.set(format!("pedal {v}").into())))))
}

#[test]
fn regen_level_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/One-pedal drive/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pedal true").unwrap(), "missing {}; on screen: {:?}", "text:said:pedal true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_HINT".into(), "QV0S0".into()), ("RL_LEVEL".into(), "QV1S0".into()), ("RL_LEVELS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("RL_NOW".into(), "QV3S0".into()), ("RL_ONE_PEDAL".into(), "QV4S0".into()), ("RL_PERCENT".into(), "QV5S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regen_level().level(1).power(0.4).on_one_pedal(move |v: &bool| said.set(format!("pedal {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(regen_level().level(1).power(0.4).on_one_pedal(move |v: &bool| said.set(format!("pedal {v}").into())))))
}

#[test]
fn regen_level_overrides_copy() {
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
