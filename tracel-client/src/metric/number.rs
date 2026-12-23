use std::convert::Infallible;

use serde::{Deserialize, Serialize};

serde_with::serde_conv!(
    /// JSON has no number for NaN and the infinities: they travel as `"nan"`, `"+inf"` and `"-inf"`.
    pub NonFiniteAsText,
    f64,
    |value: &f64| MetricNumber::from(*value),
    |number: MetricNumber| Ok::<f64, Infallible>(number.into())
);

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum MetricNumber {
    Finite(f64),
    NotFinite(NotFiniteNumber),
}

#[derive(Serialize, Deserialize)]
enum NotFiniteNumber {
    #[serde(rename = "nan")]
    NotANumber,
    #[serde(rename = "+inf")]
    PositiveInfinity,
    #[serde(rename = "-inf")]
    NegativeInfinity,
}

impl From<f64> for MetricNumber {
    fn from(value: f64) -> Self {
        match value {
            f64::INFINITY => Self::NotFinite(NotFiniteNumber::PositiveInfinity),
            f64::NEG_INFINITY => Self::NotFinite(NotFiniteNumber::NegativeInfinity),
            _ if value.is_nan() => Self::NotFinite(NotFiniteNumber::NotANumber),
            _ => Self::Finite(value),
        }
    }
}

impl From<MetricNumber> for f64 {
    fn from(number: MetricNumber) -> Self {
        match number {
            MetricNumber::Finite(value) => value,
            MetricNumber::NotFinite(NotFiniteNumber::NotANumber) => f64::NAN,
            MetricNumber::NotFinite(NotFiniteNumber::PositiveInfinity) => f64::INFINITY,
            MetricNumber::NotFinite(NotFiniteNumber::NegativeInfinity) => f64::NEG_INFINITY,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use serde_with::{DeserializeAs, SerializeAs};

    use super::*;

    fn write(value: f64) -> serde_json::Value {
        NonFiniteAsText::serialize_as(&value, serde_json::value::Serializer).unwrap()
    }

    fn read(value: serde_json::Value) -> Result<f64, serde_json::Error> {
        NonFiniteAsText::deserialize_as(value)
    }

    #[test]
    fn given_a_finite_value_when_writing_it_then_it_is_a_number() {
        assert_eq!(write(0.25), json!(0.25));
    }

    #[test]
    fn given_a_non_finite_value_when_writing_it_then_it_is_its_text() {
        assert_eq!(
            [f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(write),
            [json!("nan"), json!("+inf"), json!("-inf")]
        );
    }

    #[test]
    fn given_an_integer_when_reading_a_value_then_it_is_a_number() {
        assert_eq!(read(json!(12)).unwrap(), 12.0);
    }

    #[test]
    fn given_the_text_of_a_non_finite_value_when_reading_it_then_it_is_that_value() {
        assert!(read(json!("nan")).unwrap().is_nan());
        assert_eq!(read(json!("+inf")).unwrap(), f64::INFINITY);
        assert_eq!(read(json!("-inf")).unwrap(), f64::NEG_INFINITY);
    }

    #[test]
    fn given_another_text_when_reading_a_value_then_it_is_an_error() {
        assert!(read(json!("0.25")).is_err());
    }
}
