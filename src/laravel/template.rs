use laravel::container::Registrar;
use minijinja::value::{Kwargs, Value};
use minijinja::{Environment, Error};

pub(super) fn register(app: &mut Registrar) {
    app.views()
        .minijinja(|environment: &mut Environment<'static>| {
            environment.add_function("__", translate);
            environment.add_function("trans", translate);
            environment.add_function("trans_choice", choose);
            environment.add_function("locale", super::locale);
        });
}

fn arguments(values: &Kwargs) -> Result<Vec<(String, String)>, Error> {
    values
        .args()
        .map(|name| Ok((name.to_owned(), values.get::<Value>(name)?.to_string())))
        .collect()
}

fn borrowed(arguments: &[(String, String)]) -> Vec<(&str, &str)> {
    arguments
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect()
}

fn translate(key: String, values: Kwargs) -> Result<String, Error> {
    Ok(super::__(&key, &borrowed(&arguments(&values)?)))
}

fn choose(key: String, count: Value, values: Kwargs) -> Result<String, Error> {
    Ok(super::trans_choice(
        &key,
        count,
        &borrowed(&arguments(&values)?),
    ))
}
