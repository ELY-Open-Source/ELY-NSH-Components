//! 2292 ModelPrediction: generated from compose; renders and answers its checks.

use ely_nsh_industry::{model_prediction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_prediction().ticks(vec!["+1".into(), "+2".into()]).actual(vec![41.0]).forecast(vec![41.0, 43.0]).band(vec![vec![40.0, 41.0], vec![42.0, 45.0]]).error(2.4))))
}

#[test]
fn model_prediction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Model error .*2\\.4/").unwrap(), "missing {}; on screen: {:?}", "label:/Model error .*2\\.4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MP_ERROR".into(), "QV0S0".into()), ("MP_PERCENT".into(), "QV1S0".into()), ("MP_SERIES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("MP_TITLE".into(), "QV3S0".into()), ("MP_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_prediction().ticks(vec!["+1".into(), "+2".into()]).actual(vec![41.0]).forecast(vec![41.0, 43.0]).band(vec![vec![40.0, 41.0], vec![42.0, 45.0]]).error(2.4))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_prediction().ticks(vec!["+1".into(), "+2".into()]).actual(vec![41.0]).forecast(vec![41.0, 43.0]).band(vec![vec![40.0, 41.0], vec![42.0, 45.0]]).error(2.4))))
}

#[test]
fn model_prediction_overrides_copy() {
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
