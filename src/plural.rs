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
