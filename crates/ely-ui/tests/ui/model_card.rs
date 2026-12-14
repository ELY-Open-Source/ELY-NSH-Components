//! 2585 ModelCard: generated from compose; renders and answers its checks.

use ely_nsh_ai::{model_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_card().name("Atlas").version("2.1").about("Long documents").scores(vec![9.0, 8.0, 6.0, 5.0, 4.0]).facts(vec!["200K".into(), "8K".into(), "$3".into(), "$15".into(), "2026-03".into()]).on_try(move || said.set("try".into())))))
}

#[test]
fn model_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2026-03").unwrap(), "missing {}; on screen: {:?}", "text:2026-03", app.screen().texts());
    app.press("text:OPEN IN PLAYGROUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:try").unwrap(), "missing {}; on screen: {:?}", "text:said:try", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MK_AXES".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("MK_SPECS".into(), "QV1S0".into()), ("MK_STRENGTHS".into(), "QV2S0".into()), ("MK_TERMS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("MK_TRY".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_card().name("Atlas").version("2.1").about("Long documents").scores(vec![9.0, 8.0, 6.0, 5.0, 4.0]).facts(vec!["200K".into(), "8K".into(), "$3".into(), "$15".into(), "2026-03".into()]).on_try(move || said.set("try".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_card().name("Atlas").version("2.1").about("Long documents").scores(vec![9.0, 8.0, 6.0, 5.0, 4.0]).facts(vec!["200K".into(), "8K".into(), "$3".into(), "$15".into(), "2026-03".into()]).on_try(move || said.set("try".into())))))
}

#[test]
fn model_card_overrides_copy() {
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
