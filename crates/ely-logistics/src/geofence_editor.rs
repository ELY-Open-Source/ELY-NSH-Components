//! 0777 GeofenceEditor: drawing a geofence: its centre placed on a pad, its radius on a slider, a name, and which crossings raise an alert, saved with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, NumberRange, PanelVariant, XYPadEvent, XYPadVariant, button, checkbox_group, panel, slider, text_field, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GeofenceEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GeofenceEditorProps {
    /// The fence's name to start with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// A grid or scope pad.
    #[prop(default)]
    pub variant: Prop<GeofenceEditorVariant>,
}

/// The looks of [`GeofenceEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GeofenceEditorVariant {
    /// A grid pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`GeofenceEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GeofenceEditorEvent {
    /// The fence was saved: name, x, y, radius, then the alerts.
    #[args(fence)]
    Save(Vec<String>),
}

/// drawing a geofence: its centre placed on a pad, its radius on a slider, a name, and which crossings raise an alert, saved with a key.
#[component]
pub fn GeofenceEditor(props: GeofenceEditorProps, cx: Scope<GeofenceEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let centre = signal(vec![0.5f32, 0.5]);
            let radius = signal(500.0f64);
            let name = signal(String::new());
            effect(move || name.set(props.name.get().to_string()));
            let alerts = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::GF_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    text_field().label(copy::GF_NAME()).value(Prop::bind(move || SharedString::from(name.get()))).placeholder(copy::GF_NAME_HINT()).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    xy_pad().label(copy::GF_CENTRE()).labels(split(copy::GF_PAD())).value(Prop::bind(move || centre.get())).on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; centre.set(vec![*x, *y]) })
                        .variant(Prop::bind(move || match props.variant.get() { GeofenceEditorVariant::Grid => XYPadVariant::Grid, GeofenceEditorVariant::Scope => XYPadVariant::Scope }))
                )
                .child(
                    slider().label(copy::GF_RADIUS()).value(Prop::bind(move || vec![radius.get()])).range(NumberRange::new(50.0, 5000.0, 50.0)).format(copy::GF_METRES())
                        .on_change(move |v: &Vec<f64>| if let Some(x) = v.first() { radius.set(*x) })
                )
                .child(
                    checkbox_group().label(copy::GF_ALERTS()).items(split(copy::GF_CROSSINGS())).value(Prop::bind(move || alerts.get())).variant(CheckboxGroupVariant::List)
                        .on_change(move |v: &Vec<String>| alerts.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    button().label(copy::GF_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || name.with(|n| n.trim().is_empty())))
                        .on_press(move || { let c = centre.get(); cx.emit(GeofenceEditorEvent::Save([vec![name.get(), format!("{:.2}", c[0]), format!("{:.2}", c[1]), format!("{:.0}", radius.get())], alerts.with(|a| a.iter().map(|s| s.to_string()).collect())].concat())) })
                )
        })
    })
}
