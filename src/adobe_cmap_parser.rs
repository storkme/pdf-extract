// FORK P8: adobe-cmap-parser 0.4.1 as published on crates.io (from
// https://github.com/jrmuizel/adobe-cmap-parser, commit ac107d55f0d3), by
// Jeff Muizelaar, under the MIT licence its manifest declares, the terms
// this crate is under. Carried here so that its recursion can be bounded:
// every recursion in its grammar goes through `call`, and the `call`
// imported below in place of pom's bounds how deep it nests (see
// `bounded_call`). Changed only where marked FORK; its one test, which
// reads a file the crate does not ship, is left out.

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
    sym(b'<') * (space() * hex_char()).repeat(0..) - (space() * sym(b'>'))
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
    ) - content_space()
}



fn array() -> Parser<u8, Vec<Value>> {
    sym(b'[') * space() * call(value).repeat(0..) - sym(b']')
}


fn file() -> Parser<u8,Vec<Value>>
{
    ( comment().repeat(0..) * content_space() * value()).repeat(1..)
}

pub fn parse(input: &[u8]) -> Result<Vec<Value>, pom::Error> {
    crate::charge_parsed(input.len()); // FORK P9
    file().parse(&mut DataInput::new(input))
}

fn as_code(str: &[u8]) -> u32 {
    let mut code: u32 = 0;
    for c in str {
        code = (code << 8) | (*c as u32);
    }
    code
}

/// Return a mapping from character codes to Unicode character sequences expressed in UTF-16BE encoding.
pub fn get_unicode_map(input: &[u8]) -> Result<HashMap<u32, Vec<u8>>, &'static str> {
    let lexed = parse(&input).expect("failed to parse");

    let mut i = 0;
    let mut map = HashMap::new();
    while i < lexed.len() {
        match lexed[i] {
            Value::Operator(ref o) => {
                match o.as_ref() {
                    "beginbfchar" => {
                        let count = if let &Value::Integer(ref c) = &lexed[i-1] { Ok(*c) } else { Err("beginbfchar exected int") }?;
                        i += 1;
                        for _ in 0..count {
                            let char_code = if let &Value::LiteralString(ref s) = &lexed[i] { Ok(s) } else { Err("beginbfchar exected hexstring") }?;
                            let uni_code = if let &Value::LiteralString(ref s) = &lexed[i+1] { Ok(s) } else { Err("beginbfchar exected hexstring") }?;
                            //let char_code =
                            map.insert(as_code(char_code), uni_code.clone());
                            i += 2;
                        }
                        i += 1;
                    }
                    "beginbfrange" => {
                        let count = if let &Value::Integer(ref c) = &lexed[i-1] { Ok(*c) } else { Err("beginbfrange exected int") }?;
                        i += 1;
                        for _ in 0..count {
                            let lower_code = if let &Value::LiteralString(ref s) = &lexed[i] { Ok(as_code(s)) } else { Err("beginbfrange exected hexstring") }?;
                            let upper_code = if let &Value::LiteralString(ref s) = &lexed[i+1] { Ok(as_code(s)) } else { Err("beginbfrange exected hexstring") }?;
                            match &lexed[i+2] {
                                &Value::LiteralString(ref start) => {
                                    match start.len() {
                                        4 => {
                                            crate::charge_work((upper_code as u64 + 1).saturating_sub(lower_code as u64)); // FORK P9: a unit a code
                                            let val = as_code(start);
                                            for c in lower_code..=upper_code {
                                                let code = val + (c - lower_code);
                                                map.insert(c, code.to_be_bytes().to_vec());
                                            }
                                        }
                                        2 => {
                                            crate::charge_work((upper_code as u64 + 1).saturating_sub(lower_code as u64)); // FORK P9: a unit a code
                                            let val: u16 = as_code(start) as u16;
                                            for c in lower_code..=upper_code {
                                                let code = val + (c - lower_code) as u16;
                                                map.insert(c, code.to_be_bytes().to_vec());
                                            }
                                        }
                                        _ => {
                                            panic!("bad length of hexstring");
                                        }
                                    }
                                }
                                &Value::Array(ref codes) => {
                                    // inclusive ranges would be nice
                                    let mut i = 0;
                                    if (upper_code - lower_code + 1) as usize != codes.len() {
                                        return Err("bad length of array");
                                    }
                                    for c in lower_code..=upper_code {
                                        map.insert(c, if let &Value::LiteralString(ref s) = &codes[i] { Ok(s.clone()) } else { Err("beginbfrange exected hexstring") }?);
                                        i += 1;
                                    }
                                }
                                _ => { return Err("beginbfrange exected array or literal") }
                            }
                            i += 3;
                        }
                        i += 1;
                    }
                    _ => { i += 1; }
                }

            }
            _ => { i += 1; }
        }
    }
    Ok(map)

}

fn as_code_range(start_chars: &Vec<u8>, end_chars: &Vec<u8>) -> CodeRange {
    let mut start = 0;
    let mut end = 0;
    assert!(start_chars.len() == end_chars.len());
    for i in 0..start_chars.len() {
        start = (start << 8) | (start_chars[i] as u32);
        end = (end << 8) | (end_chars[i] as u32);
    }
    let width = start_chars.len() as u32; // FORK P17: its bytes, which its hex strings hold as bytes, where it took half of them
    CodeRange { start, end, width }
}

// FORK P17: the hex string `v` holds, if it is one
fn hex(v: Option<&Value>) -> Option<&Vec<u8>> {
    if let Some(Value::LiteralString(s)) = v { Some(s) } else { None }
}

#[derive(Debug)]
pub struct CodeRange {
    pub width: u32,
    pub start: u32,
    pub end: u32,
}

impl CodeRange {
    // FORK P17: whether `code`, of `width` bytes, is in the range by the
    // format's rule, each of its bytes between the bounds' bytes in the same
    // place, so that <8140> <9ffc> holds 0x9f40 and not 0x81ff
    pub fn holds(&self, code: u32) -> bool {
        (0..self.width).all(|k| {
            let byte = |v: u32| (v >> (8 * k)) & 0xff;
            byte(self.start) <= byte(code) && byte(code) <= byte(self.end)
        })
    }
}

#[derive(Debug)]
pub struct CIDRange {
    pub src_code_lo: u32,
    pub src_code_hi: u32,
    #[allow(non_snake_case)]
    pub dst_CID_lo: u32,
}

#[derive(Debug)]
pub struct ByteMapping {
    pub codespace: Vec<CodeRange>,
    pub cid: Vec<CIDRange>,
}

pub fn get_byte_mapping(input: &[u8]) -> Result<ByteMapping, &'static str> {
    let lexed = parse(&input).expect("failed to parse");

    let mut i = 0;
    let mut result = ByteMapping { codespace: Vec::new(), cid: Vec::new() };
    while i < lexed.len() {
        match lexed[i] {
            Value::Operator(ref o) => {
                match o.as_ref() {
                    // FORK P17: in both blocks an entry not of the block's form, or past
                    // the input's end, ends the block, where it failed the whole map, and
                    // what follows is read on from there; a count missing, before the
                    // input's first value too, fails it as before
                    "begincodespacerange" => {
                        let count = if let Some(&Value::Integer(c)) = i.checked_sub(1).and_then(|j| lexed.get(j)) { Ok(c) } else { Err("begincodespacerange exected int") }?; // FORK P17
                        i += 1;
                        for _ in 0..count {
                            let (Some(start), Some(end)) = (hex(lexed.get(i)), hex(lexed.get(i + 1))) else { break }; // FORK P17
                            // FORK P17: a range whose bounds differ in length, where it panicked,
                            // or are of no bytes or past 4, holds no code and is not kept
                            if start.len() == end.len() && (1..=4).contains(&start.len()) {
                                result.codespace.push(as_code_range(start, end));
                            }
                            i += 2;
                        }
                    }
                    "begincidrange" => {
                        let count = if let Some(&Value::Integer(c)) = i.checked_sub(1).and_then(|j| lexed.get(j)) { Ok(c) } else { Err("begincidrange exected int") }?; // FORK P17
                        i += 1;
                        for _ in 0..count {
                            let (Some(start), Some(end), Some(&Value::Integer(first))) = (hex(lexed.get(i)), hex(lexed.get(i + 1)), lexed.get(i + 2)) else { break }; // FORK P17
                            // FORK P17: a range whose first CID is no u32, which was cut to one,
                            // maps no code and is not kept
                            if (0..=u32::MAX as i64).contains(&first) {
                                result.cid.push(CIDRange { src_code_lo: as_code(start), src_code_hi: as_code(end), dst_CID_lo: first as u32 });
                            }
                            i += 3; // FORK P17: three values a range, where it stepped two and failed at a block's second
                        }
                    }
                    _ => { i += 1; }
                }

            }
            _ => { i += 1; }
        }
    }
    Ok(result)

}

// FORK P8: the bound on nesting, on a thread with the stack the PDF job
// gives its parser.
#[cfg(test)]
mod tests {
    use super::*;

    // Each construct that recurses, and the deepest it parses: arrays and
    // dictionaries recurse at every level, a string from its third, the
    // first two being parsed without a `call`.
    const DEEPEST: [(&[u8], &[u8], usize); 3] = [(b"[", b"]", 64), (b"<</a ", b">>", 64), (b"(", b")", 66)];

    fn nested(open: &[u8], close: &[u8], depth: usize) -> Vec<u8> {
        let mut v = open.repeat(depth);
        v.push(b'1');
        v.extend(close.repeat(depth));
        v
    }

    fn on_the_jobs_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new().stack_size(2 << 20).spawn(f).unwrap().join().unwrap()
    }

    fn nesting_now() -> u32 {
        crate::NESTING.with(|n| n.get())
    }

    #[test]
    fn nesting_up_to_the_bound_parses() {
        on_the_jobs_stack(|| {
            for (open, close, deepest) in DEEPEST {
                assert_eq!(parse(&nested(open, close, deepest)).unwrap().len(), 1);
            }
            let values = parse(&nested(b"[", b"]", 64)).unwrap();
            let (mut value, mut depth) = (&values[0], 0);
            while let Value::Array(inner) = value {
                value = &inner[0];
                depth += 1;
            }
            assert_eq!(depth, 64);
        });
    }

    #[test]
    fn nesting_past_the_bound_fails_and_the_stack_holds() {
        on_the_jobs_stack(|| {
            for (open, close, deepest) in DEEPEST {
                for depth in [deepest + 1, 1_000_000] {
                    assert!(parse(&nested(open, close, depth)).is_err());
                    assert_eq!(nesting_now(), 0);
                }
            }
            // What comes before the nesting is read, as before any bytes
            // the grammar does not match.
            let mut cmap = b"1 beginbfchar\n<41> <0042>\nendbfchar\n".to_vec();
            cmap.extend(nested(b"[", b"]", 1_000_000));
            assert_eq!(parse(&cmap).unwrap().len(), 5);
            assert_eq!(get_unicode_map(&cmap).unwrap().get(&0x41), Some(&vec![0, 0x42]));
        });
    }

    fn cid_ranges(cmap: &[u8]) -> Vec<(u32, u32, u32)> {
        get_byte_mapping(cmap).unwrap().cid.iter().map(|r| (r.src_code_lo, r.src_code_hi, r.dst_CID_lo)).collect()
    }

    fn code_spaces(cmap: &[u8]) -> Vec<(u32, u32, u32)> {
        get_byte_mapping(cmap).unwrap().codespace.iter().map(|r| (r.start, r.end, r.width)).collect()
    }

    // FORK P17: each range of a begincidrange block is three values, its
    // first and last codes and its first CID; the block was read two to a
    // range, so that a block of two ranges or more failed at its second.
    #[test]
    fn every_range_of_a_cidrange_block_is_read() {
        assert_eq!(cid_ranges(b"1 begincodespacerange <0000> <ffff> endcodespacerange\n\
                                3 begincidrange <0000> <00ff> 0 <0100> <01ff> 500 <0300> <0300> 7 endcidrange\n"),
                   [(0, 0xff, 0), (0x100, 0x1ff, 500), (0x300, 0x300, 7)]);
    }

    // FORK P17: a code space's width is the bytes of its codes, which its
    // hex strings hold as bytes, not as digits; it was taken as half of
    // them, so that two-byte codes were read a byte at a time and one-byte
    // codes not at all.
    #[test]
    fn a_code_spaces_width_is_the_bytes_of_its_codes() {
        assert_eq!(code_spaces(b"3 begincodespacerange <00> <80> <8140> <9ffc> <a0a0a0> <a0ffff> endcodespacerange\n"),
                   [(0, 0x80, 1), (0x8140, 0x9ffc, 2), (0xa0a0a0, 0xa0ffff, 3)]);
    }

    // FORK P17: a code is in a code space range by the format's rule, each
    // of its bytes between the bounds' bytes in its place, not by its value
    // between theirs.
    #[test]
    fn a_code_space_range_holds_a_code_byte_by_byte() {
        let range = CodeRange { start: 0x8140, end: 0x9ffc, width: 2 };
        let held: Vec<bool> = [0x8140, 0x9ffc, 0x9f40, 0x8a7e, 0x81ff, 0x8200, 0x813f, 0xa040].iter().map(|&c| range.holds(c)).collect();
        assert_eq!(held, [true, true, true, true, false, false, false, false]);
    }

    // FORK P17: a block whose entries end before its count, at its end
    // operator or at the input's end, keeps the entries it has, where the
    // whole map failed; what follows it is read on.
    #[test]
    fn a_block_cut_short_keeps_the_entries_it_has() {
        assert_eq!(cid_ranges(b"3 begincidrange <0000> <00ff> 0 <0100> <01ff> 500 endcidrange\n1 begincidrange <0300> <0300> 7 endcidrange\n"),
                   [(0, 0xff, 0), (0x100, 0x1ff, 500), (0x300, 0x300, 7)]);
        assert_eq!(cid_ranges(b"2 begincidrange <0000> <00ff> 0 <0100>"), [(0, 0xff, 0)]);
        assert_eq!(cid_ranges(b"2 begincidrange <0000> <00ff> 0 <0100> <01ff>"), [(0, 0xff, 0)]);
        assert_eq!(code_spaces(b"4 begincodespacerange <00> <80> endcodespacerange\n"), [(0, 0x80, 1)]);
        assert_eq!(code_spaces(b"2 begincodespacerange <00> <80> <81>"), [(0, 0x80, 1)]);
    }

    // FORK P17: a block of no entries, or a count below none, reads as no
    // ranges.
    #[test]
    fn an_empty_block_reads_as_no_ranges() {
        let mapping = get_byte_mapping(b"0 begincodespacerange endcodespacerange\n0 begincidrange endcidrange\n-5 begincidrange <00> <ff> 0 endcidrange\n").unwrap();
        assert_eq!((mapping.codespace.len(), mapping.cid.len()), (0, 0));
    }

    // FORK P17: a code space range of no bytes, or of more than four, which
    // no code can match, or whose bounds differ in length, which panicked,
    // is not kept, and the others are.
    #[test]
    fn a_code_space_range_no_code_can_match_is_not_kept() {
        assert_eq!(code_spaces(b"4 begincodespacerange <> <> <0000000000> <ffffffffff> <00> <ffff> <0000> <ffff> endcodespacerange\n"),
                   [(0, 0xffff, 2)]);
    }

    // FORK P17: a cid range whose first CID is not a u32, which was cut to
    // one, -1 to 4,294,967,295, is not kept; a range whose last code is
    // before its first is kept and holds no code.
    #[test]
    fn a_cid_range_whose_first_cid_is_no_u32_is_not_kept() {
        assert_eq!(cid_ranges(b"4 begincidrange <0000> <00ff> -1 <0100> <01ff> 4294967296 <0200> <02ff> 4294967295 <0305> <0300> 9 endcidrange\n"),
                   [(0x200, 0x2ff, u32::MAX), (0x305, 0x300, 9)]);
    }

    // FORK P17: a block with no count before it, at the input's first
    // value, fails the map as a missing count does, where it panicked.
    #[test]
    fn a_block_at_the_first_value_fails_as_one_with_no_count() {
        assert!(get_byte_mapping(b"begincidrange <00> <ff> 0 endcidrange\n").is_err());
        assert!(get_byte_mapping(b"begincodespacerange <00> <ff> endcodespacerange\n").is_err());
    }
}
