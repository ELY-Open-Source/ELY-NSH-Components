//! 2618 EnvironmentVars: generated from compose; renders and answers its checks.

use ely_nsh_ai::{environment_vars};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let pairs = signal(vec![SharedString::from("REGION=eu")]); view().child(ely_nsh_base::button().label("swap").on_press(move || pairs.set(vec!["REGION=us".into(), "TIER=gold".into()]))).child(scroll().h(px(1600.0)).child(environment_vars().pairs(pairs).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.join(" ")).into())))) }))
}

#[test]
fn environment_vars_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE VARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save REGION=eu").unwrap(), "missing {}; on screen: {:?}", "text:said:save REGION=eu", app.screen().texts());
    app.press("text:SWAP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE VARS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save REGION=us TIER=gold").unwrap(), "missing {}; on screen: {:?}", "text:said:save REGION=us TIER=gold", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EN_ADD".into(), "QV0S0".into()), ("EN_DUPLICATE".into(), "QV1S0".into()), ("EN_ENV".into(), "QV2S0".into()), ("EN_ENVS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("EN_KEY".into(), "QV4S0".into()), ("EN_REMOVE".into(), "QV5S0 {name}".into()), ("EN_SAVE".into(), "QV6S0".into()), ("EN_TITLE".into(), "QV7S0".into()), ("EN_VALUE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let pairs = signal(vec![SharedString::from("REGION=eu")]); view().child(ely_nsh_base::button().label("swap").on_press(move || pairs.set(vec!["REGION=us".into(), "TIER=gold".into()]))).child(scroll().h(px(1600.0)).child(environment_vars().pairs(pairs).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.join(" ")).into())))) }))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child({ let pairs = signal(vec![SharedString::from("REGION=eu")]); view().child(ely_nsh_base::button().label("swap").on_press(move || pairs.set(vec!["REGION=us".into(), "TIER=gold".into()]))).child(scroll().h(px(1600.0)).child(environment_vars().pairs(pairs).on_save(move |v: &Vec<String>| said.set(format!("save {}", v.join(" ")).into())))) }))
}

#[test]
fn environment_vars_overrides_copy() {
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
