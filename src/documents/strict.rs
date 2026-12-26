// SPDX-License-Identifier: MPL-2.0
//! A repeated member in a plan is ambiguous, especially when the second
//! field would silently replace an earlier keyframe array. Reject it while
//! parsing, before construction of the editable intermediate document.
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::fmt;

struct Node(Value);
struct PropertyVisitor;
impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(PropertyVisitor)
    }
}
impl<'de> Visitor<'de> for PropertyVisitor {
    type Value = Node;
    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("a JSON value with unique property names")
    }
    fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
        Ok(Node(Value::Null))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Node, E> {
        Ok(Node(v.into()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Node, E> {
        Ok(Node(v.into()))
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Node, E> {
        Ok(Node(v.into()))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Node, E> {
        Ok(Node(v.into()))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Node, E> {
        Ok(Node(v.into()))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Node, E> {
        Number::from_f64(v)
            .map(|n| Node(Value::Number(n)))
            .ok_or_else(|| E::custom("Non-finite value"))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Node, A::Error> {
        let mut values = Vec::new();
        while let Some(Node(v)) = items.next_element()? {
            values.push(v);
        }
        Ok(Node(Value::Array(values)))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut obj: A) -> Result<Node, A::Error> {
        let mut out = Map::new();
        while let Some(name) = obj.next_key::<String>()? {
            if out.contains_key(&name) {
                return Err(de::Error::custom(format!(
                    "Property {:?} already exists in this object",
                    name.chars().take(100).collect::<String>()
                )));
            }
            out.insert(name, obj.next_value::<Node>()?.0);
        }
        Ok(Node(Value::Object(out)))
    }
}
pub(crate) fn parse(input: &[u8]) -> serde_json::Result<Value> {
    let raw = input.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(input);
    serde_json::from_slice::<Node>(raw).map(|v| v.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_is_local_to_object() -> serde_json::Result<()> {
        assert!(parse(br#"{"layers":[{"values":{"r":1,"r":0}}]}"#).is_err());
        assert!(parse(br#"{"x":0,"\u0078":1}"#).is_err());
        let valid = br#"[{"x":1.2,"track":[2,true,null]},{"x":-7,"label":"Caption"}]"#;
        assert_eq!(parse(valid)?, serde_json::from_slice::<Value>(valid)?);
        Ok(())
    }
}
