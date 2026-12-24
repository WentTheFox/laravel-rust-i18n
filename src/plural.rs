//! The shape of a plural message in the framework's format: an object keyed by CLDR category or `=N`.

use serde_json::{Map, Value};

/// The names of the plural forms, in order.
pub(crate) const CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// Builds a plural object with its forms in the usual order: exact numbers first, then the categories.
pub(crate) fn object(forms: &[(String, String)]) -> Value {
    let mut object = Map::new();
    let exact = forms.iter().filter(|(form, _)| form.starts_with('='));
    let categories = CATEGORIES
        .iter()
        .filter_map(|category| forms.iter().find(|(form, _)| form == category));

    for (form, text) in exact.chain(categories) {
        object.insert(form.clone(), Value::String(text.clone()));
    }

    Value::Object(object)
}

/// Gives a plural object every category, filling the missing ones with `other`.
///
/// Translation platforms such as Crowdin only keep the forms the source has, so a source language with two forms would
/// lose the `few` and `many` of a translation.
pub(crate) fn with_all_categories(value: &mut Value) {
    let Value::Object(forms) = value else {
        return;
    };
    let Some(other) = forms.get("other").cloned() else {
        return;
    };
    let all: Vec<(String, String)> = forms
        .iter()
        .map(|(form, text)| (form.clone(), text.clone()))
        .chain(
            CATEGORIES
                .iter()
                .filter(|category| !forms.contains_key(**category))
                .map(|category| ((*category).to_owned(), other.clone())),
        )
        .filter_map(|(form, text)| text.as_str().map(|text| (form, text.to_owned())))
        .collect();

    *value = object(&all);
}
