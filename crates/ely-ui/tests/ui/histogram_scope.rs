//! 1412 HistogramScope: generated from compose; renders and answers its checks.

use ely_nsh_video::{histogram_scope};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(histogram_scope().values(vec![vec![4.0, 9.0], vec![3.0, 8.0], vec![5.0, 7.0]]).bands(vec!["Low".into(), "High".into()]).clipped(vec!["0.4%".into(), "2.1%".into()]))))
}

#[test]
fn histogram_scope_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2.1%").unwrap(), "missing {}; on screen: {:?}", "text:2.1%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HS_CHANNELS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("HS_CHART".into(), "QV1S0".into()), ("HS_CLIP".into(), "QV2S0".into()), ("HS_ENDS".into(), "QV3S0 | QV3S1".into()), ("HS_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(histogram_scope().values(vec![vec![4.0, 9.0], vec![3.0, 8.0], vec![5.0, 7.0]]).bands(vec!["Low".into(), "High".into()]).clipped(vec!["0.4%".into(), "2.1%".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(histogram_scope().values(vec![vec![4.0, 9.0], vec![3.0, 8.0], vec![5.0, 7.0]]).bands(vec!["Low".into(), "High".into()]).clipped(vec!["0.4%".into(), "2.1%".into()]))))
}

#[test]
fn histogram_scope_overrides_copy() {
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
