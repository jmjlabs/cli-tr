use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write};

#[cfg(feature = "wasm")]
pub mod wasm;

/// Expands tr set syntax including ranges (a-z), escape sequences (\n, \t), and POSIX classes.
pub fn expand_set(spec: &str) -> Result<Vec<char>, String> {
    let chars: Vec<char> = spec.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        // POSIX character classes like [:lower:], [:upper:], [:digit:], [:space:]
        if i + 2 < chars.len() && chars[i] == '[' && chars[i + 1] == ':' {
            if let Some(rel_end) = spec[byte_offset(&chars, i)..].find(":]") {
                let class_name =
                    &spec[byte_offset(&chars, i) + 2..byte_offset(&chars, i) + rel_end];
                match class_name {
                    "lower" => out.extend('a'..='z'),
                    "upper" => out.extend('A'..='Z'),
                    "digit" => out.extend('0'..='9'),
                    "alpha" => {
                        out.extend('A'..='Z');
                        out.extend('a'..='z');
                    }
                    "alnum" => {
                        out.extend('0'..='9');
                        out.extend('A'..='Z');
                        out.extend('a'..='z');
                    }
                    "space" => out.extend([' ', '\t', '\n', '\r', '\x0b', '\x0c']),
                    "blank" => out.extend([' ', '\t']),
                    "punct" => out.extend("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~".chars()),
                    other => return Err(format!("unsupported character class: [:{other}:]")),
                }
                i += class_name.chars().count() + 4;
                continue;
            }
        }

        let current = parse_char(&chars, &mut i);

        // Character range a-z
        if i + 1 < chars.len() && chars[i] == '-' {
            i += 1; // consume '-'
            let end = parse_char(&chars, &mut i);
            if end < current {
                return Err(format!("reversed range: {current}-{end}"));
            }
            out.extend(current..=end);
        } else {
            out.push(current);
        }
    }
    Ok(out)
}

fn byte_offset(chars: &[char], char_idx: usize) -> usize {
    chars[..char_idx].iter().map(|c| c.len_utf8()).sum()
}

fn parse_char(chars: &[char], i: &mut usize) -> char {
    let ch = chars[*i];
    *i += 1;
    if ch == '\\' && *i < chars.len() {
        let esc = chars[*i];
        *i += 1;
        match esc {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '\\' => '\\',
            other => other,
        }
    } else {
        ch
    }
}

#[derive(Debug, Clone)]
pub enum TrMode {
    Translate {
        map: HashMap<char, char>,
        squeeze: HashSet<char>,
    },
    Delete {
        set: HashSet<char>,
        squeeze: HashSet<char>,
    },
    SqueezeOnly {
        set: HashSet<char>,
    },
}

pub fn build_mode(
    delete: bool,
    squeeze: bool,
    set1_spec: &str,
    set2_spec: Option<&str>,
) -> Result<TrMode, String> {
    let set1 = expand_set(set1_spec)?;
    if delete {
        let sq = if squeeze {
            let s2 = set2_spec.ok_or("missing SET2 for -ds")?;
            expand_set(s2)?.into_iter().collect()
        } else {
            HashSet::new()
        };
        return Ok(TrMode::Delete {
            set: set1.into_iter().collect(),
            squeeze: sq,
        });
    }

    if squeeze && set2_spec.is_none() {
        return Ok(TrMode::SqueezeOnly {
            set: set1.into_iter().collect(),
        });
    }

    let s2 = set2_spec.ok_or("missing SET2 for translation")?;
    let set2 = expand_set(s2)?;
    if set2.is_empty() {
        return Err("SET2 must not be empty".to_string());
    }

    let last = *set2.last().unwrap();
    let mut map = HashMap::with_capacity(set1.len());
    for (idx, ch) in set1.into_iter().enumerate() {
        map.insert(ch, *set2.get(idx).unwrap_or(&last));
    }
    let sq = if squeeze {
        set2.into_iter().collect()
    } else {
        HashSet::new()
    };
    Ok(TrMode::Translate { map, squeeze: sq })
}

pub fn tr_stream<R: Read, W: Write>(
    mut reader: R,
    writer: &mut W,
    mode: &TrMode,
) -> io::Result<()> {
    let mut input = String::new();
    reader.read_to_string(&mut input)?;

    let mut out = String::with_capacity(input.len());
    let mut prev_emitted: Option<char> = None;

    for ch in input.chars() {
        match mode {
            TrMode::Delete { set, squeeze } => {
                if set.contains(&ch) {
                    continue;
                }
                if squeeze.contains(&ch) && prev_emitted == Some(ch) {
                    continue;
                }
                out.push(ch);
                prev_emitted = Some(ch);
            }
            TrMode::SqueezeOnly { set } => {
                if set.contains(&ch) && prev_emitted == Some(ch) {
                    continue;
                }
                out.push(ch);
                prev_emitted = Some(ch);
            }
            TrMode::Translate { map, squeeze } => {
                let mapped = *map.get(&ch).unwrap_or(&ch);
                if squeeze.contains(&mapped) && prev_emitted == Some(mapped) {
                    continue;
                }
                out.push(mapped);
                prev_emitted = Some(mapped);
            }
        }
    }
    writer.write_all(out.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn translates_case_using_posix_classes() {
        let mode = build_mode(false, false, "[:lower:]", Some("[:upper:]")).unwrap();
        let mut out = Vec::new();
        tr_stream(Cursor::new("hello 123"), &mut out, &mode).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "HELLO 123");
    }

    #[test]
    fn deletes_and_squeezes_characters() {
        let mode = build_mode(true, true, "0-9", Some(" ")).unwrap();
        let mut out = Vec::new();
        tr_stream(Cursor::new("a12   b34  c"), &mut out, &mode).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "a b c");
    }
}
