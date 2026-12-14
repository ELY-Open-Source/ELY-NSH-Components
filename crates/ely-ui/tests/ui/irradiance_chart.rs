//! 2321 IrradianceChart: generated from compose; renders and answers its checks.

use ely_nsh_energy::{irradiance_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(irradiance_chart().now(860.0).hours(vec!["10".into(), "11".into()]).global(vec![610.0, 720.0]).plane(vec![780.0, 860.0]))))
}

#[test]
fn irradiance_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/860/").unwrap(), "missing {}; on screen: {:?}", "text:/860/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IR_MARKS".into(), "QV0S0 | QV0S1".into()), ("IR_NOW".into(), "QV1S0".into()), ("IR_SERIES".into(), "QV2S0 | QV2S1".into()), ("IR_TITLE".into(), "QV3S0".into()), ("IR_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(irradiance_chart().now(860.0).hours(vec!["10".into(), "11".into()]).global(vec![610.0, 720.0]).plane(vec![780.0, 860.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(irradiance_chart().now(860.0).hours(vec!["10".into(), "11".into()]).global(vec![610.0, 720.0]).plane(vec![780.0, 860.0]))))
}

#[test]
fn irradiance_chart_overrides_copy() {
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
