//! Lines of the protocol, made at random from the JSON schemas, and what the Rust code reads and
//! writes for them. Half of the lines are damaged, so the messages of refused lines are compared too.

use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};
use studio_control::{decode_request, decode_response, encode_line};

use crate::random::Random;

/// Lines made from the schema of each kind of payload.
const REQUESTS: [(&str, u32); 9] = [
    ("command", 9_000),
    ("batch", 500),
    ("session", 3_000),
    ("live", 2_500),
    ("query", 600),
    ("catalog", 400),
    ("library", 500),
    ("hello", 50),
    ("status", 20),
];
const RESPONSES: u32 = 8_000;
/// Deepest nesting of made values.
const DEPTH: u32 = 12;

const WHOLES: [&str; 12] = [
    "0", "1", "2", "3", "7", "24", "60", "96", "100", "127", "384", "1000",
];
const BORDERS: [&str; 16] = [
    "-1",
    "-128",
    "-129",
    "128",
    "255",
    "256",
    "32767",
    "65535",
    "65536",
    "2147483648",
    "4294967295",
    "4294967296",
    "9223372036854775807",
    "18446744073709551615",
    "18446744073709551616",
    "-9223372036854775809",
];
const REALS: [&str; 24] = [
    "0",
    "1",
    "-1",
    "0.5",
    "0.25",
    "1.0",
    "120",
    "128.5",
    "0.1",
    "0.3333333333333333",
    "-0.0",
    "-0",
    "1e3",
    "1E-3",
    "2.5e+2",
    "1e-7",
    "1.7976931348623157e308",
    "3.4028235677973366e38",
    "0.30000000000000004",
    "16777217",
    "123456789.123456789",
    "9007199254740993",
    "5e-324",
    "18446744073709551616",
];
const TEXTS: [&str; 14] = [
    r#""""#,
    r#""Kick""#,
    r#""Lead 2""#,
    r#""/Samples/Kick 01.wav""#,
    r#""openstudio.synth""#,
    r#""Instruments/Synth/Clean Sine Sub""#,
    r##""#1a2b3c""##,
    r##""#FF8800""##,
    r#""é ü 日本 🎹""#,
    r#""\u00e9\u0001\n\t\"\\\/""#,
    r#""\ud83c\udfb9""#,
    r#""C#5""#,
    r#""4/4""#,
    r#""none""#,
];
const COLORS: [&str; 4] = [
    r##""#1a2b3c""##,
    r##""#FF8800""##,
    r##""#12345""##,
    r##""orange""##,
];
/// What a value turns into when a line is damaged.
const ODD: [&str; 18] = [
    "null",
    "true",
    "false",
    "3",
    "-1",
    "1.5",
    "1e400",
    "99999999999999999999",
    r#""x""#,
    "[]",
    "{}",
    "[1,2]",
    r#"{"a":1}"#,
    r#"{"kind":"nothing"}"#,
    "300",
    "70000",
    "-5",
    r#""none""#,
];

/// A JSON value whose numbers and strings keep their text.
enum Node {
    Raw(String),
    List(Vec<Node>),
    Object(Vec<(String, Node)>),
}

impl Node {
    fn write(&self, out: &mut String, random: &mut Random, spaced: bool) {
        let gap = |out: &mut String, random: &mut Random| {
            if spaced && random.below(4) == 0 {
                out.push(' ');
            }
        };
        match self {
            Self::Raw(text) => out.push_str(text),
            Self::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    gap(out, random);
                    item.write(out, random, spaced);
                    gap(out, random);
                }
                out.push(']');
            }
            Self::Object(fields) => {
                out.push('{');
                for (index, (name, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    gap(out, random);
                    let _ = write!(out, "{}", Value::from(name.as_str()));
                    gap(out, random);
                    out.push(':');
                    gap(out, random);
                    value.write(out, random, spaced);
                }
                gap(out, random);
                out.push('}');
            }
        }
    }

    fn count(&self) -> usize {
        1 + match self {
            Self::Raw(_) => 0,
            Self::List(items) => items.iter().map(Self::count).sum(),
            Self::Object(fields) => fields.iter().map(|(_, value)| value.count()).sum(),
        }
    }

    /// The node with this place in the order of the text.
    fn at(&mut self, mut place: usize) -> Option<&mut Self> {
        if place == 0 {
            return Some(self);
        }
        place -= 1;
        let children: Vec<&mut Self> = match self {
            Self::Raw(_) => Vec::new(),
            Self::List(items) => items.iter_mut().collect(),
            Self::Object(fields) => fields.iter_mut().map(|(_, value)| value).collect(),
        };
        for child in children {
            let count = child.count();
            if place < count {
                return child.at(place);
            }
            place -= count;
        }
        None
    }

    /// Changes one place so that it may no longer fit its type.
    fn damage(&mut self, random: &mut Random) {
        let count = self.count();
        let Some(node) = self.at(random.below(count)) else {
            return;
        };
        match node {
            Self::Object(fields) if !fields.is_empty() && random.below(3) > 0 => {
                let at = random.below(fields.len());
                match random.below(5) {
                    0 | 1 => {
                        fields.remove(at);
                    }
                    2 => fields.insert(at, ("unknown".into(), odd(random))),
                    3 => {
                        let twice = (fields[at].0.clone(), odd(random));
                        fields.push(twice);
                    }
                    _ => fields[at].0.push('x'),
                }
            }
            Self::List(items) if random.below(2) == 0 => items.push(odd(random)),
            _ => *node = odd(random),
        }
    }
}

fn odd(random: &mut Random) -> Node {
    Node::Raw(random.pick(&ODD).to_string())
}

/// Makes values that fit a schema.
struct Maker<'a> {
    root: &'a Value,
    random: Random,
}

impl Maker<'_> {
    fn raw(&mut self, texts: &[&str]) -> Node {
        Node::Raw(self.random.pick(texts).to_string())
    }

    fn make(&mut self, schema: &Value, depth: u32) -> Node {
        if let Some(target) = schema.get("$ref").and_then(Value::as_str) {
            let found = target
                .strip_prefix('#')
                .and_then(|pointer| self.root.pointer(pointer))
                .cloned()
                .unwrap_or(Value::Null);
            let made = self.make(&found, depth);
            return match (made, schema.get("properties")) {
                (Node::Object(mut fields), Some(_)) => {
                    self.properties(schema, depth, &mut fields);
                    Node::Object(fields)
                }
                (made, _) => made,
            };
        }
        if let Some(value) = schema.get("const") {
            return Node::Raw(value.to_string());
        }
        if let Some(Value::Array(values)) = schema.get("enum") {
            let at = self.random.below(values.len());
            return Node::Raw(values[at].to_string());
        }
        for key in ["oneOf", "anyOf"] {
            if let Some(Value::Array(options)) = schema.get(key) {
                let at = self.random.below(options.len());
                let made = self.make(&options[at], depth);
                // A flattened enum stands beside the properties of its struct.
                return match made {
                    Node::Object(mut fields) if schema.get("properties").is_some() => {
                        self.properties(schema, depth, &mut fields);
                        Node::Object(fields)
                    }
                    made => made,
                };
            }
        }
        let kind = match schema.get("type") {
            Some(Value::Array(kinds)) => {
                if self.random.below(4) == 0 {
                    return Node::Raw("null".into());
                }
                kinds[0].clone()
            }
            Some(kind) => kind.clone(),
            None => return odd(&mut self.random),
        };
        match kind.as_str() {
            Some("boolean") => self.raw(&["true", "false"]),
            Some("integer") => self.whole(schema),
            Some("number") => self.raw(&REALS),
            Some("string") => {
                let colored = schema["description"]
                    .as_str()
                    .is_some_and(|text| text.contains("#rrggbb"));
                if colored {
                    self.raw(&COLORS)
                } else {
                    self.raw(&TEXTS)
                }
            }
            Some("array") => self.list(schema, depth),
            Some("object") => {
                let mut fields = Vec::new();
                self.properties(schema, depth, &mut fields);
                if self.random.below(6) == 0 && fields.len() > 1 {
                    let at = self.random.below(fields.len());
                    let field = fields.remove(at);
                    fields.push(field);
                }
                Node::Object(fields)
            }
            _ => Node::Raw("null".into()),
        }
    }

    fn whole(&mut self, schema: &Value) -> Node {
        if self.random.below(12) == 0 {
            return self.raw(&BORDERS);
        }
        match (schema["minimum"].as_i64(), schema["maximum"].as_i64()) {
            (Some(low), Some(high)) => {
                let span = usize::try_from(high - low).unwrap_or(0) + 1;
                let step = i64::try_from(self.random.below(span)).unwrap_or(0);
                Node::Raw((low + step).to_string())
            }
            _ => self.raw(&WHOLES),
        }
    }

    fn list(&mut self, schema: &Value, depth: u32) -> Node {
        if let Some(Value::Array(items)) = schema.get("prefixItems") {
            return Node::List(items.iter().map(|item| self.make(item, depth)).collect());
        }
        let count = match schema["minItems"].as_u64() {
            Some(count) => usize::try_from(count).unwrap_or(0),
            None if depth >= DEPTH => 0,
            None => self.random.below(4),
        };
        let item = schema.get("items").cloned().unwrap_or(Value::Null);
        Node::List((0..count).map(|_| self.make(&item, depth + 1)).collect())
    }

    fn properties(&mut self, schema: &Value, depth: u32, fields: &mut Vec<(String, Node)>) {
        let empty = Map::new();
        let properties = schema["properties"].as_object().unwrap_or(&empty);
        let required: Vec<&str> = schema["required"]
            .as_array()
            .map(|names| names.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        for (name, value) in properties {
            if required.contains(&name.as_str()) || self.random.below(5) < 3 {
                let made = self.make(value, depth + 1);
                fields.push((name.clone(), made));
            }
        }
    }

    /// The line of `node`, damaged half of the time.
    fn line(&mut self, mut node: Node) -> String {
        let damage = self.random.below(8);
        if damage < 3 {
            node.damage(&mut self.random);
        }
        let mut text = String::new();
        let spaced = self.random.below(8) == 0;
        node.write(&mut text, &mut self.random, spaced);
        if damage == 3 {
            let characters: Vec<char> = text.chars().collect();
            let at = self.random.below(characters.len());
            let (before, after) = characters.split_at(at);
            let changed: Vec<char> = match self.random.below(4) {
                0 => before.to_vec(),
                1 => [before, &after[1..]].concat(),
                2 => [before, &['0'], after].concat(),
                _ => {
                    let odd = self
                        .random
                        .pick(&['"', '}', ']', ',', '-', 'e', '\\', '\u{1}']);
                    [before, &[odd], &after[1..]].concat()
                }
            };
            text = changed.into_iter().collect();
        }
        text
    }
}

/// A line and what the Rust code makes of it: the line it writes, or `!` and the message.
fn push<T, E: std::fmt::Display>(out: &mut String, line: &str, read: Result<T, E>)
where
    T: serde::Serialize,
{
    out.push_str(line);
    out.push('\n');
    match read {
        Ok(value) => match encode_line(&value) {
            Ok(text) => out.push_str(&text),
            Err(error) => {
                let _ = writeln!(out, "!{error}");
            }
        },
        Err(error) => {
            let _ = writeln!(out, "!{}", error.to_string().replace('\n', "\\n"));
        }
    }
}

/// Writes `requests.txt` and `responses.txt`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    let schema = serde_json::to_value(studio_control::request_schema())?;
    let mut maker = Maker {
        root: &schema,
        random: Random::new(1),
    };
    let options = schema["$defs"]["RequestPayload"]["oneOf"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut out = String::new();
    for (name, count) in REQUESTS {
        let option = options
            .iter()
            .find(|option| option["properties"].get(name).is_some() || option["const"] == name)
            .ok_or("no such payload")?
            .clone();
        for _ in 0..count {
            let payload = maker.make(&option, 0);
            let id = maker.raw(&WHOLES);
            let line = maker.line(Node::Object(vec![
                ("id".into(), id),
                ("payload".into(), payload),
            ]));
            push(&mut out, &line, decode_request(&line));
        }
    }
    fs::write(folder.join("requests.txt"), out)?;

    let schema = serde_json::to_value(studio_control::response_schema())?;
    let mut maker = Maker {
        root: &schema,
        random: Random::new(2),
    };
    let mut out = String::new();
    for _ in 0..RESPONSES {
        let response = maker.make(&schema, 0);
        let id = maker.raw(&WHOLES);
        let result = Node::Object(vec![("ok".into(), response)]);
        let line = maker.line(Node::Object(vec![
            ("id".into(), id),
            ("result".into(), result),
        ]));
        push(&mut out, &line, decode_response(&line));
    }
    fs::write(folder.join("responses.txt"), out)?;
    Ok(())
}
