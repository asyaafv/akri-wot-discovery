//! Reads a W3C Thing Description (TD): the JSON file a device publishes about itself.
//!
//! The tests at the bottom say what `parse_td` must do.
//! Run them with:  bash scripts/check.sh td

/// The parts of a Thing Description this handler needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    /// The Thing's own id. The standard makes this optional.
    pub id: Option<String>,
    pub title: String,
}

/// Why a Thing Description was rejected.
#[derive(Debug, Clone, PartialEq)]
pub enum TdError {
    /// The text is not valid JSON.
    NotJson,
    /// A field the standard requires is missing. Holds the field's name.
    MissingField(&'static str),
}

/// Fields every Thing Description must have (WoT TD 1.1).
pub const REQUIRED_FIELDS: [&str; 4] = ["@context", "title", "security", "securityDefinitions"];

/// Turns the text of a Thing Description into a `Thing`, or says what is wrong with it.
pub fn parse_td(text: &str) -> Result<Thing, TdError> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|_| TdError::NotJson)?;
    for field in REQUIRED_FIELDS {
        if v.get(field).is_none() {
            return Err(TdError::MissingField(field));
        }
    }

    let title = v["title"]
        .as_str()
        .ok_or(TdError::MissingField("title"))?
        .to_string();
    let id = v["id"].as_str().map(|s| s.to_string());

    Ok(Thing { id, title })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUMP: &str = r#"{
        "@context": "https://www.w3.org/2022/wot/td/v1.1",
        "id": "urn:example:pump-1",
        "title": "Pump 1",
        "securityDefinitions": { "nosec_sc": { "scheme": "nosec" } },
        "security": "nosec_sc"
    }"#;

    /// The pump, with one field taken out.
    fn pump_without(field: &str) -> String {
        let mut pump: serde_json::Value = serde_json::from_str(PUMP).unwrap();
        pump.as_object_mut().unwrap().remove(field);
        pump.to_string()
    }

    #[test]
    fn step1_reads_title_and_id() {
        let thing = parse_td(PUMP).unwrap();
        assert_eq!(thing.title, "Pump 1");
        assert_eq!(thing.id, Some("urn:example:pump-1".to_string()));
    }

    #[test]
    fn step2_id_is_optional() {
        let thing = parse_td(&pump_without("id")).unwrap();
        assert_eq!(thing.id, None);
    }

    #[test]
    fn step3_bad_json_is_an_error_not_a_crash() {
        assert_eq!(parse_td("<html>404</html>"), Err(TdError::NotJson));
    }

    #[test]
    fn step4_names_the_missing_field() {
        for field in REQUIRED_FIELDS {
            assert_eq!(
                parse_td(&pump_without(field)),
                Err(TdError::MissingField(field))
            );
        }
    }

    #[test]
    fn step5_title_must_be_text() {
        let odd = PUMP.replace("\"Pump 1\"", "42");
        assert_eq!(parse_td(&odd), Err(TdError::MissingField("title")));
    }
}
