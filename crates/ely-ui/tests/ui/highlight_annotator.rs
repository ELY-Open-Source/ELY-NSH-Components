//! 0940 HighlightAnnotator: generated from compose; renders and answers its checks.

use ely_nsh_education::{highlight_annotator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(highlight_annotator().passage("Mean is the sum over the count.").marked("sum").authors(vec!["Ada".into()]).notes(vec!["Add an example.".into()]).times(vec!["09:10".into()])))
}

#[test]
fn highlight_annotator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Add an example.").unwrap(), "missing {}; on screen: {:?}", "text:Add an example.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HA_MARK".into(), "QV0S0".into()), ("HA_MARK_HINT".into(), "QV1S0".into()), ("HA_NOTES".into(), "QV2S0".into()), ("HA_PEN".into(), "QV3S0".into()), ("HA_SWATCHES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9".into()), ("HA_THREAD".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(highlight_annotator().passage("Mean is the sum over the count.").marked("sum").authors(vec!["Ada".into()]).notes(vec!["Add an example.".into()]).times(vec!["09:10".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(highlight_annotator().passage("Mean is the sum over the count.").marked("sum").authors(vec!["Ada".into()]).notes(vec!["Add an example.".into()]).times(vec!["09:10".into()])))
}

#[test]
fn highlight_annotator_overrides_copy() {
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
