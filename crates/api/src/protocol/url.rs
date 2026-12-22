use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Serialize;

pub fn expand(template: &str, params: &impl Serialize) -> String {
    let encoded = serde_urlencoded::to_string(params).expect("route params are always encodable");
    let fields: Vec<(String, String)> =
        serde_urlencoded::from_str(&encoded).expect("encoded route params are always decodable");

    let mut path = template.to_owned();
    let mut query = Vec::new();
    for (key, value) in fields {
        let placeholder = format!("{{{key}}}");
        if template.contains(&placeholder) {
            let segment = utf8_percent_encode(&value, NON_ALPHANUMERIC).to_string();
            path = path.replace(&placeholder, &segment);
        } else {
            query.push((key, value));
        }
    }
    if query.is_empty() {
        return path;
    }
    let query = serde_urlencoded::to_string(query).expect("a query is always encodable");
    format!("{path}?{query}")
}
