//! Minimal JSON parser (no external crates) for the poem collection input:
//! {"target":6,"poems":[{"title","author","year","themes":[...],"lines"}]}
//! Portuguese/Spanish key aliases are accepted (titulo/autor/ano/temas/versos).

use crate::nucleo::Poem;

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    fn get(&self, keys: &[&str]) -> Option<&Value> {
        if let Value::Obj(pairs) = self {
            for k in keys {
                if let Some((_, v)) = pairs.iter().find(|(name, _)| name == k) {
                    return Some(v);
                }
            }
        }
        None
    }
    fn as_str(&self) -> Option<&str> {
        if let Value::Str(s) = self {
            Some(s)
        } else {
            None
        }
    }
    fn as_num(&self) -> Option<f64> {
        if let Value::Num(n) = self {
            Some(*n)
        } else {
            None
        }
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn expect(&mut self, c: char) -> Result<(), String> {
        self.skip_ws();
        if self.peek() == Some(c) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' at position {}", c, self.pos))
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        self.skip_ws();
        match self.peek() {
            Some('{') => {
                self.pos += 1;
                let mut pairs = Vec::new();
                self.skip_ws();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Ok(Value::Obj(pairs));
                }
                loop {
                    let key = match self.value()? {
                        Value::Str(s) => s,
                        _ => return Err("object key must be a string".into()),
                    };
                    self.expect(':')?;
                    let val = self.value()?;
                    pairs.push((key, val));
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => self.pos += 1,
                        Some('}') => {
                            self.pos += 1;
                            return Ok(Value::Obj(pairs));
                        }
                        _ => return Err("expected ',' or '}' in object".into()),
                    }
                }
            }
            Some('[') => {
                self.pos += 1;
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Ok(Value::Arr(items));
                }
                loop {
                    items.push(self.value()?);
                    self.skip_ws();
                    match self.peek() {
                        Some(',') => self.pos += 1,
                        Some(']') => {
                            self.pos += 1;
                            return Ok(Value::Arr(items));
                        }
                        _ => return Err("expected ',' or ']' in array".into()),
                    }
                }
            }
            Some('"') => Ok(Value::Str(self.string()?)),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            Some(_) => {
                for (lit, val) in
                    [("true", Value::Bool(true)), ("false", Value::Bool(false)), ("null", Value::Null)]
                {
                    if self.chars[self.pos..].iter().collect::<String>().starts_with(lit) {
                        self.pos += lit.len();
                        return Ok(val);
                    }
                }
                Err(format!("unexpected character at position {}", self.pos))
            }
            None => Err("unexpected end of input".into()),
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return Err("unterminated string".into()),
                Some('"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some('\\') => {
                    self.pos += 1;
                    match self.peek() {
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some('/') => out.push('/'),
                        Some('n') => out.push('\n'),
                        Some('r') => out.push('\r'),
                        Some('t') => out.push('\t'),
                        Some('b') => out.push('\u{0008}'),
                        Some('f') => out.push('\u{000c}'),
                        Some('u') => {
                            let hex: String =
                                self.chars.iter().skip(self.pos + 1).take(4).collect();
                            let code = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "invalid \\u escape".to_string())?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            self.pos += 4;
                        }
                        _ => return Err("invalid escape in string".into()),
                    }
                    self.pos += 1;
                }
                Some(c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
        {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>()
            .map(Value::Num)
            .map_err(|_| format!("invalid number '{}'", text))
    }
}

/// Parse the collection input. Returns (poems, target); target defaults to
/// min(6, collection size) when absent.
pub fn parse_input(input: &str) -> Result<(Vec<Poem>, usize), String> {
    let mut parser = Parser { chars: input.chars().collect(), pos: 0 };
    let root = parser.value()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return Err("trailing content after JSON".into());
    }
    let (items, target_raw) = match &root {
        Value::Arr(items) => (items.clone(), None),
        Value::Obj(_) => {
            let arr = root
                .get(&["poems", "poemas", "acervo", "collection", "coleccion"])
                .ok_or("missing \"poems\" array")?;
            let items = match arr {
                Value::Arr(items) => items.clone(),
                _ => return Err("\"poems\" must be an array".into()),
            };
            let target = root
                .get(&["target", "alvo", "tamanho", "size", "objetivo", "meta"])
                .and_then(|v| v.as_num());
            (items, target)
        }
        _ => return Err("input must be an object or an array of poems".into()),
    };
    let mut poems = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let title = item
            .get(&["title", "titulo", "título"])
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("poem {} missing title", idx + 1))?
            .to_string();
        let author = item
            .get(&["author", "autor", "autora"])
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("poem '{}' missing author", title))?
            .to_string();
        let year = item
            .get(&["year", "ano"])
            .and_then(|v| v.as_num())
            .ok_or_else(|| format!("poem '{}' missing year", title))?;
        let lines = item
            .get(&["lines", "versos", "lineas", "líneas", "verses"])
            .and_then(|v| v.as_num())
            .ok_or_else(|| format!("poem '{}' missing lines", title))?;
        let themes = match item.get(&["themes", "temas"]) {
            Some(Value::Arr(arr)) => arr
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect(),
            Some(Value::Str(s)) => {
                s.split(',').map(|t| t.trim().to_string()).collect()
            }
            _ => return Err(format!("poem '{}' missing themes array", title)),
        };
        poems.push(Poem {
            title,
            author,
            year: year as i32,
            themes,
            lines: if lines < 0.0 { 0 } else { lines as u32 },
        });
    }
    let target = match target_raw {
        Some(t) if t >= 1.0 => t as usize,
        Some(_) => return Err("target size must be at least 1".into()),
        None => poems.len().min(6),
    };
    Ok((poems, target))
}
