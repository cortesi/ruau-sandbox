//! Rendering of the values that a run returns.

use ruau::vm::{MarshaledPair, ValueSnapshot};

/// Nesting depth below which a table is rendered in full.
const MAX_DEPTH: usize = 4;

/// Number of entries of one table that are rendered.
const MAX_ENTRIES: usize = 24;

/// Renders `value` as a Luau expression, where it has one.
#[must_use]
pub fn render_value(value: &ValueSnapshot) -> String {
    let mut text = String::new();
    write_value(&mut text, value, 0);
    text
}

/// Appends the rendering of `value` at nesting `depth`.
fn write_value(text: &mut String, value: &ValueSnapshot, depth: usize) {
    match value {
        ValueSnapshot::Nil => text.push_str("nil"),
        ValueSnapshot::Boolean(value) => text.push_str(&value.to_string()),
        ValueSnapshot::Number(value) => text.push_str(&render_number(*value)),
        ValueSnapshot::Integer(value) => text.push_str(&format!("{value}i")),
        ValueSnapshot::Vector([x, y, z]) => text.push_str(&format!("vector({x}, {y}, {z})")),
        ValueSnapshot::String(bytes) => {
            text.push_str(&format!("{:?}", String::from_utf8_lossy(bytes)));
        }
        ValueSnapshot::Buffer(bytes) => text.push_str(&format!("buffer({} bytes)", bytes.len())),
        ValueSnapshot::Table(pairs) => write_table(text, pairs, depth),
        other => text.push_str(&format!("<{}>", other.type_name())),
    }
}

/// Renders a number as Luau prints it: an integral value has no fraction.
fn render_number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

/// Appends the rendering of a table. An entry of the array part has no key.
fn write_table(text: &mut String, pairs: &[MarshaledPair], depth: usize) {
    if pairs.is_empty() {
        text.push_str("{}");
        return;
    }
    if depth >= MAX_DEPTH {
        text.push_str("{ ... }");
        return;
    }
    text.push_str("{ ");
    let mut next_index = 1.0;
    for (position, pair) in pairs.iter().enumerate() {
        if position > 0 {
            text.push_str(", ");
        }
        if position == MAX_ENTRIES {
            text.push_str(&format!("... {} more", pairs.len() - MAX_ENTRIES));
            break;
        }
        match &pair.key {
            ValueSnapshot::Number(index) if *index == next_index => next_index += 1.0,
            ValueSnapshot::String(key) if is_identifier(key) => {
                text.push_str(&String::from_utf8_lossy(key));
                text.push_str(" = ");
            }
            key => {
                text.push('[');
                write_value(text, key, depth + 1);
                text.push_str("] = ");
            }
        }
        write_value(text, &pair.value, depth + 1);
    }
    text.push_str(" }");
}

/// Whether `key` can be a table key without brackets.
fn is_identifier(key: &[u8]) -> bool {
    let mut bytes = key.iter();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || *first == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}
