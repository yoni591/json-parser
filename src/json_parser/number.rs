use std::string::ParseError;

struct JsonNumber(f64);

impl From<f64> for JsonNumber {
    fn from(value: f64) -> Self {
        return JsonNumber(value);
    }
}

impl From<JsonNumber> for f64 {
    fn from(value: JsonNumber) -> Self {
        return value.0;
    }
}

enum ParseState {}

impl TryFrom<&str> for JsonNumber {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let a = 0f64;
    }
}
