// FORK P8: type1-encoding-parser 0.1.1 as published on crates.io (from
// https://github.com/jrmuizel/type1-encoding-parser, commit 55d193e28c9a),
// by Jeff Muizelaar, under the MIT licence its manifest declares, the terms
// this crate is under. Carried here so that its recursion can be bounded:
// every recursion in its grammar goes through `call`, and the `call`
// imported below in place of pom's bounds how deep it nests (see
// `bounded_call`). Changed only where marked FORK.

#![allow(dead_code, unused_variables)] // FORK P8: quiet, as upstream built it, its items public

extern crate pom;

use pom::char_class::{alpha, hex_digit, oct_digit, multispace};
use pom::Parser;
use pom::parser::*;
use crate::bounded_call as call; // FORK P8
use pom::DataInput;
use std::collections::HashMap;

use std::str::FromStr;

#[derive(Debug)]
pub enum Value {
    LiteralString(Vec<u8>),
    Name(Vec<u8>),
    Number(String),
    Integer(i64),
    Array(Vec<Value>),
    Procedure(Vec<Value>),
    Operator(String),
    Boolean(bool),
    Dictionary(HashMap<String, Value>),
}

fn hex_char() -> Parser<u8, u8> {
    let number = is_a(hex_digit).repeat(2);
    number.collect().convert(|v|u8::from_str_radix(&String::from_utf8(v).unwrap(), 16))
}

fn comment() -> Parser<u8, ()> {
    sym(b'%') * none_of(b"\r\n").repeat(0..) * eol().discard()
}

fn content_space() -> Parser<u8, ()> {
    is_a(multispace).repeat(0..).discard()
}

fn operator() -> Parser<u8, String> {
    (is_a(alpha) | one_of(b"*'\"")).repeat(1..).convert(|v|String::from_utf8(v))
}

fn oct_char() -> Parser<u8, u8> {
    let number = is_a(oct_digit).repeat(1..4);
    number.collect().convert(|v|u8::from_str_radix(&String::from_utf8(v).unwrap(), 8))
}

fn escape_sequence() -> Parser<u8, Vec<u8>> {
    sym(b'\\') *
        ( sym(b'\\').map(|_| vec![b'\\'])
            | sym(b'(').map(|_| vec![b'('])
            | sym(b')').map(|_| vec![b')'])
            | sym(b'n').map(|_| vec![b'\n'])
            | sym(b'r').map(|_| vec![b'\r'])
            | sym(b't').map(|_| vec![b'\t'])
            | sym(b'b').map(|_| vec![b'\x08'])
            | sym(b'f').map(|_| vec![b'\x0C'])
            | oct_char().map(|c| vec![c])
            | eol()     .map(|_| vec![])
            | empty()   .map(|_| vec![])
        )
}

fn nested_literal_string() -> Parser<u8, Vec<u8>> {
    sym(b'(') *
        ( none_of(b"\\()").repeat(1..)
            | escape_sequence()
            | call(nested_literal_string)
        ).repeat(0..).map(|segments| {
            let mut bytes = segments.into_iter().fold(
                vec![b'('],
                |mut bytes, mut segment| {
                    bytes.append(&mut segment);
                    bytes
                });
            bytes.push(b')');
            bytes
        })
        - sym(b')')
}

fn literal_string() -> Parser<u8, Vec<u8>> {
    sym(b'(') *
        ( none_of(b"\\()").repeat(1..)
            | escape_sequence()
            | nested_literal_string()
        ).repeat(0..).map(|segments|segments.concat())
        - sym(b')')
}

fn name() -> Parser<u8, Vec<u8>> {
    sym(b'/') * (none_of(b" \t\n\r\x0C()<>[]{}/%#") | sym(b'#') * hex_char()).repeat(0..)
}

fn integer() -> Parser<u8, i64> {
    let number = one_of(b"+-").opt() + one_of(b"0123456789").repeat(1..);
    number.collect().convert(|v|String::from_utf8(v)).convert(|s|i64::from_str(&s))
}

fn number() -> Parser<u8, String> {
    let number = one_of(b"+-").opt() +
        ( (one_of(b"0123456789") - one_of(b"0123456789").repeat(0..).discard())
            | (one_of(b"0123456789").repeat(1..) * sym(b'.') - one_of(b"0123456789").repeat(0..))
            | sym(b'.') - one_of(b"0123456789").repeat(1..)
        );
    number.collect().convert(|v|String::from_utf8(v))
}

fn space() -> Parser<u8, ()> {
    ( one_of(b" \t\n\r\0\x0C").repeat(1..).discard()
    ).repeat(0..).discard()
}

// Dictionaries are not mentioned in the CMap spec but are produced by software like Cairo and Skia and supported other by readers
fn dictionary() -> Parser<u8, HashMap<String, Value>> {
    let entry = name() - space() + call(value);
    let entries = seq(b"<<") * space() * entry.repeat(0..) - seq(b">>");
    entries.map(|entries| entries.into_iter().fold(
        HashMap::new(),
        |mut dict: HashMap<String, Value>, (key, value)| { dict.insert(String::from_utf8(key).unwrap(), value); dict }
    ))
}

fn hexadecimal_string() -> Parser<u8, Vec<u8>> {
    sym(b'<') * hex_char().repeat(0..) - sym(b'>')
}

fn eol() -> Parser<u8, u8> {
    sym(b'\r') * sym(b'\n') | sym(b'\n') | sym(b'\r')
}

fn value() -> Parser<u8, Value> {
    ( seq(b"true").map(|_| Value::Boolean(true))
    | seq(b"false").map(|_| Value::Boolean(false))
    | integer().map(|v| Value::Integer(v))
    | number().map(|v| Value::Number(v))
    | name().map(|v| Value::Name(v))
    | operator().map(|v| Value::Operator(v))
    | literal_string().map(|v| Value::LiteralString(v))
    | dictionary().map(|v| Value::Dictionary(v))
    | hexadecimal_string().map(|v| Value::LiteralString(v))
    | array().map(|v| Value::Array(v))
    | procedure().map(|v| Value::Procedure(v))
    ) - content_space()
}



fn array() -> Parser<u8, Vec<Value>> {
    sym(b'[') * space() * call(value).repeat(0..) - sym(b']')
}

fn procedure() -> Parser<u8, Vec<Value>> {
    sym(b'{') * space() * call(value).repeat(0..) - sym(b'}')
}




fn file() -> Parser<u8,Vec<Value>>
{
    ((content_space() * comment()).repeat(0..) * content_space() * value()).repeat(1..)
}

pub fn parse(input: &[u8]) -> Result<Vec<Value>, pom::Error> {
    let input = cleartext(input); // FORK P12
    crate::charge_parsed(input.len()); // FORK P9
    file().parse(&mut DataInput::new(input))
}

// FORK P12: the cleartext part of a Type 1 font's program, which is all of
// it the grammar is handed and charged for: up to and with its first
// `eexec` token, or the whole program where there is none. In the format
// the cleartext part ends with `currentfile eexec`, and "If the keyword
// eexec appears, then the text following must be encrypted" (Adobe Type 1
// Font Format, chapters 2 and 10); this parser does not decrypt it, so
// nothing past `eexec` was ever the font's encoding to it, and it is most
// of an embedded font's bytes, which P9 charged half a unit each though
// the grammar stopped at the first it could not read. The token is looked
// for as the grammar reads one: outside a comment and a literal string, not
// a name (`/eexec`), not part of a longer word. The scan costs a few
// nanoseconds a byte, less than the unit for 64 bytes their stream's
// decoding was charged (P6).
fn cleartext(input: &[u8]) -> &[u8] {
    let delimits = |b: u8| b" \t\r\n\x0C\0()<>[]{}/%".contains(&b);
    let mut strings = 0usize; // literal strings open, one within another
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'\\' if strings > 0 => i += 1,
            b'(' => strings += 1,
            b')' if strings > 0 => strings -= 1,
            b'%' if strings == 0 => while i + 1 < input.len() && !b"\r\n".contains(&input[i + 1]) { i += 1 },
            b'e' if strings == 0 && input[i..].starts_with(b"eexec")
                && (i == 0 || delimits(input[i - 1]) && input[i - 1] != b'/')
                && input.get(i + 5).map_or(true, |&b| delimits(b)) => return &input[..i + 5],
            _ => {}
        }
        i += 1;
    }
    input
}


pub fn get_encoding_map(input: &[u8]) -> Result<HashMap<u32, Vec<u8>>, &'static str> {
    let lexed = parse(&input).expect("failed to parse");

    let mut i = 0;
    let mut map = HashMap::new();
    while i < lexed.len() {
        match lexed[i] {
            Value::Operator(ref o) => {
                match o.as_ref() {
                    "array" => {
                        let count = if let &Value::Integer(ref c) = &lexed[i-1] { Ok(*c) } else { Err("array expected int") }?;
                        let name = if let &Value::Name(ref n) = &lexed[i-2] { Ok(n) } else { Err("expected name") }?;
                        i += 1;
                        if name == b"Encoding" {
                            while i < lexed.len() {
                                match lexed[i] {
                                    Value::Operator(ref o) => {
                                        match o.as_ref() {
                                            "put" => {
                                                let name = if let &Value::Name(ref n) = &lexed[i-1] { Ok(n) } else { Err("expected name") }?;
                                                let id = if let &Value::Integer(ref c) = &lexed[i-2] { Ok(*c) } else { Err("array expected int") }?;
                                                map.insert(id as u32, name.clone());
                                            }
                                            "def" => {
                                                break;
                                            }
                                            _ => {}
                                        }
                                    }
                                    _ => {}
                                }
                                i += 1;
                            }
                        }
                    }
                    _ => { i += 1; }
                }

            }
            _ => { i += 1; }
        }
    }
    Ok(map)

}


#[cfg(test)]
mod tests {
    use super::parse; // FORK P8: a path of the 2018 edition
    use std::fs::File;
    use std::io::BufReader;
    use std::io::Read;

    fn do_parse(input: &[u8]) {
        let result = parse(input).unwrap();
    }
    #[test]
    fn it_works() {
        let comments = b"%foo\n%foo\ntrue";
        do_parse(comments);

        let comments_with_space_inbetween = b"%foo\n\n%foo\ntrue";
        do_parse(comments_with_space_inbetween);

    }
}

// FORK P8: the bound on nesting, on a thread with the stack the PDF job
// gives its parser.
#[cfg(test)]
mod nesting_tests {
    use super::*;

    // Each construct that recurses, and the deepest it parses: arrays,
    // dictionaries and procedures recurse at every level, a string from
    // its third, the first two being parsed without a `call`.
    const DEEPEST: [(&[u8], &[u8], usize); 4] =
        [(b"[", b"]", 64), (b"<</a ", b">>", 64), (b"{", b"}", 64), (b"(", b")", 66)];

    fn nested(open: &[u8], close: &[u8], depth: usize) -> Vec<u8> {
        let mut v = open.repeat(depth);
        v.push(b'1');
        v.extend(close.repeat(depth));
        v
    }

    fn on_the_jobs_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new().stack_size(2 << 20).spawn(f).unwrap().join().unwrap()
    }

    #[test]
    fn nesting_up_to_the_bound_parses() {
        on_the_jobs_stack(|| {
            for (open, close, deepest) in DEEPEST {
                assert_eq!(parse(&nested(open, close, deepest)).unwrap().len(), 1);
            }
        });
    }

    #[test]
    fn nesting_past_the_bound_fails_and_the_stack_holds() {
        on_the_jobs_stack(|| {
            for (open, close, deepest) in DEEPEST {
                for depth in [deepest + 1, 1_000_000] {
                    assert!(parse(&nested(open, close, depth)).is_err());
                    assert_eq!(crate::NESTING.with(|n| n.get()), 0);
                }
            }
            // A font's program read up to the nesting, as up to any bytes
            // the grammar does not match: its encoding is found.
            let mut font = b"/Encoding 256 array\ndup 65 /B put\nreadonly def\n".to_vec();
            font.extend(nested(b"{", b"}", 1_000_000));
            assert_eq!(get_encoding_map(&font).unwrap().get(&65), Some(&b"B".to_vec()));
        });
    }
}

// FORK P12: what of a font's program is handed to the grammar: its
// cleartext part, up to its first `eexec`.
#[cfg(test)]
mod cleartext_tests {
    use super::*;

    const HEAD: &[u8] = b"/Encoding 256 array\ndup 65 /B put\nreadonly def\n";

    #[test]
    fn the_program_is_read_up_to_its_first_eexec() {
        for (tail, read) in vec![
            (&b"currentfile eexec\n\x8f\x01\x99"[..], &b"currentfile eexec"[..]),
            (b"currentfile eexec", b"currentfile eexec"),
            (b"currentfile eexec\r\nd9d66f633b846a98 dup 66 /C put", b"currentfile eexec"),
            (b"currentfile\teexec{dup 66 /C put}", b"currentfile\teexec"),
            (b"currentfile eexec currentfile eexec", b"currentfile eexec"),
            (b"(a string) eexec", b"(a string) eexec"),
        ] {
            let program = [HEAD, tail].concat();
            assert_eq!(cleartext(&program), &[HEAD, read].concat()[..], "{:?}", String::from_utf8_lossy(tail));
        }
    }

    #[test]
    fn an_eexec_that_is_no_token_is_read_past() {
        for tail in vec![
            &b"% this font is encrypted by eexec\ndup 66 /C put"[..],
            b"/Notice (made with eexec \\) and ( eexec )) readonly def",
            b"/eexec 1 def",
            b"/Weight (Regular) readonly def eexecute noeexec eexec2",
            b"",
        ] {
            let program = [HEAD, tail].concat();
            assert_eq!(cleartext(&program), &program[..], "{:?}", String::from_utf8_lossy(tail));
        }
    }

    #[test]
    fn the_encoding_read_is_the_cleartext_parts() {
        let mut program = HEAD.to_vec();
        program.extend(b"currentfile eexec\n/Encoding 256 array\ndup 66 /C put\nreadonly def\n");
        let map = get_encoding_map(&program).unwrap();
        assert_eq!((map.get(&65), map.get(&66)), (Some(&b"B".to_vec()), None));
    }
}
