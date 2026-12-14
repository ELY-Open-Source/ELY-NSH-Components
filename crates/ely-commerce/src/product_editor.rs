//! 0687 ProductEditor: editing a product in sections: the name and description, the photo uploaded into a frame, the price, and its tags; saved as one. (compose bb3b4726)

use ely_nsh_base::{FormSectionVariant, FormVariant, ImageUploaderVariant, NumberFieldVariant, NumberRange, TextAreaVariant, form, form_section, image_uploader, number_field, tag_input, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductEditorProps {
    /// The product name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The description.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The price.
    #[prop(default)]
    pub price: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Ruled or card sections.
    #[prop(default)]
    pub variant: Prop<ProductEditorVariant>,
}

/// The looks of [`ProductEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductEditorVariant {
    /// Ruled sections.
    #[default]
    Rule,
    /// Card sections.
    Card,
}

/// What a [`ProductEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductEditorEvent {
    /// The product was saved: name, description, price, then the tags.
    #[args(product)]
    Save(Vec<String>),
}

/// editing a product in sections: the name and description, the photo uploaded into a frame, the price, and its tags; saved as one.
#[component]
pub fn ProductEditor(props: ProductEditorProps, cx: Scope<ProductEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let text = signal(String::new());
            let price = signal(0.0f64);
            let tags = signal(Vec::<SharedString>::new());
            effect(move || { name.set(props.title.get().to_string()); text.set(props.description.get().to_string()); price.set(props.price.get()); tags.set(props.tags.get()); });
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { ProductEditorVariant::Rule => FormSectionVariant::Rule, ProductEditorVariant::Card => FormSectionVariant::Card };
            form().title(copy::PE_TITLE()).submit(copy::PE_SAVE()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(ProductEditorEvent::Save([name.get(), text.get(), format!("{:.2}", price.get())].into_iter().chain(tags.get().iter().map(|t| t.to_string())).collect())))
                .child(
                    form_section().title(copy::PE_BASICS()).index(copy::PE_ONE()).expanded(true).expand(copy::PE_EXPAND()).collapse(copy::PE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            text_field().label(copy::PE_NAME()).value(props.title).on_change(move |v: &String| name.set(v.clone()))
                        )
                        .child(
                            text_area().label(copy::PE_DESCRIPTION()).value(props.description).max(2000).variant(TextAreaVariant::Grow).on_change(move |v: &String| text.set(v.clone()))
                        )
                )
                .child(
                    form_section().title(copy::PE_MEDIA()).index(copy::PE_TWO()).expanded(true).expand(copy::PE_EXPAND()).collapse(copy::PE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            image_uploader().label(copy::PE_PHOTO()).labels(split(copy::PE_PHOTO_LABELS())).variant(ImageUploaderVariant::Square)
                        )
                )
                .child(
                    form_section().title(copy::PE_PRICING()).index(copy::PE_THREE()).expanded(true).expand(copy::PE_EXPAND()).collapse(copy::PE_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            number_field().label(copy::PE_PRICE()).value(props.price).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency)
                                .range(NumberRange::new(0.0, 100000.0, 0.01)).on_change(move |x: &f64| price.set(*x))
                        )
                        .child(
                            tag_input().label(copy::PE_TAGS()).tags(Prop::bind(move || tags.get())).add(copy::PE_ADD_TAG()).placeholder(copy::PE_TAG_HINT()).remove(copy::PE_REMOVE_TAG())
                                .on_add(move |t: &String| tags.update(|v| v.push(t.clone().into()))).on_remove(move |i: &u32| tags.update(|v| { v.remove(*i as usize); }))
                        )
                )
        })
    })
}
