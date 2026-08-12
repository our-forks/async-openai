use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Debug, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    None,
    Minimal,
    Low,
    #[default]
    Medium,
    High,
    Xhigh,
    Max,
    Ultra,
}

#[cfg(test)]
mod tests {
    use super::ReasoningEffort;

    #[test]
    fn ultra_round_trips_as_lowercase_wire_value() {
        let json = serde_json::to_string(&ReasoningEffort::Ultra).unwrap();
        assert_eq!(json, r#""ultra""#);
        assert_eq!(
            serde_json::from_str::<ReasoningEffort>(&json).unwrap(),
            ReasoningEffort::Ultra
        );
    }
}
