//! 1328 MpeExpression: generated from compose; renders and answers its checks.

use ely_nsh_audio::{mpe_expression};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mpe_expression().position(vec![0.5, 0.3]).bend(0.5).ranges(vec!["2".into(), "12".into(), "48".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn mpe_expression_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:48").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 2").unwrap(), "missing {}; on screen: {:?}", "text:said:range 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MP_BEND".into(), "QV0S0".into()), ("MP_BEND_WORDS".into(), "QV1S0 | QV1S1 {value}".into()), ("MP_MODES".into(), "QV2S0 | QV2S1".into()), ("MP_PAD".into(), "QV3S0".into()), ("MP_PAD_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 {x} {y} | QV4S3".into()), ("MP_PRESSURE".into(), "QV5S0".into()), ("MP_PRESSURE_READOUT".into(), "QV6S0 {value}".into()), ("MP_RANGE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mpe_expression().position(vec![0.5, 0.3]).bend(0.5).ranges(vec!["2".into(), "12".into(), "48".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mpe_expression().position(vec![0.5, 0.3]).bend(0.5).ranges(vec!["2".into(), "12".into(), "48".into()]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn mpe_expression_overrides_copy() {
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
