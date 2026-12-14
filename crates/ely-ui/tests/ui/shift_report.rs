//! 2225 ShiftReport: generated from compose; renders and answers its checks.

use ely_nsh_industry::{shift_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_report().shift("Shift B").date("Apr 4").figures(vec!["1,204".into(), "18".into(), "42 min".into()]).notes("Die 7 worn").on_handover(move |t: &String| said.set(format!("hand {t}").into())))))
}

#[test]
fn shift_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^42 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^42 min$/i", app.screen().texts());
    app.press("text:SIGN HANDOVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hand Die 7 worn").unwrap(), "missing {}; on screen: {:?}", "text:said:hand Die 7 worn", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_FIGURES".into(), "QV0S0".into()), ("SR_HANDOVER".into(), "QV1S0".into()), ("SR_NOTES".into(), "QV2S0".into()), ("SR_NOTES_HINT".into(), "QV3S0".into()), ("SR_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_report().shift("Shift B").date("Apr 4").figures(vec!["1,204".into(), "18".into(), "42 min".into()]).notes("Die 7 worn").on_handover(move |t: &String| said.set(format!("hand {t}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_report().shift("Shift B").date("Apr 4").figures(vec!["1,204".into(), "18".into(), "42 min".into()]).notes("Die 7 worn").on_handover(move |t: &String| said.set(format!("hand {t}").into())))))
}

#[test]
fn shift_report_overrides_copy() {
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
