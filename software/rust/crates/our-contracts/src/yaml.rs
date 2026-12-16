use crate::ContractError;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Number, Value};

#[derive(Debug, Clone)]
struct YamlLine {
    line_num: usize,
    indent: usize,
    text: String,
}

pub fn from_yaml_str<T: DeserializeOwned>(input: &str) -> Result<T, ContractError> {
    let parsed_json = parse_yaml_to_json(input)?;
    Ok(serde_json::from_value(parsed_json)?)
}

pub fn parse_yaml_to_json(input: &str) -> Result<Value, ContractError> {
    let lines = preprocess_lines(input)?;
    if lines.is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    let (val, next_idx) = parse_block(&lines, 0, lines[0].indent, 0)?;
    if next_idx < lines.len() {
        return Err(ContractError::YamlParse {
            line: lines[next_idx].line_num,
            message: format!("unexpected trailing content: {}", lines[next_idx].text),
        });
    }
    Ok(val)
}

pub fn to_yaml<T: Serialize>(value: &T) -> Result<String, ContractError> {
    let json_val = serde_json::to_value(value)?;
    let mut out = String::new();
    write_yaml_value(&json_val, 0, false, &mut out);
    Ok(out)
}

fn preprocess_lines(input: &str) -> Result<Vec<YamlLine>, ContractError> {
    let mut out = Vec::new();
    for (idx, raw) in input.lines().enumerate() {
        let stripped = strip_comment(raw);
        let trimmed_end = stripped.trim_end();
        if trimmed_end.trim().is_empty() {
            continue;
        }
        let leading_ws = trimmed_end.bytes().take_while(|b| *b == b' ' || *b == b'\t').count();
        if trimmed_end.as_bytes()[..leading_ws].contains(&b'\t') {
            return Err(ContractError::YamlParse {
                line: idx + 1,
                message: "tabs are not permitted in YAML indentation".to_string(),
            });
        }
        let indent = leading_ws;
        let text = trimmed_end[indent..].to_string();
        if text == "---" || text == "..." {
            continue;
        }
        out.push(YamlLine {
            line_num: idx + 1,
            indent,
            text,
        });
    }
    Ok(out)
}

fn strip_comment(line: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && b == b'\\' {
            escaped = true;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
        } else if b == b'"' && !in_single {
            in_double = !in_double;
        } else if b == b'#' && !in_single && !in_double {
            if i == 0 || bytes[i - 1].is_ascii_whitespace() {
                return &line[..i];
            }
        }
    }
    line
}

const MAX_YAML_DEPTH: usize = 64;

fn parse_block(
    lines: &[YamlLine],
    start: usize,
    expected_indent: usize,
    depth: usize,
) -> Result<(Value, usize), ContractError> {
    if depth > MAX_YAML_DEPTH {
        let line_num = lines.get(start).map(|l| l.line_num).unwrap_or(1);
        return Err(ContractError::YamlParse {
            line: line_num,
            message: format!("YAML nesting exceeds maximum depth of {}", MAX_YAML_DEPTH),
        });
    }
    if start >= lines.len() {
        return Ok((Value::Null, start));
    }
    let first = &lines[start];
    if is_seq_item(&first.text) {
        parse_sequence(lines, start, expected_indent, depth + 1)
    } else if split_mapping_kv(&first.text).is_some() {
        parse_mapping(lines, start, expected_indent, depth + 1)
    } else {
        let scalar = parse_scalar(&first.text, first.line_num, depth)?;
        Ok((scalar, start + 1))
    }
}

fn is_seq_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

fn parse_sequence(
    lines: &[YamlLine],
    mut idx: usize,
    seq_indent: usize,
    depth: usize,
) -> Result<(Value, usize), ContractError> {
    if depth > MAX_YAML_DEPTH {
        let line_num = lines.get(idx).map(|l| l.line_num).unwrap_or(1);
        return Err(ContractError::YamlParse {
            line: line_num,
            message: format!("YAML nesting exceeds maximum depth of {}", MAX_YAML_DEPTH),
        });
    }
    let mut items = Vec::new();
    while idx < lines.len() {
        let line = &lines[idx];
        if line.indent < seq_indent {
            break;
        }
        if line.indent > seq_indent {
            return Err(ContractError::YamlParse {
                line: line.line_num,
                message: "unexpected indentation inside sequence".to_string(),
            });
        }
        if !is_seq_item(&line.text) {
            break;
        }
        let rest = if line.text == "-" {
            ""
        } else {
            line.text[2..].trim_start()
        };
        if rest.is_empty() {
            idx += 1;
            if idx < lines.len() && lines[idx].indent > seq_indent {
                let child_indent = lines[idx].indent;
                let (val, next) = parse_block(lines, idx, child_indent, depth + 1)?;
                items.push(val);
                idx = next;
            } else {
                items.push(Value::Null);
            }
        } else if let Some((k, v)) = split_mapping_kv(rest) {
            let map_indent = line.indent + (line.text.len() - rest.len());
            let mut synthetic = Vec::new();
            let first_val = if v.is_empty() {
                String::new()
            } else {
                format!(" {}", v)
            };
            synthetic.push(YamlLine {
                line_num: line.line_num,
                indent: map_indent,
                text: format!("{}:{}", k, first_val),
            });
            let mut look = idx + 1;
            while look < lines.len() {
                if lines[look].indent < map_indent {
                    break;
                }
                if lines[look].indent == map_indent && is_seq_item(&lines[look].text) {
                    break;
                }
                synthetic.push(lines[look].clone());
                look += 1;
            }
            let (map_val, consumed) = parse_mapping(&synthetic, 0, map_indent, depth + 1)?;
            if consumed != synthetic.len() {
                return Err(ContractError::YamlParse {
                    line: synthetic[consumed].line_num,
                    message: "malformed mapping inside sequence item".to_string(),
                });
            }
            items.push(map_val);
            idx = look;
        } else {
            let scalar = parse_scalar(rest, line.line_num, depth)?;
            items.push(scalar);
            idx += 1;
        }
    }
    Ok((Value::Array(items), idx))
}

fn parse_mapping(
    lines: &[YamlLine],
    mut idx: usize,
    map_indent: usize,
    depth: usize,
) -> Result<(Value, usize), ContractError> {
    if depth > MAX_YAML_DEPTH {
        let line_num = lines.get(idx).map(|l| l.line_num).unwrap_or(1);
        return Err(ContractError::YamlParse {
            line: line_num,
            message: format!("YAML nesting exceeds maximum depth of {}", MAX_YAML_DEPTH),
        });
    }
    let mut map = Map::new();
    while idx < lines.len() {
        let line = &lines[idx];
        if line.indent < map_indent {
            break;
        }
        if line.indent > map_indent {
            return Err(ContractError::YamlParse {
                line: line.line_num,
                message: format!("unexpected indentation at '{}'", line.text),
            });
        }
        if is_seq_item(&line.text) {
            break;
        }
        let (key_raw, val_raw) = split_mapping_kv(&line.text).ok_or_else(|| {
            ContractError::YamlParse {
                line: line.line_num,
                message: format!("expected 'key: value' mapping entry, got '{}'", line.text),
            }
        })?;
        let key = unquote_key(key_raw, line.line_num)?;
        if val_raw.is_empty() {
            idx += 1;
            if idx < lines.len() && lines[idx].indent > map_indent {
                let child_indent = lines[idx].indent;
                let (child, next) = parse_block(lines, idx, child_indent, depth + 1)?;
                map.insert(key, child);
                idx = next;
            } else if idx < lines.len() && lines[idx].indent == map_indent && is_seq_item(&lines[idx].text) {
                let (child, next) = parse_sequence(lines, idx, map_indent, depth + 1)?;
                map.insert(key, child);
                idx = next;
            } else {
                map.insert(key, Value::Null);
            }
        } else if val_raw == "|" || val_raw == ">" {
            let folded = val_raw == ">";
            idx += 1;
            let mut text_parts = Vec::new();
            let block_indent = if idx < lines.len() && lines[idx].indent > map_indent {
                lines[idx].indent
            } else {
                map_indent + 2
            };
            while idx < lines.len() && lines[idx].indent >= block_indent {
                text_parts.push(lines[idx].text.clone());
                idx += 1;
            }
            let joined = if folded {
                text_parts.join(" ")
            } else {
                text_parts.join("\n")
            };
            map.insert(key, Value::String(joined));
        } else {
            let scalar_val = parse_scalar(val_raw, line.line_num, depth)?;
            map.insert(key, scalar_val);
            idx += 1;
        }
    }
    Ok((Value::Object(map), idx))
}

fn split_mapping_kv(text: &str) -> Option<(&str, &str)> {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && b == b'\\' {
            escaped = true;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
        } else if b == b'"' && !in_single {
            in_double = !in_double;
        } else if b == b':' && !in_single && !in_double {
            let next_is_sep = i + 1 == bytes.len() || bytes[i + 1] == b' ';
            if next_is_sep {
                let key = text[..i].trim();
                let value_str = if i + 1 < text.len() {
                    text[i + 1..].trim()
                } else {
                    ""
                };
                if !key.is_empty() {
                    return Some((key, value_str));
                }
            }
        }
    }
    None
}

fn unquote_key(raw: &str, line_num: usize) -> Result<String, ContractError> {
    if raw.starts_with('"') || raw.starts_with('\'') {
        match parse_quoted_string(raw, line_num)? {
            Value::String(s) => Ok(s),
            _ => unreachable!(),
        }
    } else {
        Ok(raw.to_string())
    }
}

fn parse_scalar(raw: &str, line_num: usize, depth: usize) -> Result<Value, ContractError> {
    let s = raw.trim();
    let is_flow_array = s.starts_with('[') && s.ends_with(']');
    let is_flow_object = s.starts_with('{') && s.ends_with('}');
    if (is_flow_array || is_flow_object) && depth >= MAX_YAML_DEPTH {
        return Err(ContractError::YamlParse {
            line: line_num,
            message: format!("YAML nesting exceeds maximum depth of {}", MAX_YAML_DEPTH),
        });
    }
    if is_flow_array {
        return parse_flow_array(&s[1..s.len() - 1], line_num, depth + 1);
    }
    if is_flow_object {
        return parse_flow_object(&s[1..s.len() - 1], line_num, depth + 1);
    }
    if s.starts_with('"') || s.starts_with('\'') {
        return parse_quoted_string(s, line_num);
    }
    match s {
        "null" | "~" => return Ok(Value::Null),
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        if let Ok(iv) = s.parse::<i64>() {
            return Ok(Value::Number(Number::from(iv)));
        }
        if let Ok(uv) = s.parse::<u64>() {
            return Ok(Value::Number(Number::from(uv)));
        }
    }
    if let Ok(fv) = s.parse::<f64>() {
        if let Some(num) = Number::from_f64(fv) {
            return Ok(Value::Number(num));
        }
    }
    Ok(Value::String(s.to_string()))
}

fn parse_quoted_string(s: &str, line_num: usize) -> Result<Value, ContractError> {
    let quote = s.as_bytes()[0];
    if s.len() < 2 || s.as_bytes()[s.len() - 1] != quote {
        return Err(ContractError::YamlParse {
            line: line_num,
            message: format!("unterminated quoted string: {}", s),
        });
    }
    let inner = &s[1..s.len() - 1];
    if quote == b'\'' {
        return Ok(Value::String(inner.replace("''", "'")));
    }
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => {
                    return Err(ContractError::YamlParse {
                        line: line_num,
                        message: "trailing escape in quoted string".to_string(),
                    });
                }
            }
        } else {
            out.push(ch);
        }
    }
    Ok(Value::String(out))
}

fn split_flow_items(inner: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (i, b) in inner.bytes().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && b == b'\\' {
            escaped = true;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
        } else if b == b'"' && !in_single {
            in_double = !in_double;
        } else if !in_single && !in_double {
            if b == b'[' || b == b'{' {
                depth += 1;
            } else if b == b']' || b == b'}' {
                depth = depth.saturating_sub(1);
            } else if b == b',' && depth == 0 {
                let item = inner[start..i].trim();
                if !item.is_empty() {
                    out.push(item);
                }
                start = i + 1;
            }
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn parse_flow_array(inner: &str, line_num: usize, depth: usize) -> Result<Value, ContractError> {
    let mut items = Vec::new();
    for raw in split_flow_items(inner) {
        items.push(parse_scalar(raw, line_num, depth)?);
    }
    Ok(Value::Array(items))
}

fn parse_flow_object(inner: &str, line_num: usize, depth: usize) -> Result<Value, ContractError> {
    let mut map = Map::new();
    for raw in split_flow_items(inner) {
        let (raw_key, raw_val) = split_mapping_kv(raw).ok_or_else(|| ContractError::YamlParse {
            line: line_num,
            message: format!("invalid flow object entry: {}", raw),
        })?;
        let key = unquote_key(raw_key, line_num)?;
        let entry_val = parse_scalar(raw_val, line_num, depth)?;
        map.insert(key, entry_val);
    }
    Ok(Value::Object(map))
}

fn write_yaml_value(val: &Value, indent: usize, inline_after_dash: bool, out: &mut String) {
    let pad = " ".repeat(indent);
    match val {
        Value::Null => out.push_str("null\n"),
        Value::Bool(b) => {
            out.push_str(if *b { "true\n" } else { "false\n" });
        }
        Value::Number(n) => {
            out.push_str(&n.to_string());
            out.push('\n');
        }
        Value::String(s) => {
            out.push('"');
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    _ => out.push(ch),
                }
            }
            out.push_str("\"\n");
        }
        Value::Array(arr) => {
            if arr.is_empty() {
                out.push_str("[]\n");
                return;
            }
            if inline_after_dash {
                out.push('\n');
            }
            for item in arr {
                out.push_str(&pad);
                out.push_str("- ");
                match item {
                    Value::Object(map) if !map.is_empty() => {
                        write_yaml_map(map, indent + 2, true, out);
                    }
                    Value::Array(sub) if !sub.is_empty() => {
                        write_yaml_value(&Value::Array(sub.clone()), indent + 2, true, out);
                    }
                    _ => write_yaml_value(item, indent + 2, false, out),
                }
            }
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}\n");
                return;
            }
            write_yaml_map(map, indent, inline_after_dash, out);
        }
    }
}

fn write_yaml_key(k: &str, out: &mut String) {
    let has_reserved_char = k.chars().any(|ch| matches!(ch, ':' | '#' | '"' | '\'' | '\n' | '\r'));
    let needs_quote = k.is_empty() || k.starts_with(' ') || k.ends_with(' ') || has_reserved_char;
    if !needs_quote {
        out.push_str(k);
        return;
    }
    out.push('"');
    for ch in k.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out.push('"');
}

fn write_yaml_map(
    map: &Map<String, Value>,
    indent: usize,
    first_inline: bool,
    out: &mut String,
) {
    let pad = " ".repeat(indent);
    for (idx, (k, v)) in map.iter().enumerate() {
        if !(idx == 0 && first_inline) {
            out.push_str(&pad);
        }
        write_yaml_key(k, out);
        out.push(':');
        match v {
            Value::Object(sub) if !sub.is_empty() => {
                out.push('\n');
                write_yaml_map(sub, indent + 2, false, out);
            }
            Value::Array(arr) if !arr.is_empty() => {
                out.push('\n');
                write_yaml_value(v, indent + 2, false, out);
            }
            _ => {
                out.push(' ');
                write_yaml_value(v, indent + 2, false, out);
            }
        }
    }
}
