use std::collections::HashMap;

type JsonObject = HashMap<String, JsonValue>;

type JsonArray = Vec<JsonValue>;

enum JsonValue {
    String(String),
    Number(JsonNumber),
    Object(JsonObject),
    Array(JsonArray),
    Boolean(bool),
    Null,
}
