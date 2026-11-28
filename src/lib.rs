extern crate lopdf;

use adobe_cmap_parser::{ByteMapping, CodeRange, CIDRange};
use encoding_rs::UTF_16BE;
use lopdf::content::Content;
pub use lopdf::*;
use euclid::*;
use lopdf::encryption::DecryptionError;
use std::fmt::{Debug, Formatter};
extern crate encoding_rs;
extern crate euclid;
extern crate unicode_normalization;
use euclid::vec2;
use unicode_normalization::UnicodeNormalization;
use std::fmt;
use std::str;
use std::fs::File;
use std::slice::Iter;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;
use std::result::Result;
use log::{warn, error, debug};
mod core_fonts;
mod glyphnames;
mod zapfglyphnames;
mod encodings;
mod adobe_cmap_parser; // FORK P8
mod type1_encoding_parser; // FORK P8

pub struct Space;
pub type Transform = Transform2D<f64, Space, Space>;

#[derive(Debug)]
pub enum OutputError
{
    FormatError(std::fmt::Error),
    IoError(std::io::Error),
    PdfError(lopdf::Error)
}

impl std::fmt::Display for OutputError
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            OutputError::FormatError(e) => write!(f, "Formating error: {}", e),
            OutputError::IoError(e) => write!(f, "IO error: {}", e),
            OutputError::PdfError(e) => write!(f, "PDF error: {}", e)
        }
    }
}

impl std::error::Error for OutputError{}

impl From<std::fmt::Error> for OutputError {
    fn from(e: std::fmt::Error) -> Self {
        OutputError::FormatError(e)
    }
}

impl From<std::io::Error> for OutputError {
    fn from(e: std::io::Error) -> Self {
        OutputError::IoError(e)
    }
}

impl From<lopdf::Error> for OutputError {
    fn from(e: lopdf::Error) -> Self {
        OutputError::PdfError(e)
    }
}

macro_rules! dlog {
    ($($e:expr),*) => { {} }
    //($($t:tt)*) => { println!($($t)*) }
}

fn get_info(doc: &Document) -> Option<&Dictionary> {
    match doc.trailer.get(b"Info") {
        Ok(&Object::Reference(ref id)) => {
            match doc.get_object(*id) {
                Ok(&Object::Dictionary(ref info)) => { return Some(info); }
                _ => {}
            }
        }
        _ => {}
    }
    None
}

fn get_catalog(doc: &Document) -> &Dictionary {
    match doc.trailer.get(b"Root").unwrap() {
        &Object::Reference(ref id) => {
            match doc.get_object(*id) {
                Ok(&Object::Dictionary(ref catalog)) => { return catalog; }
                _ => {}
            }
        }
        _ => {}
    }
    panic!();
}

fn get_pages(doc: &Document) -> &Dictionary {
    let catalog = get_catalog(doc);
    match catalog.get(b"Pages").unwrap() {
        &Object::Reference(ref id) => {
            match doc.get_object(*id) {
                Ok(&Object::Dictionary(ref pages)) => { return pages; }
                other => {dlog!("pages: {:?}", other)}
            }
        }
        other => { dlog!("pages: {:?}", other)}
    }
    dlog!("catalog {:?}", catalog);
    panic!();
}

#[allow(non_upper_case_globals)]
const PDFDocEncoding: &'static [u16] = &[
    0x0000, 0x0001, 0x0002, 0x0003, 0x0004, 0x0005, 0x0006, 0x0007, 0x0008,
    0x0009, 0x000a, 0x000b, 0x000c, 0x000d, 0x000e, 0x000f, 0x0010, 0x0011,
    0x0012, 0x0013, 0x0014, 0x0015, 0x0016, 0x0017, 0x02d8, 0x02c7, 0x02c6,
    0x02d9, 0x02dd, 0x02db, 0x02da, 0x02dc, 0x0020, 0x0021, 0x0022, 0x0023,
    0x0024, 0x0025, 0x0026, 0x0027, 0x0028, 0x0029, 0x002a, 0x002b, 0x002c,
    0x002d, 0x002e, 0x002f, 0x0030, 0x0031, 0x0032, 0x0033, 0x0034, 0x0035,
    0x0036, 0x0037, 0x0038, 0x0039, 0x003a, 0x003b, 0x003c, 0x003d, 0x003e,
    0x003f, 0x0040, 0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0046, 0x0047,
    0x0048, 0x0049, 0x004a, 0x004b, 0x004c, 0x004d, 0x004e, 0x004f, 0x0050,
    0x0051, 0x0052, 0x0053, 0x0054, 0x0055, 0x0056, 0x0057, 0x0058, 0x0059,
    0x005a, 0x005b, 0x005c, 0x005d, 0x005e, 0x005f, 0x0060, 0x0061, 0x0062,
    0x0063, 0x0064, 0x0065, 0x0066, 0x0067, 0x0068, 0x0069, 0x006a, 0x006b,
    0x006c, 0x006d, 0x006e, 0x006f, 0x0070, 0x0071, 0x0072, 0x0073, 0x0074,
    0x0075, 0x0076, 0x0077, 0x0078, 0x0079, 0x007a, 0x007b, 0x007c, 0x007d,
    0x007e, 0x0000, 0x2022, 0x2020, 0x2021, 0x2026, 0x2014, 0x2013, 0x0192,
    0x2044, 0x2039, 0x203a, 0x2212, 0x2030, 0x201e, 0x201c, 0x201d, 0x2018,
    0x2019, 0x201a, 0x2122, 0xfb01, 0xfb02, 0x0141, 0x0152, 0x0160, 0x0178,
    0x017d, 0x0131, 0x0142, 0x0153, 0x0161, 0x017e, 0x0000, 0x20ac, 0x00a1,
    0x00a2, 0x00a3, 0x00a4, 0x00a5, 0x00a6, 0x00a7, 0x00a8, 0x00a9, 0x00aa,
    0x00ab, 0x00ac, 0x0000, 0x00ae, 0x00af, 0x00b0, 0x00b1, 0x00b2, 0x00b3,
    0x00b4, 0x00b5, 0x00b6, 0x00b7, 0x00b8, 0x00b9, 0x00ba, 0x00bb, 0x00bc,
    0x00bd, 0x00be, 0x00bf, 0x00c0, 0x00c1, 0x00c2, 0x00c3, 0x00c4, 0x00c5,
    0x00c6, 0x00c7, 0x00c8, 0x00c9, 0x00ca, 0x00cb, 0x00cc, 0x00cd, 0x00ce,
    0x00cf, 0x00d0, 0x00d1, 0x00d2, 0x00d3, 0x00d4, 0x00d5, 0x00d6, 0x00d7,
    0x00d8, 0x00d9, 0x00da, 0x00db, 0x00dc, 0x00dd, 0x00de, 0x00df, 0x00e0,
    0x00e1, 0x00e2, 0x00e3, 0x00e4, 0x00e5, 0x00e6, 0x00e7, 0x00e8, 0x00e9,
    0x00ea, 0x00eb, 0x00ec, 0x00ed, 0x00ee, 0x00ef, 0x00f0, 0x00f1, 0x00f2,
    0x00f3, 0x00f4, 0x00f5, 0x00f6, 0x00f7, 0x00f8, 0x00f9, 0x00fa, 0x00fb,
    0x00fc, 0x00fd, 0x00fe, 0x00ff];

fn pdf_to_utf8(s: &[u8]) -> String {
    charge_work((s.len() / 64) as u64); // FORK P9: about 12 ns a byte
    if s.len() > 2 && s[0] == 0xfe && s[1] == 0xff {
        return UTF_16BE.decode_without_bom_handling_and_without_replacement(&s[2..]).unwrap().to_string()
    } else {
        let r : Vec<u8> = s.iter().map(|x| *x).flat_map(|x| {
               let k = PDFDocEncoding[x as usize];
               vec![(k>>8) as u8, k as u8].into_iter()}).collect();
        return UTF_16BE.decode_without_bom_handling_and_without_replacement(&r).unwrap().to_string()
    }
}

fn to_utf8(encoding: &[u16], s: &[u8]) -> String {
    if s.len() > 2 && s[0] == 0xfe && s[1] == 0xff {
        return UTF_16BE.decode_without_bom_handling_and_without_replacement(&s[2..]).unwrap().to_string()
    } else {
        let r : Vec<u8> = s.iter().map(|x| *x).flat_map(|x| {
            let k = encoding[x as usize];
            vec![(k>>8) as u8, k as u8].into_iter()}).collect();
        return UTF_16BE.decode_without_bom_handling_and_without_replacement(&r).unwrap().to_string()
    }
}


fn maybe_deref<'a>(doc: &'a Document, o: &'a Object) -> &'a Object {
    match o {
        &Object::Reference(r) => doc.get_object(r).expect("missing object reference"),
        _ => o
    }
}

fn maybe_get_obj<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<&'a Object> {
    dict.get(key).map(|o| maybe_deref(doc, o)).ok()
}

// an intermediate trait that can be used to chain conversions that may have failed
trait FromOptObj<'a> {
    fn from_opt_obj(doc: &'a Document, obj: Option<&'a Object>, key: &[u8]) -> Self;
}

// conditionally convert to Self returns None if the conversion failed
trait FromObj<'a> where Self: std::marker::Sized {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<Self>;
}

impl<'a, T: FromObj<'a>> FromOptObj<'a> for Option<T> {
    fn from_opt_obj(doc: &'a Document, obj: Option<&'a Object>, _key: &[u8]) -> Self {
        obj.and_then(|x| T::from_obj(doc,x))
    }
}

impl<'a, T: FromObj<'a>> FromOptObj<'a> for T {
    fn from_opt_obj(doc: &'a Document, obj: Option<&'a Object>, key: &[u8]) -> Self {
        T::from_obj(doc, obj.expect(&String::from_utf8_lossy(key))).expect("wrong type")
    }
}

// we follow the same conventions as pdfium for when to support indirect objects:
// on arrays, streams and dicts
impl<'a, T: FromObj<'a>> FromObj<'a> for Vec<T> {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<Self> {
        maybe_deref(doc, obj).as_array().map(|x| {
            // FORK P9: an array the file sizes, read: a unit for each 16
            // items, about 1 µs with a width map's inserts after
            charge_work((x.len() / 16) as u64);
            x.iter()
                .map(|x| T::from_obj(doc, x).expect("wrong type"))
                .collect()
        }).ok()
    }
}

// XXX: These will panic if we don't have the right number of items
// we don't want to do that
impl<'a, T: FromObj<'a>> FromObj<'a> for [T; 4] {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<Self> {
        maybe_deref(doc, obj).as_array().map(|x| {
            let mut all = x.iter()
                .map(|x| T::from_obj(doc, x).expect("wrong type"));
            [all.next().unwrap(), all.next().unwrap(), all.next().unwrap(), all.next().unwrap()]
        }).ok()
    }
}

impl<'a, T: FromObj<'a>> FromObj<'a> for [T; 3] {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<Self> {
        maybe_deref(doc, obj).as_array().map(|x| {
            let mut all = x.iter()
                .map(|x| T::from_obj(doc, x).expect("wrong type"));
            [all.next().unwrap(), all.next().unwrap(), all.next().unwrap()]
        }).ok()
    }
}

impl<'a> FromObj<'a> for f64 {
    fn from_obj(_doc: &Document, obj: &Object) -> Option<Self> {
        match obj {
            &Object::Integer(i) => Some(i as f64),
            &Object::Real(f) => Some(f.into()),
            _ => None
        }
    }
}

impl<'a> FromObj<'a> for i64 {
    fn from_obj(_doc: &Document, obj: &Object) -> Option<Self> {
        match obj {
            &Object::Integer(i) => Some(i),
            _ => None
        }
    }
}

impl<'a> FromObj<'a> for &'a Dictionary {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<&'a Dictionary> {
        maybe_deref(doc, obj).as_dict().ok()
    }
}

impl<'a> FromObj<'a> for &'a Stream {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<&'a Stream> {
        maybe_deref(doc, obj).as_stream().ok()
    }
}

impl<'a> FromObj<'a> for &'a Object {
    fn from_obj(doc: &'a Document, obj: &'a Object) -> Option<&'a Object> {
        Some(maybe_deref(doc, obj))
    }
}

fn get<'a, T: FromOptObj<'a>>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> T {
    T::from_opt_obj(doc, dict.get(key).ok(), key)
}

fn maybe_get<'a, T: FromObj<'a>>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<T> {
    maybe_get_obj(doc, dict, key).and_then(|o| T::from_obj(doc, o))
}

fn get_name_string<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> String {
    pdf_to_utf8(dict.get(key).map(|o| maybe_deref(doc, o)).unwrap_or_else(|_| panic!("deref")).as_name().expect("name"))
}

#[allow(dead_code)]
fn maybe_get_name_string<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<String> {
    maybe_get_obj(doc, dict, key).and_then(|n| n.as_name().ok()).map(|n| pdf_to_utf8(n))
}

fn maybe_get_name<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<&'a [u8]> {
    maybe_get_obj(doc, dict, key).and_then(|n| n.as_name().ok())
}

fn maybe_get_array<'a>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<&'a Vec<Object>> {
    maybe_get_obj(doc, dict, key).and_then(|n| n.as_array().ok())
}

#[derive(Clone)]
struct PdfSimpleFont<'a> {
    font: &'a Dictionary,
    doc: &'a Document,
    encoding: Option<Vec<u16>>,
    unicode_map: Option<HashMap<u32, String>>,
    widths: HashMap<CharCode, f64>, // should probably just use i32 here
    missing_width: f64,
}

#[derive(Clone)]
struct PdfType3Font<'a> {
    font: &'a Dictionary,
    doc: &'a Document,
    encoding: Option<Vec<u16>>,
    unicode_map: Option<HashMap<CharCode, String>>,
    widths: HashMap<CharCode, f64>, // should probably just use i32 here
}


fn make_font<'a>(doc: &'a Document, font: &'a Dictionary) -> Rc<dyn PdfFont + 'a> {
    // FORK P9: a font built costs up to about 100 µs beside what it reads,
    // a standard font given no widths matching its metrics to its encoding
    charge_work(100);
    let subtype = get_name_string(doc, font, b"Subtype");
    dlog!("MakeFont({})", subtype);
    if subtype == "Type0" {
        Rc::new(PdfCIDFont::new(doc, font))
    } else if subtype == "Type3" {
        Rc::new(PdfType3Font::new(doc, font))
    } else {
        Rc::new(PdfSimpleFont::new(doc, font))
    }
}

fn is_core_font(name: &str) -> bool {
    match name {
        "Courier-Bold" |
        "Courier-BoldOblique" |
        "Courier-Oblique" |
        "Courier" |
        "Helvetica-Bold" |
        "Helvetica-BoldOblique" |
        "Helvetica-Oblique" |
        "Helvetica" |
        "Symbol" |
        "Times-Bold" |
        "Times-BoldItalic" |
        "Times-Italic" |
        "Times-Roman" |
        "ZapfDingbats" => true,
        _ => false,
    }
}

fn encoding_to_unicode_table(name: &[u8]) -> Vec<u16> {
    let encoding = match &name[..] {
        b"MacRomanEncoding" => encodings::MAC_ROMAN_ENCODING,
        b"MacExpertEncoding" => encodings::MAC_EXPERT_ENCODING,
        b"WinAnsiEncoding" => encodings::WIN_ANSI_ENCODING,
        _ => panic!("unexpected encoding {:?}", pdf_to_utf8(name))
    };
    let encoding_table = encoding.iter()
        .map(|x| if let &Some(x) = x { glyphnames::name_to_unicode(x).unwrap() } else { 0 })
        .collect();
    encoding_table
}

/* "Glyphs in the font are selected by single-byte character codes obtained from a string that
    is shown by the text-showing operators. Logically, these codes index into a table of 256
    glyphs; the mapping from codes to glyphs is called the font’s encoding. Each font program
    has a built-in encoding. Under some circumstances, the encoding can be altered by means
    described in Section 5.5.5, “Character Encoding.”
*/
impl<'a> PdfSimpleFont<'a> {
    fn new(doc: &'a Document, font: &'a Dictionary) -> PdfSimpleFont<'a> {
        let base_name = get_name_string(doc, font, b"BaseFont");
        let subtype = get_name_string(doc, font, b"Subtype");

        let encoding: Option<&Object> = get(doc, font, b"Encoding");
        dlog!("base_name {} {} enc:{:?} {:?}", base_name, subtype, encoding, font);
        let descriptor: Option<&Dictionary> = get(doc, font, b"FontDescriptor");
        let mut type1_encoding = None;
        let mut unicode_map = None;
        if let Some(descriptor) = descriptor {
            dlog!("descriptor {:?}", descriptor);
            if subtype == "Type1" {
                let file = maybe_get_obj(doc, descriptor, b"FontFile");
                match file {
                    Some(&Object::Stream(ref s)) => {
                        let s = get_contents(s);
                        //dlog!("font contents {:?}", pdf_to_utf8(&s));
                        type1_encoding = Some(type1_encoding_parser::get_encoding_map(&s).expect("encoding"));
                    }
                    _ => { dlog!("font file {:?}", file) }
                }
            } else if subtype == "TrueType" {
                let file = maybe_get_obj(doc, descriptor, b"FontFile2");
                match file {
                    Some(&Object::Stream(ref s)) => {
                        let _s = get_contents(s);
                        //File::create(format!("/tmp/{}", base_name)).unwrap().write_all(&s);
                    }
                    _ => { dlog!("font file {:?}", file) }
                }
            }

            let font_file3 = get::<Option<&Object>>(doc, descriptor, b"FontFile3");
            match font_file3 {
                Some(&Object::Stream(ref s)) => {
                    let subtype = get_name_string(doc, &s.dict, b"Subtype");
                    dlog!("font file {}, {:?}", subtype, s);
                    let s = get_contents(s);
                    if subtype == "Type1C" {
                        let table = cff_parser::Table::parse(&s).unwrap();
                        //use std::io::Write;
                        //File::create(format!("/tmp/{}", base_name)).unwrap().write_all(&s);
                        
                        let encoding = table.encoding.get_code_to_sid_table(&table.charset);

                        let mapping: HashMap<u32, String> = encoding.into_iter().filter_map(|(cid, sid)| {
                            let name = cff_parser::string_by_id(&table, sid).unwrap();
                            if name == ".notdef" {
                                return None;
                            }
                            let unicode = glyphnames::name_to_unicode(&name).or_else(|| {
                                zapfglyphnames::zapfdigbats_names_to_unicode(name)
                            });
                            if unicode.is_none() {
                                warn!("Couldn't find unicode for {}", name);
                                return None;
                            }
                            let str = String::from_utf16(&[unicode.unwrap()]).unwrap();
                            Some((cid as u32, str))
                        }).collect();
                        unicode_map = Some(mapping);
                    }

                    //
                    //File::create(format!("/tmp/{}", base_name)).unwrap().write_all(&s);
                }
                None => {}
                _ => { dlog!("unexpected") }
            }

            let charset = maybe_get_obj(doc, descriptor, b"CharSet");
            let _charset = match charset {
                Some(&Object::String(ref s, _)) => { Some(pdf_to_utf8(&s)) }
                _ => { None }
            };
            //dlog!("charset {:?}", charset);
        }

        let mut unicode_map = match unicode_map {
            Some(mut unicode_map) => {
                unicode_map.extend(get_unicode_map(doc, font).unwrap_or(HashMap::new()));
                Some(unicode_map)
            }
            None => {
                get_unicode_map(doc, font)
            }
        };


        let mut encoding_table = None;
        match encoding {
            Some(&Object::Name(ref encoding_name)) => {
                dlog!("encoding {:?}", pdf_to_utf8(encoding_name));
                encoding_table = Some(encoding_to_unicode_table(encoding_name));
            }
            Some(&Object::Dictionary(ref encoding)) => {
                //dlog!("Encoding {:?}", encoding);
                let mut table = if let Some(base_encoding) = maybe_get_name(doc, encoding, b"BaseEncoding") {
                    dlog!("BaseEncoding {:?}", base_encoding);
                    encoding_to_unicode_table(base_encoding)
                } else {
                    Vec::from(PDFDocEncoding)
                };
                let differences = maybe_get_array(doc, encoding, b"Differences");
                if let Some(differences) = differences {
                    dlog!("Differences");
                    charge_work((differences.len() / 2) as u64); // FORK P9: a name looked up and mapped, about 0.5 µs
                    let mut code = 0;
                    for o in differences {
                        let o = maybe_deref(doc, o);
                        match o {
                            &Object::Integer(i) => { code = i; },
                            &Object::Name(ref n) => {
                                let name = pdf_to_utf8(&n);
                                // XXX: names of Type1 fonts can map to arbitrary strings instead of real
                                // unicode names, so we should probably handle this differently
                                let unicode = glyphnames::name_to_unicode(&name);
                                if let Some(unicode) = unicode{
                                    table[code as usize] = unicode;
                                    if let Some(ref mut unicode_map) = unicode_map {
                                        let be = [unicode];
                                        match unicode_map.entry(code as u32) {
                                            // If there's a unicode table entry missing use one based on the name
                                            Entry::Vacant(v) => { v.insert(String::from_utf16(&be).unwrap()); }
                                            Entry::Occupied(e) => {
                                                if e.get() != &String::from_utf16(&be).unwrap() {
                                                    charge_work((e.get().len() / 256) as u64); // FORK P9: about 4 ns a byte
                                                    let normal_match  = e.get().nfkc().eq(String::from_utf16(&be).unwrap().nfkc());
                                                    if !normal_match {
                                                        warn!("Unicode mismatch {} {} {:?} {:?} {:?}", normal_match, name, e.get(), String::from_utf16(&be), be);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    match unicode_map {
                                        Some(ref mut unicode_map) if base_name.contains("FontAwesome") => {
                                            // the fontawesome tex package will use glyph names that don't have a corresponding unicode
                                            // code point, so we'll use an empty string instead. See issue #76
                                            match unicode_map.entry(code as u32) {
                                                Entry::Vacant(v) => { v.insert("".to_owned()); }
                                                Entry::Occupied(e) => {
                                                    panic!("unexpected entry in unicode map")
                                                }
                                            }
                                        }
                                        _ => {
                                            warn!("unknown glyph name '{}' for font {}", name, base_name);
                                        }
                                    }
                                }
                                dlog!("{} = {} ({:?})", code, name, unicode);
                                if let Some(ref mut unicode_map) = unicode_map {
                                    // The unicode map might not have the code in it, but the code might
                                    // not be used so we don't want to panic here.
                                    // An example of this is the 'suppress' character in the TeX Latin Modern font.
                                    // This shows up in https://arxiv.org/pdf/2405.01295v1.pdf
                                    dlog!("{} {:?}", code, unicode_map.get(&(code as u32)));
                                }
                                code += 1;
                            }
                            _ => { panic!("wrong type {:?}", o); }
                        }
                    }
                }
                // "Type" is optional
                let name = encoding.get(b"Type").and_then(|x| x.as_name()).and_then(|x| Ok(pdf_to_utf8(x)));
                dlog!("name: {}", name);

                encoding_table = Some(table);
            }
            None => {
                if let Some(type1_encoding) = type1_encoding {
                    let mut table = Vec::from(PDFDocEncoding);
                    dlog!("type1encoding");
                    for (code, name) in type1_encoding {
                        let unicode = glyphnames::name_to_unicode(&pdf_to_utf8(&name));
                        if let Some(unicode) = unicode {
                            table[code as usize] = unicode;
                        } else {
                            dlog!("unknown character {}", pdf_to_utf8(&name));
                        }
                    }
                    encoding_table = Some(table)
                } else if subtype == "TrueType" {
                    encoding_table = Some(encodings::WIN_ANSI_ENCODING.iter()
                        .map(|x| if let &Some(x) = x { glyphnames::name_to_unicode(x).unwrap() } else { 0 })
                        .collect());
                }
            }
            _ => { panic!() }
        }

        let mut width_map = HashMap::new();
        /* "Ordinarily, a font dictionary that refers to one of the standard fonts
            should omit the FirstChar, LastChar, Widths, and FontDescriptor entries.
            However, it is permissible to override a standard font by including these
            entries and embedding the font program in the PDF file."

            Note: some PDFs include a descriptor but still don't include these entries */

        // If we have widths prefer them over the core font widths. Needed for https://dkp.de/wp-content/uploads/parteitage/Sozialismusvorstellungen-der-DKP.pdf
        if let (Some(first_char), Some(last_char), Some(widths)) = (maybe_get::<i64>(doc, font, b"FirstChar"), maybe_get::<i64>(doc, font, b"LastChar"), maybe_get::<Vec<f64>>(doc, font, b"Widths")) {
            // Some PDF's don't have these like fips-197.pdf
            let mut i: i64 = 0;
            dlog!("first_char {:?}, last_char: {:?}, widths: {} {:?}", first_char, last_char, widths.len(), widths);

            for w in widths {
                width_map.insert((first_char + i) as CharCode, w);
                i += 1;
            }
            assert_eq!(first_char + i - 1, last_char);
        } else {
            let name = if is_core_font(&base_name) {
                &base_name
            } else {
                warn!("no widths and not core font {:?}", base_name);

                // This situation is handled differently by different readers
                // but basically we try to substitute the best font that we can.

                // Poppler/Xpdf:
                // this is technically an error -- the Widths entry is required
                // for all but the Base-14 fonts -- but certain PDF generators
                // apparently don't include widths for Arial and TimesNewRoman

                // Pdfium: CFX_FontMapper::FindSubstFont

                // mupdf: pdf_load_substitute_font

                // We can try to do a better job guessing at a font by looking at the flags
                // or the basename but for now we'll just use Helvetica
                "Helvetica"
            };
            for font_metrics in core_fonts::metrics().iter() {
                if font_metrics.0 == base_name {
                    if let Some(ref encoding) = encoding_table {
                        dlog!("has encoding");
                        for w in font_metrics.2 {
                            let c = glyphnames::name_to_unicode(w.2).unwrap();
                            for i in 0..encoding.len() {
                                if encoding[i] == c {
                                    width_map.insert(i as CharCode, w.1 as f64);
                                }
                            }
                        }
                    } else {
                        // Instead of using the encoding from the core font we'll just look up all
                        // of the character names. We should probably verify that this produces the
                        // same result.

                        let mut table = vec![0; 256];
                        for w in font_metrics.2 {
                            dlog!("{} {}", w.0, w.2);
                            // -1 is "not encoded"
                            if w.0 != -1 {
                                table[w.0 as usize] = if base_name == "ZapfDingbats" {
                                    zapfglyphnames::zapfdigbats_names_to_unicode(w.2).unwrap_or_else(|| panic!("bad name {:?}", w))
                                } else {
                                    glyphnames::name_to_unicode(w.2).unwrap()
                                }
                            }
                        }

                        let encoding = &table[..];
                        for w in font_metrics.2 {
                            width_map.insert(w.0 as CharCode, w.1 as f64);
                            // -1 is "not encoded"
                        }
                        encoding_table = Some(encoding.to_vec());
                    }
                    /* "Ordinarily, a font dictionary that refers to one of the standard fonts
                        should omit the FirstChar, LastChar, Widths, and FontDescriptor entries.
                        However, it is permissible to override a standard font by including these
                        entries and embedding the font program in the PDF file."

                        Note: some PDFs include a descriptor but still don't include these entries */
                    // assert!(maybe_get_obj(doc, font, b"FirstChar").is_none());
                    // assert!(maybe_get_obj(doc, font, b"LastChar").is_none());
                    // assert!(maybe_get_obj(doc, font, b"Widths").is_none());
                }
            }
        }

        let missing_width = get::<Option<f64>>(doc, font, b"MissingWidth").unwrap_or(0.);
        PdfSimpleFont {doc, font, widths: width_map, encoding: encoding_table, missing_width, unicode_map}
    }

    #[allow(dead_code)]
    fn get_type(&self) -> String {
        get_name_string(self.doc, self.font, b"Type")
    }
    #[allow(dead_code)]
    fn get_basefont(&self) -> String {
        get_name_string(self.doc, self.font, b"BaseFont")
    }
    #[allow(dead_code)]
    fn get_subtype(&self) -> String {
        get_name_string(self.doc, self.font, b"Subtype")
    }
    #[allow(dead_code)]
    fn get_widths(&self) -> Option<&Vec<Object>> {
        maybe_get_obj(self.doc, self.font, b"Widths").map(|widths| widths.as_array().expect("Widths should be an array"))
    }
    /* For type1: This entry is obsolescent and its use is no longer recommended. (See
     * implementation note 42 in Appendix H.) */
    #[allow(dead_code)]
    fn get_name(&self) -> Option<String> {
        maybe_get_name_string(self.doc, self.font, b"Name")
    }

    #[allow(dead_code)]
    fn get_descriptor(&self) -> Option<PdfFontDescriptor> {
        maybe_get_obj(self.doc, self.font, b"FontDescriptor").and_then(|desc| desc.as_dict().ok()).map(|desc| PdfFontDescriptor{desc: desc, doc: self.doc})
    }
}



impl<'a> PdfType3Font<'a> {
    fn new(doc: &'a Document, font: &'a Dictionary) -> PdfType3Font<'a> {

        let unicode_map = get_unicode_map(doc, font);
        let encoding: Option<&Object> = get(doc, font, b"Encoding");

        let encoding_table;
        match encoding {
            Some(&Object::Name(ref encoding_name)) => {
                dlog!("encoding {:?}", pdf_to_utf8(encoding_name));
                encoding_table = Some(encoding_to_unicode_table(encoding_name));
            }
            Some(&Object::Dictionary(ref encoding)) => {
                //dlog!("Encoding {:?}", encoding);
                let mut table = if let Some(base_encoding) = maybe_get_name(doc, encoding, b"BaseEncoding") {
                    dlog!("BaseEncoding {:?}", base_encoding);
                    encoding_to_unicode_table(base_encoding)
                } else {
                    Vec::from(PDFDocEncoding)
                };
                let differences = maybe_get_array(doc, encoding, b"Differences");
                if let Some(differences) = differences {
                    dlog!("Differences");
                    charge_work((differences.len() / 2) as u64); // FORK P9: as a simple font's
                    let mut code = 0;
                    for o in differences {
                        match o {
                            &Object::Integer(i) => { code = i; },
                            &Object::Name(ref n) => {
                                let name = pdf_to_utf8(&n);
                                // XXX: names of Type1 fonts can map to arbitrary strings instead of real
                                // unicode names, so we should probably handle this differently
                                let unicode = glyphnames::name_to_unicode(&name);
                                if let Some(unicode) = unicode{
                                    table[code as usize] = unicode;
                                }
                                dlog!("{} = {} ({:?})", code, name, unicode);
                                if let Some(ref unicode_map) = unicode_map {
                                    dlog!("{} {:?}", code, unicode_map.get(&(code as u32)));
                                }
                                code += 1;
                            }
                            _ => { panic!("wrong type"); }
                        }
                    }
                }
                let name_encoded = encoding.get(b"Type");
                if let Ok(Object::Name(name)) = name_encoded {
                    dlog!("name: {}", pdf_to_utf8(name));
                } else {
                    dlog!("name not found");
                }

                encoding_table = Some(table);
            }
            _ => { panic!() }
        }

        let first_char: i64 = get(doc, font, b"FirstChar");
        let last_char: i64 = get(doc, font, b"LastChar");
        let widths: Vec<f64> = get(doc, font, b"Widths");

        let mut width_map = HashMap::new();

        let mut i = 0;
        dlog!("first_char {:?}, last_char: {:?}, widths: {} {:?}", first_char, last_char, widths.len(), widths);

        for w in widths {
            width_map.insert((first_char + i) as CharCode, w);
            i += 1;
        }
        assert_eq!(first_char + i - 1, last_char);
        PdfType3Font {doc, font, widths: width_map, encoding: encoding_table, unicode_map}
    }
}

type CharCode = u32;

struct PdfFontIter<'a>
{
    i: Iter<'a, u8>,
    font: &'a dyn PdfFont,
}

impl<'a> Iterator for PdfFontIter<'a> {
    type Item = (CharCode, u8);
    fn next(&mut self) -> Option<(CharCode, u8)> {
        self.font.next_char(&mut self.i)
    }
}

trait PdfFont : Debug {
    fn get_width(&self, id: CharCode) -> f64;
    fn next_char(&self, iter: &mut Iter<u8>) -> Option<(CharCode, u8)>;
    fn decode_char(&self, char: CharCode) -> String;
    // FORK P10: about the bytes the font holds, by which FontCache bounds
    // what it keeps
    fn weight(&self) -> usize;

        /*fn char_codes<'a>(&'a self, chars: &'a [u8]) -> PdfFontIter {
            let p = self;
            PdfFontIter{i: chars.iter(), font: p as &PdfFont}
        }*/

}

impl<'a> dyn PdfFont + 'a {
    fn char_codes(&'a self, chars: &'a [u8]) -> PdfFontIter {
        PdfFontIter{i: chars.iter(), font: self}
    }
    fn decode(&self, chars: &[u8]) -> String {
        let strings = self.char_codes(chars).map(|x| self.decode_char(x.0)).collect::<Vec<_>>();
        strings.join("")
    }

}


impl<'a> PdfFont for PdfSimpleFont<'a> {
    fn get_width(&self, id: CharCode) -> f64 {
        let width = self.widths.get(&id);
        if let Some(width) = width {
            return *width;
        } else {
            // FORK P9: the widths no longer listed and sorted, at each missing one, for a log compiled out
            dlog!("missing width for {} len(widths) = {}, falling back to missing_width {:?}", id, self.widths.len(), self.font);
            return self.missing_width;
        }
    }
    /*fn decode(&self, chars: &[u8]) -> String {
        let encoding = self.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
        to_utf8(encoding, chars)
    }*/

    fn next_char(&self, iter: &mut Iter<u8>) -> Option<(CharCode, u8)> {
        iter.next().map(|x| (*x as CharCode, 1))
    }
    fn decode_char(&self, char: CharCode) -> String {
        let slice = [char as u8];
        if let Some(ref unicode_map) = self.unicode_map {
            let s = unicode_map.get(&char);
            let s = match s {
                None => {
                    debug!("missing char {:?} in unicode map {:?} for {:?}", char, unicode_map, self.font);
                    // some pdf's like http://arxiv.org/pdf/2312.00064v1 are missing entries in their unicode map but do have
                    // entries in the encoding.
                    let encoding = self.encoding.as_ref().map(|x| &x[..]).expect("missing unicode map and encoding");
                    let s = to_utf8(encoding, &slice);
                    debug!("falling back to encoding {} -> {:?}", char, s);
                    s
                }
                Some(s) => { s.clone() }
            };
            return s
        }
        let encoding = self.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
        //dlog!("char_code {:?} {:?}", char, self.encoding);
        let s = to_utf8(encoding, &slice);
        s
    }
    fn weight(&self) -> usize { // FORK P10
        FONT_BYTES + map_weight(&self.unicode_map) + ENTRY_BYTES * self.widths.len() + self.encoding.as_ref().map_or(0, |e| 2 * e.len())
    }
}



impl<'a> fmt::Debug for PdfSimpleFont<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.font.fmt(f)
    }
}

impl<'a> PdfFont for PdfType3Font<'a> {
    fn get_width(&self, id: CharCode) -> f64 {
        let width = self.widths.get(&id);
        if let Some(width) = width {
            return *width;
        } else {
            panic!("missing width for {} {:?}", id, self.font);
        }
    }
    /*fn decode(&self, chars: &[u8]) -> String {
        let encoding = self.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
        to_utf8(encoding, chars)
    }*/

    fn next_char(&self, iter: &mut Iter<u8>) -> Option<(CharCode, u8)> {
        iter.next().map(|x| (*x as CharCode, 1))
    }
    fn decode_char(&self, char: CharCode) -> String {
        let slice = [char as u8];
        if let Some(ref unicode_map) = self.unicode_map {
            let s = unicode_map.get(&char);
            let s = match s {
                None => {
                    debug!("missing char {:?} in unicode map {:?} for {:?}", char, unicode_map, self.font);
                    // some pdf's like http://arxiv.org/pdf/2312.00577v1 are missing entries in their unicode map but do have
                    // entries in the encoding.
                    let encoding = self.encoding.as_ref().map(|x| &x[..]).expect("missing unicode map and encoding");
                    let s = to_utf8(encoding, &slice);
                    debug!("falling back to encoding {} -> {:?}", char, s);
                    s
                }
                Some(s) => { s.clone() }
            };
            return s
        }
        let encoding = self.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
        //dlog!("char_code {:?} {:?}", char, self.encoding);
        let s = to_utf8(encoding, &slice);
        s
    }
    fn weight(&self) -> usize { // FORK P10
        FONT_BYTES + map_weight(&self.unicode_map) + ENTRY_BYTES * self.widths.len() + self.encoding.as_ref().map_or(0, |e| 2 * e.len())
    }
}



impl<'a> fmt::Debug for PdfType3Font<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.font.fmt(f)
    }
}

struct PdfCIDFont<'a> {
    font: &'a Dictionary,
    #[allow(dead_code)]
    doc: &'a Document,
    #[allow(dead_code)]
    encoding: ByteMapping,
    to_unicode: Option<HashMap<u32, String>>,
    widths: HashMap<CharCode, f64>, // should probably just use i32 here
    default_width: Option<f64>, // only used for CID fonts and we should probably brake out the different font types
}

fn get_unicode_map<'a>(doc: &'a Document, font: &'a Dictionary) -> Option<HashMap<u32, String>> {
    let to_unicode = maybe_get_obj(doc, font, b"ToUnicode");
    dlog!("ToUnicode: {:?}", to_unicode);
    let mut unicode_map = None;
    match to_unicode {
        Some(&Object::Stream(ref stream)) => {
            let contents = get_contents(stream);
            dlog!("Stream: {}", String::from_utf8(contents.clone()).unwrap());

            // FORK P5: a ToUnicode CMap the parser cannot read gives no map, not a lost page
            let cmap = match std::panic::catch_unwind(|| adobe_cmap_parser::get_unicode_map(&contents)) {
                Ok(Ok(cmap)) => cmap,
                // FORK P9: the page's budget spent reading the map ends the page, as anywhere
                Err(e) if e.downcast_ref::<&str>() == Some(&WORK_SPENT) => std::panic::resume_unwind(e),
                _ => return None,
            };
            let mut unicode = HashMap::new();
            // "It must use the beginbfchar, endbfchar, beginbfrange, and endbfrange operators to
            // define the mapping from character codes to Unicode character sequences expressed in
            // UTF-16BE encoding."
            for (&k, v) in cmap.iter() {
                let mut be: Vec<u16> = Vec::new();
                let mut i = 0;
                assert!(v.len() % 2 == 0);
                while i < v.len() {
                    be.push(((v[i] as u16) << 8) | v[i+1] as u16);
                    i += 2;
                }
                match &be[..] {
                    [0xd800 ..= 0xdfff] => {
                        // this range is not specified as not being encoded
                        // we ignore them so we don't an error from from_utt16
                        continue;
                    }
                    _ => {}
                }
                let s = String::from_utf16(&be).unwrap();

                unicode.insert(k, s);
            }
            unicode_map = Some(unicode);

            dlog!("map: {:?}", unicode_map);
        }
        None => { }
        Some(&Object::Name(ref name)) => {
            let name = pdf_to_utf8(name);
            if name != "Identity-H" {
                todo!("unsupported ToUnicode name: {:?}", name);
            }
        }
        _ => { panic!("unsupported cmap {:?}", to_unicode)}
    }
    unicode_map
}


impl<'a> PdfCIDFont<'a> {
    fn new(doc: &'a Document, font: &'a Dictionary) -> PdfCIDFont<'a> {
        let base_name = get_name_string(doc, font, b"BaseFont");
        let descendants = maybe_get_array(doc, font, b"DescendantFonts").expect("Descendant fonts required");
        let ciddict = maybe_deref(doc, &descendants[0]).as_dict().expect("should be CID dict");
        let encoding = maybe_get_obj(doc, font, b"Encoding").expect("Encoding required in type0 fonts");
        dlog!("base_name {} {:?}", base_name, font);

        let encoding = match encoding {
            &Object::Name(ref name) => {
                let name = pdf_to_utf8(name);
                dlog!("encoding {:?}", name);
                if name == "Identity-H" || name == "Identity-V" {
                    ByteMapping { codespace: vec![CodeRange{width: 2, start: 0, end: 0xffff }], cid: vec![CIDRange{ src_code_lo: 0, src_code_hi: 0xffff, dst_CID_lo: 0 }]}
                } else {
                    panic!("unsupported encoding {}", name);
                }
            }
            &Object::Stream(ref stream) => {
                let contents = get_contents(stream);
                dlog!("Stream: {}", String::from_utf8(contents.clone()).unwrap());
                adobe_cmap_parser::get_byte_mapping(&contents).unwrap()
            }
            _ => { panic!("unsupported encoding {:?}", encoding)}
        };

        // Sometimes a Type0 font might refer to the same underlying data as regular font. In this case we may be able to extract some encoding
        // data.
        // We should also look inside the truetype data to see if there's a cmap table. It will help us convert as well.
        // This won't work if the cmap has been subsetted. A better approach might be to hash glyph contents and use that against
        // a global library of glyph hashes
        let unicode_map = get_unicode_map(doc, font);

        dlog!("descendents {:?} {:?}", descendants, ciddict);

        let font_dict = maybe_get_obj(doc, ciddict, b"FontDescriptor").expect("required");
        dlog!("{:?}", font_dict);
        let _f = font_dict.as_dict().expect("must be dict");
        let default_width = get::<Option<i64>>(doc, ciddict, b"DW").unwrap_or(1000);
        let w: Option<Vec<&Object>> = get(doc, ciddict, b"W");
        dlog!("widths {:?}", w);
        let mut widths = HashMap::new();
        let mut i = 0;
        if let Some(w) = w {
            while i < w.len() {
                if let &Object::Array(ref wa) = w[i+1] {
                    charge_parts(64 * wa.len() as u64); // FORK P14: a unit for each 16 widths, as an array read (P9), what falls short carried
                    let cid = w[i].as_i64().expect("id should be num");
                    let mut j = 0;
                    dlog!("wa: {:?} -> {:?}", cid, wa);
                    for w in wa {
                        widths.insert((cid + j) as CharCode, as_num(w) );
                        j += 1;
                    }
                    i += 2;
                } else {
                    let c_first = w[i].as_i64().expect("first should be num");
                    // FORK P18: the range's end and width from their own places, where both
                    // were read from the first's, so that a range gave no CID its width; an
                    // entry not of the form ends the array, as its end does
                    let (Some(Ok(c_last)), Some(&c_width @ (Object::Integer(_) | Object::Real(_)))) = (w.get(i + 1).map(|o| o.as_i64()), w.get(i + 2)) else { break };
                    let c_width = as_num(c_width);
                    // FORK P18: its CIDs to its end, inclusive, within what a CID can be, 0 to
                    // 65,535; a unit for each CID before it is filled, as a bfrange's code
                    // (P9), as no item of the file stands for each
                    let (c_first, c_last) = (c_first.max(0), c_last.min(65_535));
                    charge_work((c_last - c_first + 1).max(0) as u64);
                    for id in c_first..=c_last {
                        widths.insert(id as CharCode, c_width);
                    }
                    i += 3;
                }
            }
        }
        PdfCIDFont{doc, font, widths, to_unicode: unicode_map, encoding, default_width: Some(default_width as f64) }
    }

    // FORK P17: the CID of `code`, by the first of the CMap's cid ranges
    // that holds it, the range's first CID and on, first + (code - lo),
    // where it was code + first; CID 0 where none holds it, as the format
    // maps such a code, or where its CID would pass a u32: such a range
    // refuses its codes past that point, rather than giving them all one
    // CID that is no glyph's
    fn cid(&self, code: CharCode) -> CharCode {
        charge_parts(self.encoding.cid.len() as u64); // FORK P14: a part for each range, with the scan from next_char
        self.encoding.cid.iter()
            .filter(|range| range.src_code_lo <= code && code <= range.src_code_hi)
            .find_map(|range| range.dst_CID_lo.checked_add(code - range.src_code_lo))
            .unwrap_or(0)
    }
}

impl<'a> PdfFont for PdfCIDFont<'a> {
    fn get_width(&self, id: CharCode) -> f64 {
        let id = self.cid(id); // FORK P17: a width is its CID's, `id` the code
        let width = self.widths.get(&id);
        if let Some(width) = width {
            dlog!("GetWidth {} -> {}", id, *width);
            return *width;
        } else {
            dlog!("missing width for {} falling back to default_width", id);
            return self.default_width.unwrap();
        }
    }/*
    fn decode(&self, chars: &[u8]) -> String {
        self.char_codes(chars);

        //let utf16 = Vec::new();

        let encoding = self.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
        to_utf8(encoding, chars)
    }*/

    fn next_char(&self, iter: &mut Iter<u8>) -> Option<(CharCode, u8)> {
        // FORK P9: the scan below looks at each of the CMap's ranges, the
        // code space's up to four times, at about 0.5 ns a range: a unit
        // for each 1,024 it may look at
        charge_parts(4 * self.encoding.codespace.len() as u64); // FORK P14: a part for each range; FORK P17: the cid ranges' charged where they are scanned (cid)
        let mut c = *iter.next()? as u32;
        let mut code = None;
        'outer: for width in 1..=4 {
            for range in &self.encoding.codespace {
                if range.width == width && range.holds(c) { // FORK P17: byte by byte, a range of its width
                    code = Some((c as u32, width));
                    break 'outer;
                }
            }
            let next = *iter.next()?;
            c = ((c as u32) << 8) | next as u32;
        }
        // FORK P17: the code itself, where it was its CID: its text is the
        // code's by /ToUnicode, which maps codes, and its width its CID's
        // (get_width); a code no cid range maps is CID 0's, where it ended
        // its string. A code no code space range holds ends its string as
        // before: the format's substitute for it, by a partial match of its
        // bytes, is not read
        let code = code?;
        Some((code.0, code.1 as u8))
    }
    fn decode_char(&self, char: CharCode) -> String {
        let s = self.to_unicode.as_ref().and_then(|x| x.get(&char));
        if let Some(s) = s {
            s.clone()
        } else {
            dlog!("Unknown character {:?} in {:?} {:?}", char, self.font, self.to_unicode);
            "".to_string()
        }
    }
    fn weight(&self) -> usize { // FORK P10
        FONT_BYTES + map_weight(&self.to_unicode) + ENTRY_BYTES * (self.widths.len() + self.encoding.codespace.len() + self.encoding.cid.len())
    }
}

impl<'a> fmt::Debug for PdfCIDFont<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.font.fmt(f)
    }
}



#[derive(Copy, Clone)]
struct PdfFontDescriptor<'a> {
    desc: &'a Dictionary,
    doc: &'a Document
}

impl<'a> PdfFontDescriptor<'a> {
    #[allow(dead_code)]
    fn get_file(&self) -> Option<&'a Object> {
        maybe_get_obj(self.doc, self.desc, b"FontFile")
    }
}

impl<'a> fmt::Debug for PdfFontDescriptor<'a> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.desc.fmt(f)
    }
}

#[derive(Clone, Debug)]
struct Type0Func {
    domain: Vec<f64>,
    range: Vec<f64>,
    contents: Vec<u8>,
    size: Vec<i64>,
    bits_per_sample: i64,
    encode: Vec<f64>,
    decode: Vec<f64>,
}

#[allow(dead_code)]
fn interpolate(x: f64, x_min: f64, _x_max: f64, y_min: f64, y_max: f64) -> f64 {
    let divisor = x - x_min;
    if divisor != 0. {
        y_min + (x - x_min) * ((y_max - y_min) / divisor)
    } else {
        // (x - x_min) will be 0 which means we want to discard the interpolation
        // and arbitrarily choose y_min to match pdfium
        y_min
    }
}

impl Type0Func {
    #[allow(dead_code)]
    fn eval(&self, _input: &[f64], _output: &mut [f64]) {
        let _n_inputs = self.domain.len() / 2;
        let _n_ouputs = self.range.len() / 2;

    }
}

#[derive(Clone, Debug)]
struct Type2Func {
    c0: Option<Vec<f64>>,
    c1: Option<Vec<f64>>,
    n: f64,
}

#[derive(Clone, Debug)]
enum Function {
    Type0(Type0Func),
    Type2(Type2Func),
    #[allow(dead_code)]
    Type3,
    #[allow(dead_code)]
    Type4(Vec<u8>)
}

impl Function {
    fn new(doc: &Document, obj: &Object) -> Function {
        let dict = match obj {
            &Object::Dictionary(ref dict) => dict,
            &Object::Stream(ref stream) => &stream.dict,
            _ => panic!()
        };
        let function_type: i64 = get(doc, dict, b"FunctionType");
        let f = match function_type {
            0 => {
                // Sampled function
                let stream = match obj {
                    &Object::Stream(ref stream) => stream,
                    _ => panic!()
                };
                let range: Vec<f64> = get(doc, dict, b"Range");
                let domain: Vec<f64> = get(doc, dict, b"Domain");
                let contents = get_contents(stream);
                let size: Vec<i64> = get(doc, dict, b"Size");
                let bits_per_sample = get(doc, dict, b"BitsPerSample");
                // We ignore 'Order' like pdfium, poppler and pdf.js

                let encode = get::<Option<Vec<f64>>>(doc, dict, b"Encode");
                // maybe there's some better way to write this.
                let encode = encode.unwrap_or_else(|| {
                    let mut default = Vec::new();
                    for i in &size {
                        default.extend([0., (i - 1) as f64].iter());
                    }
                    default
                });
                let decode = get::<Option<Vec<f64>>>(doc, dict, b"Decode").unwrap_or_else(|| range.clone());

                Function::Type0(Type0Func { domain, range, size, contents, bits_per_sample, encode, decode })
            }
            2 => {
                // Exponential interpolation function
                let c0 = get::<Option<Vec<f64>>>(doc, dict, b"C0");
                let c1 = get::<Option<Vec<f64>>>(doc, dict, b"C1");
                let n = get::<f64>(doc, dict, b"N");
                Function::Type2(Type2Func { c0, c1, n})
            }
            3 => {
                // Stitching function
                Function::Type3
            }
            4 => {
                // PostScript calculator function
                let contents = match obj {
                    &Object::Stream(ref stream) => {
                        let contents = get_contents(stream);
                        warn!("unhandled type-4 function");
                        warn!("Stream: {}", String::from_utf8(contents.clone()).unwrap());
                        contents
                    }
                    _ => { panic!("type 4 functions should be streams") }
                };
                Function::Type4(contents)
            }
            _ => { panic!("unhandled function type {}", function_type) }
        };
        f
    }
}

fn as_num(o: &Object) -> f64 {
    match o {
        &Object::Integer(i) => { i as f64 }
        &Object::Real(f) => { f.into() }
        _ => { panic!("not a number") }
    }
}

#[derive(Clone)]
struct TextState<'a>
{
    font: Option<Rc<dyn PdfFont + 'a>>,
    font_size: f64,
    character_spacing: f64,
    word_spacing: f64,
    horizontal_scaling: f64,
    leading: f64,
    rise: f64,
    tm: Transform,
}

// XXX: We'd ideally implement this without having to copy the uncompressed data
fn get_contents(contents: &Stream) -> Vec<u8> {
    let data = if contents.filters().is_ok() {
        contents.decompressed_content().unwrap_or_else(|_|contents.content.clone())
    } else {
        contents.content.clone()
    };
    charge_bytes(data.len()); // FORK P6
    data
}

// FORK P6: a budget on one page's work, so that a page whose forms draw each
// other again and again, or whose streams are decoded again and again, ends.
// The units left are kept on the reading's thread, where the code that reads
// fonts and colour spaces, which is not handed the Processor, can charge them
// too; `None` where no budget is set, which charges nothing.
thread_local! {
    static WORK_LEFT: std::cell::Cell<Option<u64>> = std::cell::Cell::new(None);
}

// FORK P6: charge `units` to the page being read. Past its budget, the
// reading panics with a fixed message, and the caller's catch ends the page.
fn charge_work(units: u64) {
    WORK_LEFT.with(|left| {
        if let Some(n) = left.get() {
            if units > n {
                left.set(Some(0));
                std::panic::panic_any(WORK_SPENT); // FORK P9
            }
            left.set(Some(n - units));
        }
    })
}

// FORK P9: the message a page past its budget panics with, as P6 wrote it,
// and its payload, by which P5 lets it pass.
const WORK_SPENT: &str = "pdf-extract: the page's work budget is spent";

// FORK P6: one unit for each 64 bytes, or part of 64, of a stream decoded.
fn charge_bytes(len: usize) {
    charge_work((len as u64).div_ceil(64));
}

// FORK P9: what the CMap and the Type1 parser cost beside the decoding of
// what they read: half a unit for each byte they are handed, and eight for
// each level of nesting they enter (bounded_call), as pom builds the
// grammar's parser again for each. On a reading's own thread their bytes
// cost up to about 37 µs a 64 with no nesting, and a level up to 8 µs.
fn charge_parsed(len: usize) {
    charge_work((len as u64).div_ceil(2));
}

// FORK P14: charge `parts` of a unit, 1,024 to a unit, what falls short of
// a whole unit carried to the next charge, on the reading's thread, from
// nothing at each page's budget set. Charged rounded down, work done in
// many small pieces cost nothing however many there were: a Type0 font's
// scan of up to 1,023 ranges for each character (PdfCIDFont::next_char), a
// part a range, and its /W's inner arrays of up to 15 widths, 64 parts a
// width, a unit for 16 as P9 prices an array read.
thread_local! {
    static PARTS: std::cell::Cell<u64> = std::cell::Cell::new(0);
}

fn charge_parts(parts: u64) {
    let parts = PARTS.with(|p| p.get()) + parts;
    PARTS.with(|p| p.set(parts % 1024));
    charge_work(parts / 1024);
}

// FORK P6: a page's budget, set for as long as this lives; dropped, by a
// return or by a panic unwinding past it, no budget is set.
struct WorkBudget(u64); // FORK P15: the units it was set with

impl WorkBudget {
    fn set(units: u64) -> WorkBudget {
        WORK_LEFT.with(|left| left.set(Some(units)));
        PARTS.with(|p| p.set(0)); // FORK P14
        WorkBudget(units) // FORK P15
    }
}

impl Drop for WorkBudget {
    fn drop(&mut self) {
        let left = WORK_LEFT.with(|left| left.get()).unwrap_or(0); // FORK P15
        LAST_WORK.with(|work| work.set(self.0.saturating_sub(left))); // FORK P15
        WORK_LEFT.with(|left| left.set(None));
    }
}

// FORK P15: what the page whose budget was last dropped on this thread spent
// of it (last_page_work)
thread_local! {
    static LAST_WORK: std::cell::Cell<u64> = std::cell::Cell::new(0);
}

/// FORK P15: the units of work the page last read on this thread by
/// [`output_doc_page_id`] spent of the budget it was given: the budget less
/// what was left when the call returned or its panic unwound out of it, so
/// that a page that ended at its budget spent all of it. 0 on a thread that
/// has read no page. A caller that keeps a budget for a whole file reads it
/// after each page, on the thread that read the page, after the call
/// returns or after catching its panic, and before the next page.
pub fn last_page_work() -> u64 {
    LAST_WORK.with(|work| work.get())
}

// FORK P8: how deep the two font parsers' grammars may nest. A literal
// string within a string, an array or a dictionary within another, or a
// procedure within another, each recurses on the parser's thread, so that
// deep enough nesting overflowed its stack: an abort, which no caller can
// catch, and every page of the file lost with it.
const MAX_NESTING: u32 = 64;

thread_local! {
    static NESTING: std::cell::Cell<u32> = std::cell::Cell::new(0);
}

// FORK P8: pom's `call`, with its nesting bounded: the copies of the CMap
// and the Type1 parser take it in place of pom's. Every recursion in their
// grammars goes through `call`, as a grammar function that built its own
// parser again directly would never finish building it, so at most
// MAX_NESTING levels of either grammar are under way at once. One more
// fails as bytes the grammar does not match do, and the parser does with
// that what it does with any such bytes.
fn bounded_call<'a, O, F>(parser_factory: F) -> pom::parser::Parser<'a, u8, O>
    where O: 'static,
          F: Fn() -> pom::parser::Parser<'a, u8, O> + 'a
{
    pom::parser::Parser::new(move |input: &mut dyn pom::Input<u8>| {
        let depth = NESTING.with(|n| n.get());
        if depth >= MAX_NESTING {
            return Err(pom::Error::Custom {
                message: "nested too deep".to_string(),
                position: input.position(),
                inner: None,
            });
        }
        charge_work(8); // FORK P9
        NESTING.with(|n| n.set(depth + 1));
        let _left = Unnest;
        parser_factory().parse(input)
    })
}

// FORK P8: one level of nesting left, on return or as a panic unwinds.
struct Unnest;

impl Drop for Unnest {
    fn drop(&mut self) {
        NESTING.with(|n| n.set(n.get() - 1));
    }
}

// FORK P9: a state copied at each `q` in constant time. Its colour spaces
// (a profile, a function's samples) and its colours (as many as the
// operands of the operator that set them) were copied whole, the soft mask
// too: a profile of a megabyte took 0.3 ms a `q`, and the copies pushed
// stayed in memory until a `Q`. They are shared now, the soft mask the
// file's own.
#[derive(Clone)]
struct GraphicsState<'a>
{
    ctm: Transform,
    ts: TextState<'a>,
    smask: Option<&'a Dictionary>,
    fill_colorspace: Rc<ColorSpace>,
    fill_color: Rc<Vec<f64>>,
    stroke_colorspace: Rc<ColorSpace>,
    stroke_color: Rc<Vec<f64>>,
    line_width: f64,
}

fn show_text(gs: &mut GraphicsState, s: &[u8],
             _tlm: &Transform,
             _flip_ctm: &Transform,
             output: &mut dyn OutputDev) -> Result<(), OutputError> {
    let ts = &mut gs.ts;
    let font = ts.font.as_ref().unwrap();
    //let encoding = font.encoding.as_ref().map(|x| &x[..]).unwrap_or(&PDFDocEncoding);
    dlog!("{:?}", font.decode(s));
    dlog!("{:?}", font.decode(s).as_bytes());
    dlog!("{:?}", s);
    output.begin_word()?;

    // FORK P9: a string shown costs a unit, and one for each 8 of its bytes,
    // each at most a character, about 0.1 µs
    charge_work(1 + s.len() as u64 / 8);
    for (c, length) in font.char_codes(s) {
        // 5.3.3 Text Space Details
        let tsm = Transform2D::row_major(ts.horizontal_scaling,
                                                 0.,
                                                 0.,
                                                 1.0,
                                                 0.,
                                                 ts.rise);
        // Trm = Tsm × Tm × CTM
        let trm = tsm.post_transform(&ts.tm.post_transform(&gs.ctm));
        //dlog!("ctm: {:?} tm {:?}", gs.ctm, tm);
        //dlog!("current pos: {:?}", position);
        // 5.9 Extraction of Text Content


        //dlog!("w: {}", font.widths[&(*c as i64)]);
        let w0 = font.get_width(c) / 1000.;

        let mut spacing = ts.character_spacing;
        // "Word spacing is applied to every occurrence of the single-byte character code 32 in a
        //  string when using a simple font or a composite font that defines code 32 as a
        //  single-byte code. It does not apply to occurrences of the byte value 32 in
        //  multiple-byte codes."
        let is_space = c == 32 && length == 1;
        if is_space { spacing += ts.word_spacing }

        let text = font.decode_char(c);
        // FORK P9: and one for each 16 bytes of the text a character gives,
        // which a font's map can make as long as it likes
        charge_work(text.len() as u64 / 16);
        output.output_character(&trm, w0, spacing, ts.font_size, &text)?;
        let tj = 0.;
        let ty = 0.;
        let tx = ts.horizontal_scaling * ((w0 - tj/1000.)* ts.font_size + spacing);
        dlog!("horizontal {} adjust {} {} {} {}", ts.horizontal_scaling, tx, w0, ts.font_size, spacing);
        // dlog!("w0: {}, tx: {}", w0, tx);
        ts.tm = ts.tm.pre_transform(&Transform2D::create_translation(tx, ty));
        let _trm = ts.tm.pre_transform(&gs.ctm);
        //dlog!("post pos: {:?}", trm);

    }
    output.end_word()?;
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct MediaBox {
    pub llx: f64,
    pub lly: f64,
    pub urx: f64,
    pub ury: f64
}

fn apply_state<'a>(doc: &'a Document, gs: &mut GraphicsState<'a>, state: &'a Dictionary) {
    charge_work((state.len() / 128) as u64); // FORK P9: up to about 6 ns an entry
    for (k, v) in state.iter() {
        let k : &[u8] = k.as_ref();
        match k {
            b"SMask" => { match maybe_deref(doc, v)  {
                &Object::Name(ref name) => {
                    if name == b"None" {
                        gs.smask = None;
                    } else {
                        panic!("unexpected smask name")
                    }
                }
                &Object::Dictionary(ref dict) => {
                    gs.smask = Some(dict); // FORK P9
                }
                _ => { panic!("unexpected smask type {:?}", v) }
            }}
            b"Type" => { match v {
                &Object::Name(ref name) => {
                    assert_eq!(name, b"ExtGState")
                }
                _ => { panic!("unexpected type") }
            }}
            _ => {  dlog!("unapplied state: {:?} {:?}", k, v); }
        }
    }

}

#[derive(Debug)]
pub enum PathOp {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    // XXX: is it worth distinguishing the different kinds of curve ops?
    CurveTo(f64, f64, f64, f64, f64, f64),
    Rect(f64, f64, f64, f64),
    Close,
}

#[derive(Debug)]
pub struct Path {
    pub ops: Vec<PathOp>
}

impl Path {
    fn new() -> Path {
        Path { ops: Vec::new() }
    }
    fn current_point(&self) -> (f64, f64) {
        match self.ops.last().unwrap() {
            &PathOp::MoveTo(x, y) => { (x, y) }
            &PathOp::LineTo(x, y) => { (x, y) }
            &PathOp::CurveTo(_, _, _, _, x, y) => { (x, y) }
            _ => { panic!() }
        }
    }
}

#[derive(Clone, Debug)]
pub struct CalGray {
    white_point: [f64; 3],
    black_point: Option<[f64; 3]>,
    gamma: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct CalRGB {
    white_point: [f64; 3],
    black_point: Option<[f64; 3]>,
    gamma: Option<[f64; 3]>,
    matrix: Option<Vec<f64>>
}

#[derive(Clone, Debug)]
pub struct Lab {
    white_point: [f64; 3],
    black_point: Option<[f64; 3]>,
    range: Option<[f64; 4]>,
}

#[derive(Clone, Debug)]
pub enum AlternateColorSpace {
    DeviceGray,
    DeviceRGB,
    DeviceCMYK,
    CalRGB(CalRGB),
    CalGray(CalGray),
    Lab(Lab),
    ICCBased(Vec<u8>)
}

#[derive(Clone)]
pub struct Separation {
    name: String,
    alternate_space: AlternateColorSpace,
    tint_transform: Box<Function>,
}

#[derive(Clone)]
pub enum ColorSpace {
    DeviceGray,
    DeviceRGB,
    DeviceCMYK,
    DeviceN,
    Pattern,
    CalRGB(CalRGB),
    CalGray(CalGray),
    Lab(Lab),
    Separation(Separation),
    ICCBased(Vec<u8>)
}

fn make_colorspace<'a>(doc: &'a Document, name: &[u8], resources: &'a Dictionary) -> ColorSpace {
    match name {
        b"DeviceGray" => ColorSpace::DeviceGray,
        b"DeviceRGB" => ColorSpace::DeviceRGB,
        b"DeviceCMYK" => ColorSpace::DeviceCMYK,
        b"Pattern" => ColorSpace::Pattern,
        _ => {
            let colorspaces: &Dictionary = get(&doc, resources, b"ColorSpace");
            let cs: &Object = maybe_get_obj(doc, colorspaces, &name[..]).unwrap_or_else(|| panic!("missing colorspace {:?}", &name[..]));
            if let Ok(cs) = cs.as_array() {
                let cs_name = pdf_to_utf8(cs[0].as_name().expect("first arg must be a name"));
                match cs_name.as_ref() {
                    "Separation" => {
                        let name = pdf_to_utf8(cs[1].as_name().expect("second arg must be a name"));
                        let alternate_space = match &maybe_deref(doc, &cs[2]) {
                            Object::Name(name) => {
                                match &name[..] {
                                    b"DeviceGray" => AlternateColorSpace::DeviceGray,
                                    b"DeviceRGB" => AlternateColorSpace::DeviceRGB,
                                    b"DeviceCMYK" => AlternateColorSpace::DeviceCMYK,
                                    _ => panic!("unexpected color space name")
                                }
                            }
                            Object::Array(cs) => {
                                let cs_name = pdf_to_utf8(cs[0].as_name().expect("first arg must be a name"));
                                match cs_name.as_ref() {
                                    "ICCBased" => {
                                        let stream = maybe_deref(doc, &cs[1]).as_stream().unwrap();
                                        dlog!("ICCBased {:?}", stream);
                                        // XXX: we're going to be continually decompressing everytime this object is referenced
                                        AlternateColorSpace::ICCBased(get_contents(stream))
                                    }
                                    "CalGray" => {
                                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                                        AlternateColorSpace::CalGray(CalGray {
                                            white_point: get(&doc, dict, b"WhitePoint"),
                                            black_point: get(&doc, dict, b"BackPoint"),
                                            gamma: get(&doc, dict, b"Gamma"),
                                        })
                                    }
                                    "CalRGB" => {
                                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                                        AlternateColorSpace::CalRGB(CalRGB {
                                            white_point: get(&doc, dict, b"WhitePoint"),
                                            black_point: get(&doc, dict, b"BackPoint"),
                                            gamma: get(&doc, dict, b"Gamma"),
                                            matrix: get(&doc, dict, b"Matrix"),
                                        })
                                    }
                                    "Lab" => {
                                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                                        AlternateColorSpace::Lab(Lab {
                                            white_point: get(&doc, dict, b"WhitePoint"),
                                            black_point: get(&doc, dict, b"BackPoint"),
                                            range: get(&doc, dict, b"Range"),
                                        })
                                    }
                                    _ => panic!("Unexpected color space name")
                                }
                            }
                            _ => panic!("Alternate space should be name or array {:?}", cs[2])
                        };
                        let tint_transform = Box::new(Function::new(doc, maybe_deref(doc, &cs[3])));

                        dlog!("{:?} {:?} {:?}", name, alternate_space, tint_transform);
                        ColorSpace::Separation(Separation{ name, alternate_space, tint_transform})
                    }
                    "ICCBased" => {
                        let stream = maybe_deref(doc, &cs[1]).as_stream().unwrap();
                        dlog!("ICCBased {:?}", stream);
                        // XXX: we're going to be continually decompressing everytime this object is referenced
                        ColorSpace::ICCBased(get_contents(stream))
                    }
                    "CalGray" => {
                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                        ColorSpace::CalGray(CalGray {
                            white_point: get(&doc, dict, b"WhitePoint"),
                            black_point: get(&doc, dict, b"BackPoint"),
                            gamma: get(&doc, dict, b"Gamma"),
                        })
                    }
                    "CalRGB" => {
                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                        ColorSpace::CalRGB(CalRGB {
                            white_point: get(&doc, dict, b"WhitePoint"),
                            black_point: get(&doc, dict, b"BackPoint"),
                            gamma: get(&doc, dict, b"Gamma"),
                            matrix: get(&doc, dict, b"Matrix"),
                        })
                    }
                    "Lab" => {
                        let dict = cs[1].as_dict().expect("second arg must be a dict");
                        ColorSpace::Lab(Lab {
                            white_point: get(&doc, dict, b"WhitePoint"),
                            black_point: get(&doc, dict, b"BackPoint"),
                            range: get(&doc, dict, b"Range"),
                        })
                    }
                    "Pattern" => {
                        ColorSpace::Pattern
                    },
                    "DeviceGray" => ColorSpace::DeviceGray,
                    "DeviceRGB" => ColorSpace::DeviceRGB,
                    "DeviceCMYK" => ColorSpace::DeviceCMYK,
                    "DeviceN" => ColorSpace::DeviceN,
                    _ => {
                        panic!("color_space {:?} {:?} {:?}", name, cs_name, cs)
                    }
                }
            } else if let Ok(cs) = cs.as_name() {
                match pdf_to_utf8(cs).as_ref() {
                    "DeviceRGB" => ColorSpace::DeviceRGB,
                    "DeviceGray" => ColorSpace::DeviceGray,
                    _ => panic!()
                }
            } else {
                panic!();
            }
        }
    }
}

/// FORK P10: the fonts of one document, each built once for it, for a
/// caller that reads the document a page at a time
/// ([`output_doc_page_id`]).
///
/// A font a page's resources refer to by its object id is built at the
/// first page that sets it, kept here, and given to each later page that
/// sets the same object, so that its widths and its `/ToUnicode` map are
/// read from the file once and not once a page. A font written inline in a
/// resource dictionary, with no object id, is built again on each page that
/// sets it. Building a font reads the document and the font's dictionary
/// alone, never the page, so the font kept is the one a later page would
/// build.
///
/// What is kept is bounded, at about 128 MiB of what the fonts' tables
/// hold: a font that would take the cache past it empties the cache first,
/// and one that alone passes it is kept alone (FORK P13).
///
/// FORK P13: a font the cache put out, set again by a later page, is built
/// again out of an allowance for the file, 128 MiB of the weights of fonts
/// built again; one the allowance left cannot build ends its page at once,
/// as a page past its budget ends, and nothing is built. So fonts that
/// together pass the bound, set again and again, cost the file a bounded
/// amount of work, not one build a page. Where no budget is set
/// ([`output_doc`]), neither is the allowance.
///
/// FORK P16: a font whose build panicked, other than at its page's budget,
/// is not built again: a later page that sets it ends at once, as it would
/// after the same work, the build being the same on every page.
///
/// A page that panics, its budget spent among the ways, leaves the cache as
/// it found it but for the fonts the page finished building, the allowance
/// spent on one it began to build again, and the font whose build panicked
/// (FORK P16): a font is kept only once it is built whole, and a font kept
/// is never changed. A caller that catches the panic can hand the cache to
/// the next page.
pub struct FontCache<'a> {
    doc: &'a Document,
    fonts: HashMap<ObjectId, Rc<dyn PdfFont + 'a>>,
    weight: usize,
    built: HashMap<ObjectId, usize>, // FORK P13: the weight of each font built, held or put out
    again: usize, // FORK P13: what is left of the file's allowance, AGAIN_BYTES
    failed: std::collections::HashSet<ObjectId>, // FORK P16: fonts whose build panicked, other than at the budget
}

// FORK P16: the message a page panics with where it sets a font whose build
// panicked on an earlier page
const FONT_FAILED: &str = "pdf-extract: the font's build panicked on an earlier page";

// FORK P10: the most FontCache keeps, as its fonts' weights; and the parts
// of a font's weight: the font itself, beside its tables, and each entry of
// a table (its slot and, in a Unicode map, its text's allocation), to which
// a map's entry adds the bytes of its text
const CACHE_BYTES: usize = 128 << 20;
const FONT_BYTES: usize = 1024;
const ENTRY_BYTES: usize = 96;

// FORK P13: the weights of fonts a file may build again, each having been
// built and put out of the cache: as much again as the cache holds.
const AGAIN_BYTES: usize = CACHE_BYTES;

// FORK P10: a Unicode map's weight
fn map_weight(map: &Option<HashMap<u32, String>>) -> usize {
    map.as_ref().map_or(0, |m| m.values().map(|s| ENTRY_BYTES + s.len()).sum())
}

impl<'a> FontCache<'a> {
    /// An empty cache for `doc`'s fonts.
    pub fn new(doc: &'a Document) -> FontCache<'a> {
        FontCache { doc, fonts: HashMap::new(), weight: 0, built: HashMap::new(), again: AGAIN_BYTES, failed: Default::default() } // FORK P13, P16
    }

    // FORK P10: the cache bound to `doc`, emptied first where it held
    // another document's fonts, as an object id names another object there
    fn bind(&mut self, doc: &'a Document) {
        if !std::ptr::eq(self.doc, doc) {
            *self = FontCache::new(doc);
        }
    }

    // FORK P10: the font of object `id`, whose dictionary is `dict`: the one
    // kept, for a unit of the page's budget, or one built, charged to the
    // page as any font built is, and kept. A panic while it is built, the
    // budget's among them, leaves the fonts kept as they were.
    //
    // FORK P13: every font built is kept, one that would take the cache past its
    // bound after the cache is emptied, so one that alone passes the bound is
    // kept alone. Keeping it holds no more than building it took, and one font's
    // weight is bounded by the file and one page's budget: an entry of its
    // tables made from an item of an array of the file (a width, a name of a
    // /Differences) weighs less than the 120 bytes lopdf's document already
    // holds for that item, whatever it is charged (16 widths a unit, P9 and
    // P14); every other entry is charged a unit or more (a bfrange's code, a
    // unit each, and from P18 a /W range's CID; an entry parsed, two bytes or
    // more at half a unit each), for at
    // most about 100 bytes of weight, 96 and its text. So one font weighs at
    // most about 200 MB beside its file's arrays at a budget of 2,000,000 units.
    // Since every font built is kept, a font built before and not held is one
    // the cache put out: building it again spends its weight of the file's
    // allowance first, and where what is left is less, the page ends at once, as
    // a page past its budget ends, and nothing is built. As the budget, the
    // allowance holds only where a budget is set (P6): output_doc, which sets
    // none, builds such a font again, as upstream did on every page.
    //
    // FORK P16: a build that panics, other than at the page's budget, is
    // caught, its font's id remembered, and the panic resumed, reaching the
    // caller as before; a later page that sets the font ends at once, which
    // it would after the same work, as a build reads the document and the
    // font's dictionary alone. A build the page's budget cut short is not
    // remembered, since a later page with its budget whole may finish it:
    // each try is bounded by its page's budget, and the tries together by
    // the file's budget its caller keeps (last_page_work). Where no budget
    // is set, the first such panic ends output_doc's reading, and the cache
    // made for it, so that no page meets the record and the reading is
    // upstream's.
    fn font(&mut self, id: ObjectId, dict: &'a Dictionary) -> Rc<dyn PdfFont + 'a> {
        if let Some(font) = self.fonts.get(&id) {
            charge_work(1);
            return font.clone();
        }
        if self.failed.contains(&id) { // FORK P16
            std::panic::panic_any(FONT_FAILED); // FORK P16
        } // FORK P16
        if let Some(&weight) = self.built.get(&id) { // FORK P13
            if weight > self.again && WORK_LEFT.with(|left| left.get().is_some()) {
                std::panic::panic_any(WORK_SPENT);
            }
            self.again = self.again.saturating_sub(weight);
        }
        let doc = self.doc; // FORK P16
        let font = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make_font(doc, dict))) { // FORK P16
            Ok(font) => font, // FORK P16
            Err(panic) => { // FORK P16
                if panic.downcast_ref::<&str>() != Some(&WORK_SPENT) { // FORK P16
                    self.failed.insert(id); // FORK P16
                } // FORK P16
                std::panic::resume_unwind(panic) // FORK P16
            } // FORK P16
        }; // FORK P16
        let weight = font.weight();
        if self.weight + weight > CACHE_BYTES { // FORK P13: the font kept whatever its weight
            self.fonts.clear();
            self.weight = 0;
        }
        self.fonts.insert(id, font.clone());
        self.weight += weight;
        self.built.insert(id, weight); // FORK P13
        font
    }
}

struct Processor<'a, 'f> {
    fonts: &'f mut FontCache<'a>, // FORK P10: the document's
    page_fonts: HashMap<*const Dictionary, Rc<dyn PdfFont + 'a>>, // FORK P10: the page's, by their dictionaries
    form_depth: u32, // FORK P2
    drawers: Vec<&'a Dictionary>, // FORK P11: the resources of what drew the stream being read, the page's first
}

impl<'a, 'f> Processor<'a, 'f> {
    fn new(fonts: &'f mut FontCache<'a>) -> Processor<'a, 'f> {
        Processor { fonts, page_fonts: HashMap::new(), form_depth: 0, drawers: Vec::new() } // FORK P11
    }

    // FORK P11: the /Font dictionary that holds `name`, for a stream whose
    // resources are `resources`: their own, or where they have none or it
    // lacks the name, that of the nearest stream that drew this one, out to
    // the page's, as viewers look a font up. A form's resources should hold
    // every font its content sets, and some producers leave out one its page
    // holds, a page which read before P10 and was lost after it. Each
    // dictionary looked in past the stream's own costs a unit, and there are
    // at most 32 (P2). Where none holds the name, the stream's own /Font, as
    // before: the page panics at the name, or at /Font where there is none.
    fn font_dictionary(&self, doc: &'a Document, resources: &'a Dictionary, name: &[u8]) -> &'a Dictionary {
        let holding = |resources: &'a Dictionary| maybe_get::<&'a Dictionary>(doc, resources, b"Font").filter(|fonts| fonts.has(name));
        if let Some(fonts) = holding(resources) {
            return fonts;
        }
        for drawer in self.drawers.iter().rev() {
            charge_work(1);
            if let Some(fonts) = holding(drawer) {
                return fonts;
            }
        }
        get(doc, resources, b"Font")
    }

    // FORK P10: the font `name` names in `fonts`, a resource dictionary's
    // /Font. A name is its own resource dictionary's alone, and a form's
    // /F1 may be another font than its page's, so the page keeps its fonts
    // by their dictionaries and not by name, each built at most once a
    // page. A font the resources refer to by object id is the document's
    // (FontCache), built at most once for it; one written inline in them
    // is the page's alone.
    fn font(&mut self, doc: &'a Document, fonts: &'a Dictionary, name: &[u8]) -> Rc<dyn PdfFont + 'a> {
        let dict: &'a Dictionary = get(doc, fonts, name);
        let key: *const Dictionary = dict;
        if let Some(font) = self.page_fonts.get(&key) {
            return font.clone();
        }
        let font = match fonts.get(name).and_then(|o| o.as_reference()) {
            Ok(id) => self.fonts.font(id, dict),
            Err(_) => make_font(doc, dict),
        };
        self.page_fonts.insert(key, font.clone());
        font
    }

    fn process_stream(&mut self, doc: &'a Document, content: Vec<u8>, resources: &'a Dictionary, media_box: &MediaBox, output: &mut dyn OutputDev, page_num: u32) -> Result<(), OutputError> {
        let content = Content::decode(&content).unwrap();
        let mut gs: GraphicsState = GraphicsState {
            ts: TextState {
                font: None,
                font_size: std::f64::NAN,
                character_spacing: 0.,
                word_spacing: 0.,
                horizontal_scaling: 100. / 100.,
                leading: 0.,
                rise: 0.,
                tm: Transform2D::identity(),
            },
            fill_color: Rc::new(Vec::new()), // FORK P9
            fill_colorspace: Rc::new(ColorSpace::DeviceGray), // FORK P9
            stroke_color: Rc::new(Vec::new()), // FORK P9
            stroke_colorspace: Rc::new(ColorSpace::DeviceGray), // FORK P9
            line_width: 1.,
            ctm: Transform2D::identity(),
            smask: None
        };
        //let mut ts = &mut gs.ts;
        let mut gs_stack = Vec::new();
        let mut mc_stack = Vec::new();
        // XXX: replace tlm with a point for text start
        let mut tlm = Transform2D::identity();
        let mut path = Path::new();
        let flip_ctm = Transform2D::row_major(1., 0., 0., -1., 0., media_box.ury - media_box.lly);
        dlog!("MediaBox {:?}", media_box);
        for operation in &content.operations {
            //dlog!("op: {:?}", operation);
            charge_work(1); // FORK P6: one unit for each operator read

            match operation.operator.as_ref() {
                "BT" => {
                    tlm = Transform2D::identity();
                    gs.ts.tm = tlm;
                }
                "ET" => {
                    tlm = Transform2D::identity();
                    gs.ts.tm = tlm;
                }
                "cm" => {
                    assert!(operation.operands.len() == 6);
                    let m = Transform2D::row_major(as_num(&operation.operands[0]),
                                                   as_num(&operation.operands[1]),
                                                   as_num(&operation.operands[2]),
                                                   as_num(&operation.operands[3]),
                                                   as_num(&operation.operands[4]),
                                                   as_num(&operation.operands[5]));
                    gs.ctm = gs.ctm.pre_transform(&m);
                    dlog!("matrix {:?}", gs.ctm);
                }
                "CS" => {
                    let name = operation.operands[0].as_name().unwrap();
                    gs.stroke_colorspace = Rc::new(make_colorspace(doc, name, resources)); // FORK P9
                }
                "cs" => {
                    let name = operation.operands[0].as_name().unwrap();
                    gs.fill_colorspace = Rc::new(make_colorspace(doc, name, resources)); // FORK P9
                }
                "SC" | "SCN" => {
                    gs.stroke_color = Rc::new(match *gs.stroke_colorspace { // FORK P9
                        ColorSpace::Pattern => { dlog!("unhandled pattern color"); Vec::new() }
                        _ => { operation.operands.iter().map(|x| as_num(x)).collect() }
                    });
                }
                "sc" | "scn" => {
                    gs.fill_color = Rc::new(match *gs.fill_colorspace { // FORK P9
                        ColorSpace::Pattern => { dlog!("unhandled pattern color"); Vec::new() }
                        _ => { operation.operands.iter().map(|x| as_num(x)).collect() }
                    });
                }
                "G" | "g" | "RG" | "rg" | "K" | "k" => {
                    dlog!("unhandled color operation {:?}", operation);
                }
                "TJ" => {
                    match operation.operands[0] {
                        Object::Array(ref array) => {
                            for e in array {
                                match e {
                                    &Object::String(ref s, _) => {
                                        show_text(&mut gs, s, &tlm, &flip_ctm, output)?;
                                    }
                                    &Object::Integer(i) => {
                                        let ts = &mut gs.ts;
                                        let w0 = 0.;
                                        let tj = i as f64;
                                        let ty = 0.;
                                        let tx = ts.horizontal_scaling * ((w0 - tj / 1000.) * ts.font_size);
                                        ts.tm = ts.tm.pre_transform(&Transform2D::create_translation(tx, ty));
                                        dlog!("adjust text by: {} {:?}", i, ts.tm);
                                    }
                                    &Object::Real(i) => {
                                        let ts = &mut gs.ts;
                                        let w0 = 0.;
                                        let tj = i as f64;
                                        let ty = 0.;
                                        let tx = ts.horizontal_scaling * ((w0 - tj / 1000.) * ts.font_size);
                                        ts.tm = ts.tm.pre_transform(&Transform2D::create_translation(tx, ty));
                                        dlog!("adjust text by: {} {:?}", i, ts.tm);
                                    }
                                    _ => { dlog!("kind of {:?}", e); }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                "Tj" => {
                    match operation.operands[0] {
                        Object::String(ref s, _) => {
                            show_text(&mut gs, s, &tlm, &flip_ctm, output)?;
                        }
                        _ => { panic!("unexpected Tj operand {:?}", operation) }
                    }
                }
                "Tc" => {
                    gs.ts.character_spacing = as_num(&operation.operands[0]);
                }
                "Tw" => {
                    gs.ts.word_spacing = as_num(&operation.operands[0]);
                }
                "Tz" => {
                    gs.ts.horizontal_scaling = as_num(&operation.operands[0]) / 100.;
                }
                "TL" => {
                    gs.ts.leading = as_num(&operation.operands[0]);
                }
                "Tf" => {
                    let name = operation.operands[0].as_name().unwrap();
                    let fonts = self.font_dictionary(doc, resources, name); // FORK P11
                    let font = self.font(doc, fonts, name); // FORK P10
                    {
                        /*let file = font.get_descriptor().and_then(|desc| desc.get_file());
                    if let Some(file) = file {
                        let file_contents = filter_data(file.as_stream().unwrap());
                        let mut cursor = Cursor::new(&file_contents[..]);
                        //let f = Font::read(&mut cursor);
                        //dlog!("font file: {:?}", f);
                    }*/
                    }
                    gs.ts.font = Some(font);

                    gs.ts.font_size = as_num(&operation.operands[1]);
                    dlog!("font {} size: {} {:?}", pdf_to_utf8(name), gs.ts.font_size, operation);
                }
                "Ts" => {
                    gs.ts.rise = as_num(&operation.operands[0]);
                }
                "Tm" => {
                    assert!(operation.operands.len() == 6);
                    tlm = Transform2D::row_major(as_num(&operation.operands[0]),
                                                 as_num(&operation.operands[1]),
                                                 as_num(&operation.operands[2]),
                                                 as_num(&operation.operands[3]),
                                                 as_num(&operation.operands[4]),
                                                 as_num(&operation.operands[5]));
                    gs.ts.tm = tlm;
                    dlog!("Tm: matrix {:?}", gs.ts.tm);
                    output.end_line()?;
                }
                "Td" => {
                    /* Move to the start of the next line, offset from the start of the current line by (tx , ty ).
                   tx and ty are numbers expressed in unscaled text space units.
                   More precisely, this operator performs the following assignments:
                 */
                    assert!(operation.operands.len() == 2);
                    let tx = as_num(&operation.operands[0]);
                    let ty = as_num(&operation.operands[1]);
                    dlog!("translation: {} {}", tx, ty);

                    tlm = tlm.pre_transform(&Transform2D::create_translation(tx, ty));
                    gs.ts.tm = tlm;
                    dlog!("Td matrix {:?}", gs.ts.tm);
                    output.end_line()?;
                }

                "TD" => {
                    /* Move to the start of the next line, offset from the start of the current line by (tx , ty ).
                   As a side effect, this operator sets the leading parameter in the text state.
                 */
                    assert!(operation.operands.len() == 2);
                    let tx = as_num(&operation.operands[0]);
                    let ty = as_num(&operation.operands[1]);
                    dlog!("translation: {} {}", tx, ty);
                    gs.ts.leading = -ty;

                    tlm = tlm.pre_transform(&Transform2D::create_translation(tx, ty));
                    gs.ts.tm = tlm;
                    dlog!("TD matrix {:?}", gs.ts.tm);
                    output.end_line()?;
                }

                "T*" => {
                    let tx = 0.0;
                    let ty = -gs.ts.leading;

                    tlm = tlm.pre_transform(&Transform2D::create_translation(tx, ty));
                    gs.ts.tm = tlm;
                    dlog!("T* matrix {:?}", gs.ts.tm);
                    output.end_line()?;
                }
                // FORK P7: the ' and " text operators, as upstream pull request 168 has them
                "'" | "\"" => {
                    // Move to the next line and show the string; `"` also sets word and character spacing
                    if operation.operator == "\"" {
                        gs.ts.word_spacing = as_num(&operation.operands[0]);
                        gs.ts.character_spacing = as_num(&operation.operands[1]);
                    }
                    tlm = tlm.pre_transform(&Transform2D::create_translation(0.0, -gs.ts.leading));
                    gs.ts.tm = tlm;
                    output.end_line()?;
                    if let Some(Object::String(ref s, _)) = operation.operands.last() {
                        show_text(&mut gs, s, &tlm, &flip_ctm, output)?;
                    }
                }
                "q" => { gs_stack.push(gs.clone()); }
                "Q" => {
                    let s = gs_stack.pop();
                    if let Some(s) = s {
                        gs = s;
                    } else {
                        warn!("No state to pop");
                    }
                }
                "gs" => {
                    let ext_gstate: &Dictionary = get(doc, resources, b"ExtGState");
                    let name = operation.operands[0].as_name().unwrap();
                    let state: &Dictionary = get(doc, ext_gstate, name);
                    apply_state(doc, &mut gs, state);
                }
                "i" => { dlog!("unhandled graphics state flattness operator {:?}", operation); }
                "w" => { gs.line_width = as_num(&operation.operands[0]); }
                "J" | "j" | "M" | "d" | "ri"  => { dlog!("unknown graphics state operator {:?}", operation); }
                "m" => { path.ops.push(PathOp::MoveTo(as_num(&operation.operands[0]), as_num(&operation.operands[1]))) }
                "l" => { path.ops.push(PathOp::LineTo(as_num(&operation.operands[0]), as_num(&operation.operands[1]))) }
                "c" => {
                    path.ops.push(PathOp::CurveTo(
                        as_num(&operation.operands[0]),
                        as_num(&operation.operands[1]),
                        as_num(&operation.operands[2]),
                        as_num(&operation.operands[3]),
                        as_num(&operation.operands[4]),
                        as_num(&operation.operands[5])))
                }
                "v" => {
                    let (x, y) = path.current_point();
                    path.ops.push(PathOp::CurveTo(
                        x,
                        y,
                        as_num(&operation.operands[0]),
                        as_num(&operation.operands[1]),
                        as_num(&operation.operands[2]),
                        as_num(&operation.operands[3])))
                }
                "y" => {
                    path.ops.push(PathOp::CurveTo(
                        as_num(&operation.operands[0]),
                        as_num(&operation.operands[1]),
                        as_num(&operation.operands[2]),
                        as_num(&operation.operands[3]),
                        as_num(&operation.operands[2]),
                        as_num(&operation.operands[3])))
                }
                "h" => { path.ops.push(PathOp::Close) }
                "re" => {
                    path.ops.push(PathOp::Rect(as_num(&operation.operands[0]),
                                               as_num(&operation.operands[1]),
                                               as_num(&operation.operands[2]),
                                               as_num(&operation.operands[3])))
                }
                "s" | "f*" | "B" | "B*" | "b" => {
                    dlog!("unhandled path op {:?}", operation);
                }
                "S" => {
                    output.stroke(&gs.ctm, &gs.stroke_colorspace, &gs.stroke_color, &path)?;
                    path.ops.clear();
                }
                "F" | "f" => {
                    output.fill(&gs.ctm, &gs.fill_colorspace, &gs.fill_color, &path)?;
                    path.ops.clear();
                }
                "W" | "w*" => { dlog!("unhandled clipping operation {:?}", operation); }
                "n" => {
                    dlog!("discard {:?}", path);
                    path.ops.clear();
                }
                "BMC" | "BDC" => {
                    mc_stack.push(operation);
                }
                "EMC" => {
                    mc_stack.pop();
                }
                "Do" => {
                    // `Do` process an entire subdocument, so we do a recursive call to `process_stream`
                    // with the subdocument content and resources
                    let xobject: &Dictionary = get(&doc, resources, b"XObject");
                    let name = operation.operands[0].as_name().unwrap();
                    let xf: &Stream = get(&doc, xobject, name);
                    // FORK P1: only a form is a content stream; a picture is not drawing (issue 153)
                    if xf.dict.get(b"Subtype").and_then(|s| s.as_name()).map(|s| s != b"Form").unwrap_or(false) { continue; }
                    // FORK P2: bound the nesting of forms, so a form that draws itself ends
                    if self.form_depth >= 32 { continue; }
                    self.drawers.push(resources); // FORK P11: where the form's own resources lack a font
                    let resources = maybe_get_obj(&doc, &xf.dict, b"Resources").and_then(|n| n.as_dict().ok()).unwrap_or(resources);
                    let contents = get_contents(xf);
                    self.form_depth += 1;
                    let r = self.process_stream(&doc, contents, resources, &media_box, output, page_num);
                    self.form_depth -= 1;
                    self.drawers.pop(); // FORK P11
                    r?;
                }
                _ => { dlog!("unknown operation {:?}", operation); }

            }
        }
        Ok(())
    }
}


pub trait OutputDev {
    fn begin_page(&mut self, page_num: u32, media_box: &MediaBox, art_box: Option<(f64, f64, f64, f64)>)-> Result<(), OutputError>;
    fn end_page(&mut self)-> Result<(), OutputError>;
    fn output_character(&mut self, trm: &Transform, width: f64, spacing: f64, font_size: f64, char: &str) -> Result<(), OutputError>;
    fn begin_word(&mut self)-> Result<(), OutputError>;
    fn end_word(&mut self)-> Result<(), OutputError>;
    fn end_line(&mut self)-> Result<(), OutputError>;
    fn stroke(&mut self, _ctm: &Transform, _colorspace: &ColorSpace, _color: &[f64], _path: &Path)-> Result<(), OutputError> {Ok(())}
    fn fill(&mut self, _ctm: &Transform, _colorspace: &ColorSpace, _color: &[f64], _path: &Path)-> Result<(), OutputError> {Ok(())}
}


pub struct HTMLOutput<'a>  {
    file: &'a mut dyn std::io::Write,
    flip_ctm: Transform,
    last_ctm: Transform,
    buf_ctm: Transform,
    buf_font_size: f64,
    buf: String
}

fn insert_nbsp(input: &str) -> String {
    let mut result = String::new();
    let mut word_end = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ' ' {
            if !word_end || chars.peek().filter(|x| **x != ' ').is_none() {
                result += "&nbsp;";
            } else {
                result += " ";
            }
            word_end = false;
        } else {
            word_end = true;
            result.push(c);
        }
    }
    result
}

impl<'a> HTMLOutput<'a> {
    pub fn new(file: &mut dyn std::io::Write) -> HTMLOutput {
        HTMLOutput {
            file,
            flip_ctm: Transform2D::identity(),
            last_ctm: Transform2D::identity(),
            buf_ctm: Transform2D::identity(),
            buf: String::new(),
            buf_font_size: 0.,
        }
    }
    fn flush_string(&mut self) -> Result<(), OutputError>{
        if self.buf.len() != 0 {

            let position = self.buf_ctm.post_transform(&self.flip_ctm);
            let transformed_font_size_vec = self.buf_ctm.transform_vector(vec2(self.buf_font_size, self.buf_font_size));
            // get the length of one sized of the square with the same area with a rectangle of size (x, y)
            let transformed_font_size = (transformed_font_size_vec.x * transformed_font_size_vec.y).sqrt();
            let (x, y) = (position.m31, position.m32);
            warn!("flush {} {:?}", self.buf, (x,y));

            write!(self.file, "<div style='position: absolute; left: {}px; top: {}px; font-size: {}px'>{}</div>\n",
                   x, y, transformed_font_size, insert_nbsp(&self.buf))?;
        }
        Ok(())
    }
}

type ArtBox = (f64, f64, f64, f64);

impl<'a> OutputDev for HTMLOutput<'a> {
    fn begin_page(&mut self, page_num: u32, media_box: &MediaBox, _: Option<ArtBox>) -> Result<(), OutputError> {
        write!(self.file, "<meta charset='utf-8' /> ")?;
        write!(self.file, "<!-- page {} -->", page_num)?;
        write!(self.file, "<div id='page{}' style='position: relative; height: {}px; width: {}px; border: 1px black solid'>", page_num, media_box.ury - media_box.lly, media_box.urx - media_box.llx)?;
        self.flip_ctm = Transform::row_major(1., 0., 0., -1., 0., media_box.ury - media_box.lly);
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError> {
        self.flush_string()?;
        self.buf = String::new();
        self.last_ctm = Transform::identity();
        write!(self.file, "</div>")?;
        Ok(())
    }
    fn output_character(&mut self, trm: &Transform, width: f64, spacing: f64, font_size: f64, char: &str) -> Result<(), OutputError>{
        if trm.approx_eq(&self.last_ctm) {
            let position = trm.post_transform(&self.flip_ctm);
            let (x, y) = (position.m31, position.m32);

            warn!("accum {} {:?}", char, (x,y));
            self.buf += char;
        } else {
            warn!("flush {} {:?} {:?} {} {} {}", char, trm, self.last_ctm, width, font_size, spacing);
            self.flush_string()?;
            self.buf = char.to_owned();
            self.buf_font_size = font_size;
            self.buf_ctm = *trm;
        }
        let position = trm.post_transform(&self.flip_ctm);
        let transformed_font_size_vec = trm.transform_vector(vec2(font_size, font_size));
        // get the length of one sized of the square with the same area with a rectangle of size (x, y)
        let transformed_font_size = (transformed_font_size_vec.x * transformed_font_size_vec.y).sqrt();
        let (x, y) = (position.m31, position.m32);
        write!(self.file, "<div style='position: absolute; color: red; left: {}px; top: {}px; font-size: {}px'>{}</div>",
               x, y, transformed_font_size, char)?;
        self.last_ctm = trm.pre_transform(&Transform2D::create_translation(width * font_size + spacing, 0.));

        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> {Ok(())}
    fn end_word(&mut self) -> Result<(), OutputError> {Ok(())}
    fn end_line(&mut self) -> Result<(), OutputError> {Ok(())}
}

pub struct SVGOutput<'a>  {
    file: &'a mut dyn std::io::Write
}
impl<'a> SVGOutput<'a> {
    pub fn new(file: &mut dyn std::io::Write) -> SVGOutput {
        SVGOutput{file}
    }
}

impl<'a> OutputDev for SVGOutput<'a> {
    fn begin_page(&mut self, _page_num: u32, media_box: &MediaBox, art_box: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        let ver = 1.1;
        write!(self.file, "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n")?;
        if ver == 1.1 {
            write!(self.file, r#"<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">"#)?;
        } else {
            write!(self.file, r#"<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.0//EN" "http://www.w3.org/TR/2001/REC-SVG-20010904/DTD/svg10.dtd">"#)?;
        }
        if let Some(art_box) = art_box {
            let width = art_box.2 - art_box.0;
            let height = art_box.3 - art_box.1;
            let y = media_box.ury - art_box.1 - height;
            write!(self.file, "<svg width=\"{}\" height=\"{}\" xmlns=\"http://www.w3.org/2000/svg\" version=\"{}\" viewBox='{} {} {} {}'>", width, height, ver, art_box.0, y, width, height)?;
        } else {
            let width = media_box.urx - media_box.llx;
            let height = media_box.ury - media_box.lly;
            write!(self.file, "<svg width=\"{}\" height=\"{}\" xmlns=\"http://www.w3.org/2000/svg\" version=\"{}\" viewBox='{} {} {} {}'>", width, height, ver, media_box.llx, media_box.lly, width, height)?;
        }
        write!(self.file, "\n")?;
        type Mat = Transform;

        let ctm = Mat::create_scale(1., -1.).post_translate(vec2(0., media_box.ury));
        write!(self.file, "<g transform='matrix({}, {}, {}, {}, {}, {})'>\n",
               ctm.m11,
               ctm.m12,
               ctm.m21,
               ctm.m22,
               ctm.m31,
               ctm.m32,
        )?;
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError>{
        write!(self.file, "</g>\n")?;
        write!(self.file, "</svg>")?;
        Ok(())
    }
    fn output_character(&mut self, _trm: &Transform, _width: f64, _spacing: f64, _font_size: f64, _char: &str) -> Result<(), OutputError>{
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> {Ok(())}
    fn end_word(&mut self) -> Result<(), OutputError> {Ok(())}
    fn end_line(&mut self) -> Result<(), OutputError> {Ok(())}
    fn fill(&mut self, ctm: &Transform, _colorspace: &ColorSpace, _color: &[f64], path: &Path) -> Result<(), OutputError>{
        write!(self.file, "<g transform='matrix({}, {}, {}, {}, {}, {})'>",
               ctm.m11,
               ctm.m12,
               ctm.m21,
               ctm.m22,
               ctm.m31,
               ctm.m32,
        )?;

        /*if path.ops.len() == 1 {
            if let PathOp::Rect(x, y, width, height) = path.ops[0] {
                write!(self.file, "<rect x={} y={} width={} height={} />\n", x, y, width, height);
                write!(self.file, "</g>");
                return;
            }
        }*/
        let mut d = Vec::new();
        for op in &path.ops {
            match op {
                &PathOp::MoveTo(x, y) => { d.push(format!("M{} {}", x, y))}
                &PathOp::LineTo(x, y) => { d.push(format!("L{} {}", x, y))},
                &PathOp::CurveTo(x1, y1, x2, y2, x, y) => { d.push(format!("C{} {} {} {} {} {}", x1, y1, x2, y2, x, y))},
                &PathOp::Close => { d.push(format!("Z"))},
                &PathOp::Rect(x, y, width, height) => {
                    d.push(format!("M{} {}", x, y));
                    d.push(format!("L{} {}", x + width, y));
                    d.push(format!("L{} {}", x + width, y + height));
                    d.push(format!("L{} {}", x, y + height));
                    d.push(format!("Z"));
                }

            }
        }
        write!(self.file, "<path d='{}' />", d.join(" "))?;
        write!(self.file, "</g>")?;
        write!(self.file, "\n")?;
        Ok(())
    }
}

/*
File doesn't implement std::fmt::Write so we have
to do some gymnastics to accept a File or String
See https://github.com/rust-lang/rust/issues/51305
*/

pub trait ConvertToFmt {
    type Writer: std::fmt::Write;
    fn convert(self) -> Self::Writer;
}

impl<'a> ConvertToFmt for &'a mut String {
    type Writer = &'a mut String;
    fn convert(self) -> Self::Writer {
        self
    }
}

pub struct WriteAdapter<W> {
    f: W,
}

impl<W: std::io::Write> std::fmt::Write for WriteAdapter<W> {
    fn write_str(&mut self, s: &str) -> Result<(), std::fmt::Error> {
        self.f.write_all(s.as_bytes()).map_err(|_| fmt::Error)
    }
}

impl<'a> ConvertToFmt for &'a mut dyn std::io::Write {
    type Writer = WriteAdapter<Self>;
    fn convert(self) -> Self::Writer {
        WriteAdapter { f: self }
    }
}

impl<'a> ConvertToFmt for &'a mut File {
    type Writer = WriteAdapter<Self>;
    fn convert(self) -> Self::Writer {
        WriteAdapter { f: self }
    }
}

pub struct PlainTextOutput<W: ConvertToFmt>   {
    writer: W::Writer,
    last_end: f64,
    last_y: f64,
    first_char: bool,
    flip_ctm: Transform,
}

impl<W: ConvertToFmt> PlainTextOutput<W> {
    pub fn new(writer: W) -> PlainTextOutput<W> {
        PlainTextOutput{
            writer: writer.convert(),
            last_end: 100000.,
            first_char: false,
            last_y: 0.,
            flip_ctm: Transform2D::identity(),
        }
    }
}

/* There are some structural hints that PDFs can use to signal word and line endings:
 * however relying on these is not likely to be sufficient. */
impl<W: ConvertToFmt> OutputDev for PlainTextOutput<W> {
    fn begin_page(&mut self, _page_num: u32, media_box: &MediaBox, _: Option<ArtBox>) -> Result<(), OutputError> {
        self.flip_ctm = Transform2D::row_major(1., 0., 0., -1., 0., media_box.ury - media_box.lly);
        Ok(())
    }
    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
    fn output_character(&mut self, trm: &Transform, width: f64, _spacing: f64, font_size: f64, char: &str) -> Result<(), OutputError> {
        let position = trm.post_transform(&self.flip_ctm);
        let transformed_font_size_vec = trm.transform_vector(vec2(font_size, font_size));
        // get the length of one sized of the square with the same area with a rectangle of size (x, y)
        let transformed_font_size = (transformed_font_size_vec.x*transformed_font_size_vec.y).sqrt();
        let (x, y) = (position.m31, position.m32);
        use std::fmt::Write;
        //dlog!("last_end: {} x: {}, width: {}", self.last_end, x, width);
        if self.first_char {
            if (y - self.last_y).abs() > transformed_font_size * 1.5 {
                write!(self.writer, "\n")?;
            }

            // we've moved to the left and down
            if x < self.last_end && (y - self.last_y).abs() > transformed_font_size * 0.5 {
                write!(self.writer, "\n")?;
            }

            if x > self.last_end + transformed_font_size * 0.1 {
                dlog!("width: {}, space: {}, thresh: {}", width, x - self.last_end, transformed_font_size * 0.1);
                write!(self.writer, " ")?;
            }
        }
        //let norm = unicode_normalization::UnicodeNormalization::nfkc(char);
        write!(self.writer, "{}", char)?;
        self.first_char = false;
        self.last_y = y;
        self.last_end = x + width * transformed_font_size;
        Ok(())
    }
    fn begin_word(&mut self) -> Result<(), OutputError> {
        self.first_char = true;
        Ok(())
    }
    fn end_word(&mut self) -> Result<(), OutputError> {Ok(())}
    fn end_line(&mut self) -> Result<(), OutputError>{
        //write!(self.file, "\n");
        Ok(())
    }
}


pub fn print_metadata(doc: &Document) {
    dlog!("Version: {}", doc.version);
    if let Some(ref info) = get_info(&doc) {
        for (k, v) in *info {
            match v {
                &Object::String(ref s, StringFormat::Literal) => { dlog!("{}: {}", pdf_to_utf8(k), pdf_to_utf8(s)); }
                _ => {}
            }
        }
    }
    dlog!("Page count: {}", get::<i64>(&doc, &get_pages(&doc), b"Count"));
    dlog!("Pages: {:?}", get_pages(&doc));
    dlog!("Type: {:?}", get_pages(&doc).get(b"Type").and_then(|x| x.as_name()).unwrap());
}

/// Extract the text from a pdf at `path` and return a `String` with the results
pub fn extract_text<P: std::convert::AsRef<std::path::Path>>(path: P) -> Result<String, OutputError> {
    let mut s = String::new();
    {
        let mut output = PlainTextOutput::new(&mut s);
        let mut doc = Document::load(path)?;
        maybe_decrypt(&mut doc)?;
        output_doc(&doc, &mut output)?;
    }
    Ok(s)
}

fn maybe_decrypt(doc: &mut Document) -> Result<(), OutputError> {
    if ! doc.is_encrypted() {
        return Ok(());
    }

    if let Err(e) = doc.decrypt("") {
        if let Error::Decryption(DecryptionError::IncorrectPassword) = e {
            error!("Encrypted documents must be decrypted with a password using {{extract_text|extract_text_from_mem|output_doc}}_encrypted")
        }

        return Err(OutputError::PdfError(e));
    }

    Ok(())
}

pub fn extract_text_encrypted<P: std::convert::AsRef<std::path::Path>>(
    path: P,
    password: &str,
) -> Result<String, OutputError> {
    let mut s = String::new();
    {
        let mut output = PlainTextOutput::new(&mut s);
        let mut doc = Document::load(path)?;
        output_doc_encrypted(&mut doc, &mut output, password)?;
    }
    Ok(s)
}

pub fn extract_text_from_mem(buffer: &[u8]) -> Result<String, OutputError> {
    let mut s = String::new();
    {
        let mut output = PlainTextOutput::new(&mut s);
        let mut doc = Document::load_mem(buffer)?;
        maybe_decrypt(&mut doc)?;
        output_doc(&doc, &mut output)?;
    }
    Ok(s)
}

pub fn extract_text_from_mem_encrypted(
    buffer: &[u8],
    password: &str,
) -> Result<String, OutputError> {
    let mut s = String::new();
    {
        let mut output = PlainTextOutput::new(&mut s);
        let mut doc = Document::load_mem(buffer)?;
        output_doc_encrypted(&mut doc, &mut output, password)?;
    }
    Ok(s)
}


fn extract_text_by_page(doc: &Document, page_num: u32) -> Result<String, OutputError> {
    let mut s = String::new();
    {
        let mut output = PlainTextOutput::new(&mut s);
        output_doc_page(doc, &mut output, page_num)?;
    }
    Ok(s)
}

/// Extract the text from a pdf at `path` and return a `Vec<String>` with the results separately by page

pub fn extract_text_by_pages<P: std::convert::AsRef<std::path::Path>>(path: P) -> Result<Vec<String>, OutputError> {
    let mut v = Vec::new();
    {
        let mut doc = Document::load(path)?;
        maybe_decrypt(&mut doc)?;
        let mut page_num = 1;
        while let Ok(content) = extract_text_by_page(&doc, page_num) {
            v.push(content);
            page_num += 1;
        }
    }
    Ok(v)
}

pub fn extract_text_by_pages_encrypted<P: std::convert::AsRef<std::path::Path>>(path: P, password: &str) -> Result<Vec<String>, OutputError> {
    let mut v = Vec::new();
    {
        let mut doc = Document::load(path)?;
        doc.decrypt(password)?;
        let mut page_num = 1;
        while let Ok(content) = extract_text_by_page(&mut doc, page_num) {
            v.push(content);
            page_num += 1;
        }
    }
    Ok(v)
}

pub fn extract_text_from_mem_by_pages(buffer: &[u8]) -> Result<Vec<String>, OutputError> {
    let mut v = Vec::new();
    {
        let mut doc = Document::load_mem(buffer)?;
        maybe_decrypt(&mut doc)?;
        let mut page_num = 1;
        while let Ok(content) = extract_text_by_page(&doc, page_num) {
            v.push(content);
            page_num += 1;
        }
    }
    Ok(v)
}

pub fn extract_text_from_mem_by_pages_encrypted(buffer: &[u8], password: &str) -> Result<Vec<String>, OutputError> {
    let mut v = Vec::new();
    {
        let mut doc = Document::load_mem(buffer)?;
        doc.decrypt(password)?;
        let mut page_num = 1;
        while let Ok(content) = extract_text_by_page(&doc, page_num) {
            v.push(content);
            page_num += 1;
        }
    }
    Ok(v)
}


fn get_inherited<'a, T: FromObj<'a>>(doc: &'a Document, dict: &'a Dictionary, key: &[u8]) -> Option<T> {
    get_inherited_depth(doc, dict, key, 0)
}

// FORK P3: bound the climb through /Parent, so a loop of parents ends
fn get_inherited_depth<'a, T: FromObj<'a>>(doc: &'a Document, dict: &'a Dictionary, key: &[u8], depth: u32) -> Option<T> {
    let o: Option<T> = get(doc, dict, key);
    if let Some(o) = o {
        Some(o)
    } else {
        if depth >= 64 { return None; }
        let parent = dict.get(b"Parent")
            .and_then(|parent| parent.as_reference())
            .and_then(|id| doc.get_dictionary(id)).ok()?;
        get_inherited_depth(doc, parent, key, depth + 1)
    }
}

pub fn output_doc_encrypted(
    doc: &mut Document,
    output: &mut dyn OutputDev,
    password: &str,
) -> Result<(), OutputError> {
    doc.decrypt(password)?;
    output_doc(doc, output)
}

/// Parse a given document and output it to `output`
pub fn output_doc(doc: &Document, output: &mut dyn OutputDev) -> Result<(), OutputError> {
    if doc.is_encrypted() {
        error!("Encrypted documents must be decrypted with a password using {{extract_text|extract_text_from_mem|output_doc}}_encrypted");
    }
    let pages = doc.get_pages();
    let mut fonts = FontCache::new(doc); // FORK P10
    for dict in pages {
        let page_num = dict.0;
        let object_id = dict.1;
        output_doc_inner(page_num, object_id, doc, &mut fonts, output)?;
    }
    Ok(())
}

pub fn output_doc_page(doc: &Document, output: &mut dyn OutputDev, page_num: u32) -> Result<(), OutputError> {
    if doc.is_encrypted() {
        error!("Encrypted documents must be decrypted with a password using {{extract_text|extract_text_from_mem|output_doc}}_encrypted");
    }
    let pages = doc.get_pages();
    let object_id = pages.get(&page_num).ok_or(lopdf::Error::PageNumberNotFound(page_num))?;
    output_doc_inner(page_num, *object_id, doc, &mut FontCache::new(doc), output)?;
    Ok(())
}

/// FORK P4: one page by its object id, so a caller walks the page tree once
///
/// FORK P6: with a budget on the page's work, `budget` units: one for each
/// operator read, and one for each 64 bytes of each stream decoded while the
/// page is read (its content, a form's, a font's file and map, a colour
/// space's profile). Past it, the reading panics, and a caller that catches
/// the panic loses the page alone.
///
/// FORK P10: with `fonts`, the document's fonts, each built once for it
/// ([`FontCache`]): one cache made for the document and handed to the call
/// for each of its pages, so that a page given a font an earlier page built
/// does not build it again. A cache made for another document is emptied
/// and made this one's.
pub fn output_doc_page_id<'a>(doc: &'a Document, output: &mut dyn OutputDev, page_num: u32, object_id: ObjectId, budget: u64, fonts: &mut FontCache<'a>) -> Result<(), OutputError> {
    let _budget = WorkBudget::set(budget); // FORK P6
    fonts.bind(doc); // FORK P10
    output_doc_inner(page_num, object_id, doc, fonts, output)?;
    Ok(())
}

fn output_doc_inner<'a>(page_num: u32, object_id: ObjectId, doc: &'a Document, fonts: &mut FontCache<'a>, output: &mut dyn OutputDev) -> Result<(), OutputError> {
    let page_dict = doc.get_object(object_id).unwrap().as_dict().unwrap();
    dlog!("page {} {:?}", page_num, page_dict);
    // FORK P10: font resource names (e.g. /F0) are unique only within one
    // resource dictionary, so fonts are kept by what they are and never by
    // name: the page's by their dictionaries, the document's by their
    // object ids (Processor::font), where upstream kept a page's by name and
    // emptied the table at each page. The empty resources a page lacking any
    // is given are a static, as the fonts the document keeps outlive a call.
    static EMPTY_RESOURCES: std::sync::OnceLock<Dictionary> = std::sync::OnceLock::new();
    let empty_resources: &'static Dictionary = EMPTY_RESOURCES.get_or_init(Dictionary::new);
    let mut p = Processor::new(fonts);
    // XXX: Some pdfs lack a Resources directory
    let resources = get_inherited(doc, page_dict, b"Resources").unwrap_or(empty_resources);
    dlog!("resources {:?}", resources);
    // pdfium searches up the page tree for MediaBoxes as needed
    let media_box: Vec<f64> = get_inherited(doc, page_dict, b"MediaBox").expect("MediaBox");
    let media_box = MediaBox { llx: media_box[0], lly: media_box[1], urx: media_box[2], ury: media_box[3] };
    let art_box = get::<Option<Vec<f64>>>(&doc, page_dict, b"ArtBox")
        .map(|x| (x[0], x[1], x[2], x[3]));
    output.begin_page(page_num, &media_box, art_box)?;
    let content = doc.get_page_content(object_id);
    charge_bytes(content.len()); // FORK P6
    p.process_stream(&doc, content, resources, &media_box, output, page_num)?;
    output.end_page()?;
    Ok(())
}

// FORK P10: the fonts of a document, built once for it
#[cfg(test)]
mod font_cache_tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    // A ToUnicode map giving code `A` the character `to`.
    fn map(to: char) -> Vec<u8> {
        format!("/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
                 1 begincodespacerange <00> <ff> endcodespacerange\n\
                 1 beginbfchar <41> <{:04x}> endbfchar\n\
                 endcmap CMapName currentdict /CMap defineresource pop end end\n", to as u32).into_bytes()
    }

    // A simple font of no standard name, its map `map`.
    fn font(doc: &mut Document, map: Vec<u8>) -> ObjectId {
        let map = doc.add_object(Stream::new(Dictionary::new(), map));
        let mut font = Dictionary::new();
        font.set("Type", "Font");
        font.set("Subtype", "Type1");
        font.set("BaseFont", "Kit");
        font.set("Encoding", "WinAnsiEncoding");
        font.set("ToUnicode", map);
        doc.add_object(font)
    }

    // Resources whose /F1 is font `id`.
    fn f1(id: ObjectId) -> Dictionary {
        let mut fonts = Dictionary::new();
        fonts.set("F1", id);
        let mut resources = Dictionary::new();
        resources.set("Font", fonts);
        resources
    }

    // The code `A` drawn in /F1.
    const DRAW_A: &[u8] = b"BT /F1 12 Tf 72 720 Td (A) Tj ET";

    // A document of one page for each of `pages`, its content and resources.
    fn document(build: impl FnOnce(&mut Document) -> Vec<(Vec<u8>, Dictionary)>) -> Document {
        let mut doc = Document::with_version("1.5");
        let pages = build(&mut doc);
        let tree = doc.new_object_id();
        let mut kids = Vec::new();
        for (content, resources) in pages {
            let content = doc.add_object(Stream::new(Dictionary::new(), content));
            let mut page = Dictionary::new();
            page.set("Type", "Page");
            page.set("Parent", tree);
            page.set("MediaBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);
            page.set("Contents", content);
            page.set("Resources", resources);
            kids.push(doc.add_object(page).into());
        }
        let mut root = Dictionary::new();
        root.set("Type", "Pages");
        root.set("Count", kids.len() as i64);
        root.set("Kids", kids);
        doc.objects.insert(tree, Object::Dictionary(root));
        let mut catalog = Dictionary::new();
        catalog.set("Type", "Catalog");
        catalog.set("Pages", tree);
        let catalog = doc.add_object(catalog);
        doc.trailer.set("Root", catalog);
        doc
    }

    // Page `n`'s text, from 1, within `budget`; `None` where it panics.
    fn page<'a>(doc: &'a Document, fonts: &mut FontCache<'a>, n: u32, budget: u64) -> Option<String> {
        let id = doc.get_pages()[&n];
        catch_unwind(AssertUnwindSafe(|| {
            let mut text = String::new();
            output_doc_page_id(doc, &mut PlainTextOutput::new(&mut text), n, id, budget, fonts).ok()?;
            Some(text.trim().to_string())
        })).ok().flatten()
    }

    #[test]
    fn a_font_an_earlier_page_built_is_not_built_again() {
        let doc = document(|doc| {
            let f = font(doc, map('x'));
            vec![(DRAW_A.to_vec(), f1(f)), (DRAW_A.to_vec(), f1(f))]
        });
        // Building the font costs more than 50 units, and a page given it
        // built costs less.
        let mut fonts = FontCache::new(&doc);
        assert_eq!(page(&doc, &mut fonts, 2, 50), None);
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("x"));
        assert_eq!(fonts.fonts.len(), 1);
        assert_eq!(page(&doc, &mut fonts, 2, 50).as_deref(), Some("x"));
    }

    #[test]
    fn a_page_lost_while_a_font_is_built_keeps_nothing() {
        let doc = document(|doc| {
            let f = font(doc, map('x'));
            let mut bad = Dictionary::new();
            bad.set("Type", "Font");
            bad.set("Subtype", "Type1");
            bad.set("BaseFont", "Kit");
            bad.set("Encoding", "NoSuchEncoding");
            let bad = doc.add_object(bad);
            vec![(DRAW_A.to_vec(), f1(f)), (DRAW_A.to_vec(), f1(bad))]
        });
        let mut fonts = FontCache::new(&doc);
        // The budget spent while the font is built.
        assert_eq!(page(&doc, &mut fonts, 1, 50), None);
        assert!(fonts.fonts.is_empty() && fonts.weight == 0);
        // A font whose building panics.
        assert_eq!(page(&doc, &mut fonts, 2, 2_000_000), None);
        assert!(fonts.fonts.is_empty() && fonts.weight == 0);
        // The next page builds the font whole, and keeps it.
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("x"));
        assert_eq!(fonts.fonts.len(), 1);
    }

    #[test]
    fn fonts_of_one_name_in_two_resource_dictionaries_are_each_their_own() {
        let doc = document(|doc| {
            let (x, y) = (font(doc, map('x')), font(doc, map('y')));
            let mut form = Dictionary::new();
            form.set("Type", "XObject");
            form.set("Subtype", "Form");
            form.set("BBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);
            form.set("Resources", f1(y));
            let form = doc.add_object(Stream::new(form, b"BT /F1 12 Tf 72 700 Td (A) Tj ET".to_vec()));
            let mut forms = Dictionary::new();
            forms.set("Fm1", form);
            let mut resources = f1(x);
            resources.set("XObject", forms);
            vec![
                (DRAW_A.to_vec(), f1(x)),
                (DRAW_A.to_vec(), f1(y)),
                ([DRAW_A, b" /Fm1 Do"].concat(), resources),
            ]
        });
        let mut fonts = FontCache::new(&doc);
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("x"));
        assert_eq!(page(&doc, &mut fonts, 2, 2_000_000).as_deref(), Some("y"));
        let third = page(&doc, &mut fonts, 3, 2_000_000).unwrap();
        assert!(third.contains('x') && third.contains('y'), "{:?}", third);
    }

    // FORK P11: a form whose content is `content`, its own resources
    // `resources` where it has any.
    fn form(doc: &mut Document, resources: Option<Dictionary>, content: &[u8]) -> ObjectId {
        let mut form = Dictionary::new();
        form.set("Type", "XObject");
        form.set("Subtype", "Form");
        form.set("BBox", vec![0.into(), 0.into(), 612.into(), 792.into()]);
        if let Some(resources) = resources {
            form.set("Resources", resources);
        }
        doc.add_object(Stream::new(form, content.to_vec()))
    }

    // FORK P11: `resources` with form `id` as its /Fm1.
    fn drawing(mut resources: Dictionary, id: ObjectId) -> Dictionary {
        let mut forms = Dictionary::new();
        forms.set("Fm1", id);
        resources.set("XObject", forms);
        resources
    }

    // FORK P11: resources whose /Font is `fonts`.
    fn with_fonts(fonts: Dictionary) -> Dictionary {
        let mut resources = Dictionary::new();
        resources.set("Font", fonts);
        resources
    }

    // FORK P11: `A` drawn in /F1, then the form /Fm1 drawn.
    const DRAW_A_AND_FM1: &[u8] = b"BT /F1 12 Tf 72 720 Td (A) Tj ET /Fm1 Do";

    // FORK P11: a form whose own resources lack the font its content sets,
    // as some producers write them, reads by the font of what drew it, as
    // viewers read it; a form whose own resources hold the name reads by
    // its own font (P10), whatever its page holds.
    #[test]
    fn a_form_whose_resources_lack_its_font_reads_by_what_drew_it() {
        let doc = document(|doc| {
            let (x, y) = (font(doc, map('x')), font(doc, map('y')));
            let mut only_f2 = Dictionary::new();
            only_f2.set("F2", y);
            let mut own_f1 = Dictionary::new();
            own_f1.set("F1", y);
            vec![
                Some(with_fonts(only_f2)),       // its /Font another name alone
                Some(with_fonts(Dictionary::new())), // its /Font empty
                Some(Dictionary::new()),         // no /Font at all
                None,                            // no resources at all
                Some(with_fonts(own_f1)),        // its own /F1, another font
            ].into_iter().map(|resources| {
                let fm = form(doc, resources, DRAW_A);
                (DRAW_A_AND_FM1.to_vec(), drawing(f1(x), fm))
            }).collect()
        });
        let mut fonts = FontCache::new(&doc);
        for n in 1..=4 {
            let text = page(&doc, &mut fonts, n, 2_000_000);
            assert_eq!(text.as_deref().map(|t| t.matches('x').count()), Some(2), "page {}: {:?}", n, text);
        }
        let own = page(&doc, &mut fonts, 5, 2_000_000).unwrap();
        assert!(own.contains('x') && own.contains('y'), "{:?}", own);
    }

    // FORK P11: a form drawn by a form looks outward through both, and
    // takes the nearest that holds the name; where none does, the page is
    // lost as before.
    #[test]
    fn a_form_in_a_form_looks_outward_to_the_page() {
        let doc = document(|doc| {
            let (x, y) = (font(doc, map('x')), font(doc, map('y')));
            let mut only_f2 = Dictionary::new();
            only_f2.set("F2", y);
            let mut own_f1 = Dictionary::new();
            own_f1.set("F1", y);
            // The inner form lacks /F1 on every page; the outer lacks it on
            // the first, holds its own on the second.
            let inner = form(doc, Some(with_fonts(Dictionary::new())), DRAW_A);
            let lacking = form(doc, Some(drawing(with_fonts(only_f2.clone()), inner)), b"/Fm1 Do");
            let holding = form(doc, Some(drawing(with_fonts(own_f1), inner)), b"/Fm1 Do");
            let nowhere = form(doc, Some(drawing(with_fonts(only_f2.clone()), inner)), b"/Fm1 Do");
            vec![
                (DRAW_A_AND_FM1.to_vec(), drawing(f1(x), lacking)),
                (DRAW_A_AND_FM1.to_vec(), drawing(f1(x), holding)),
                (b"/Fm1 Do".to_vec(), drawing(with_fonts(only_f2), nowhere)),
            ]
        });
        let mut fonts = FontCache::new(&doc);
        let first = page(&doc, &mut fonts, 1, 2_000_000);
        assert_eq!(first.as_deref().map(|t| t.matches('x').count()), Some(2), "{:?}", first);
        let second = page(&doc, &mut fonts, 2, 2_000_000).unwrap();
        assert!(second.contains('x') && second.contains('y'), "{:?}", second);
        assert_eq!(page(&doc, &mut fonts, 3, 2_000_000), None);
    }

    #[test]
    fn a_cache_handed_another_document_is_emptied_first() {
        // Two documents alike but for their font's map, its object the same.
        let one = document(|doc| { let f = font(doc, map('x')); vec![(DRAW_A.to_vec(), f1(f))] });
        let two = document(|doc| { let f = font(doc, map('y')); vec![(DRAW_A.to_vec(), f1(f))] });
        let mut fonts = FontCache::new(&one);
        assert_eq!(page(&one, &mut fonts, 1, 2_000_000).as_deref(), Some("x"));
        assert_eq!(page(&two, &mut fonts, 1, 2_000_000).as_deref(), Some("y"));
        assert!(std::ptr::eq(fonts.doc, &two) && fonts.fonts.len() == 1);
    }

    #[test]
    fn what_the_cache_keeps_is_bounded() {
        // Fonts of 53,248 codes each, one a page: some twenty-five fill the
        // bound.
        let wide = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
                     1 begincodespacerange <0000> <ffff> endcodespacerange\n\
                     1 beginbfrange <0000> <cfff> <0041> endbfrange\n\
                     endcmap CMapName currentdict /CMap defineresource pop end end\n";
        let doc = document(|doc| (0..30).map(|_| {
            let mut font = Dictionary::new();
            font.set("Type", "Font");
            font.set("Subtype", "Type1");
            font.set("BaseFont", "Kit");
            font.set("Encoding", "WinAnsiEncoding");
            let map = doc.add_object(Stream::new(Dictionary::new(), wide.to_vec()));
            font.set("ToUnicode", map);
            (b"BT /F1 12 Tf 72 720 Td (\x00) Tj ET".to_vec(), f1(doc.add_object(font)))
        }).collect());
        let mut fonts = FontCache::new(&doc);
        let mut most = 0;
        for n in 1..=30 {
            assert!(page(&doc, &mut fonts, n, u64::MAX).is_some());
            assert!(fonts.weight <= CACHE_BYTES);
            most = most.max(fonts.fonts.len());
        }
        assert!(most > 1 && fonts.fonts.len() < most, "{} {}", most, fonts.fonts.len());
    }

    // FORK P12: a Type1 font of no standard name whose program is `program`,
    // with no /Encoding of its own, so that it reads by its program's.
    fn type1(doc: &mut Document, program: Vec<u8>) -> ObjectId {
        let file = doc.add_object(Stream::new(Dictionary::new(), program));
        let mut descriptor = Dictionary::new();
        descriptor.set("Type", "FontDescriptor");
        descriptor.set("FontName", "Kit");
        descriptor.set("Flags", 4);
        descriptor.set("FontFile", file);
        let mut font = Dictionary::new();
        font.set("Type", "Font");
        font.set("Subtype", "Type1");
        font.set("BaseFont", "Kit");
        font.set("FontDescriptor", descriptor);
        doc.add_object(font)
    }

    // FORK P12: a program's cleartext part as a font tool writes one, its
    // encoding giving code `A` the glyph `B`, ending at `currentfile eexec`.
    const CLEARTEXT: &[u8] = b"%!PS-AdobeFont-1.0: Kit 001.001\n11 dict begin\n\
        /FontInfo 2 dict dup begin\n/FullName (Kit) readonly def\n/Weight (Regular) readonly def\nend readonly def\n\
        /FontName /Kit def\n/PaintType 0 def\n/FontType 1 def\n/FontMatrix [0.001 0 0 0.001 0 0] readonly def\n\
        /Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\ndup 65 /B put\nreadonly def\n\
        /FontBBox {0 0 1000 1000} readonly def\ncurrentdict end\ncurrentfile eexec\n";

    // FORK P12: `len` bytes that look made at random, as an encrypted part does.
    fn noise(len: usize) -> Vec<u8> {
        let mut x: u64 = 0x2545_f491_4f6c_dd1d;
        (0..len).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 24) as u8 }).collect()
    }

    // FORK P12: a page that draws `A` in each of `fonts`, named /F1 on.
    fn type1_page(fonts: Vec<ObjectId>) -> (Vec<u8>, Dictionary) {
        let mut names = Dictionary::new();
        let mut content = b"BT 72 720 Td".to_vec();
        for (k, id) in fonts.into_iter().enumerate() {
            names.set(format!("F{}", k + 1), id);
            content.extend(format!(" /F{} 12 Tf (A) Tj", k + 1).into_bytes());
        }
        content.extend(b" ET");
        (content, with_fonts(names))
    }

    // FORK P12: a page of ten Type1 fonts of 450 KB each, most of each the
    // encrypted part its parser never reads, was charged half a unit for
    // each of their bytes, 2.3 million, and lost; it reads, in a moment.
    #[test]
    fn type1_programs_are_charged_for_their_cleartext_alone() {
        let doc = document(|doc| {
            let fonts = (0..10).map(|_| type1(doc, [CLEARTEXT, &noise(450 << 10)].concat())).collect();
            vec![type1_page(fonts)]
        });
        let mut fonts = FontCache::new(&doc);
        let start = std::time::Instant::now();
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("BBBBBBBBBB"));
        assert!(start.elapsed() < std::time::Duration::from_secs(1), "{:?}", start.elapsed());
    }

    // FORK P12: megabytes the grammar can read after an early `eexec` are
    // not read, nor charged; megabytes of it before `eexec` still are, and
    // end the page at its budget before the grammar reads them.
    #[test]
    fn what_a_type1_program_holds_past_eexec_is_not_read() {
        let tokens = b"1 2 add pop ".repeat((5 << 20) / 12);
        let doc = document(|doc| {
            let after = type1(doc, [CLEARTEXT, &tokens].concat());
            let cut = CLEARTEXT.len() - b"currentfile eexec\n".len();
            let before = type1(doc, [&CLEARTEXT[..cut], &tokens, b"currentfile eexec\n"].concat());
            vec![type1_page(vec![after]), type1_page(vec![before])]
        });
        let mut fonts = FontCache::new(&doc);
        let start = std::time::Instant::now();
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("B"));
        assert!(start.elapsed() < std::time::Duration::from_secs(1), "{:?}", start.elapsed());
        let start = std::time::Instant::now();
        assert_eq!(page(&doc, &mut fonts, 2, 2_000_000), None);
        assert!(start.elapsed() < std::time::Duration::from_secs(1), "{:?}", start.elapsed());
    }

    // FORK P13: a simple font whose map is one bfrange of `codes` codes, as
    // finding 05 wrote them: two lines that weigh about 96 bytes a code.
    fn ranged(doc: &mut Document, codes: u32) -> ObjectId {
        font(doc, format!("/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
                           1 begincodespacerange <000000> <ffffff> endcodespacerange\n\
                           1 beginbfrange <000000> <{:06x}> <0000> endbfrange\n\
                           endcmap CMapName currentdict /CMap defineresource pop end end\n", codes - 1).into_bytes())
    }

    // FORK P13: a page that draws `A` in each of `fonts`, named /F1 on.
    fn drawn_in(fonts: &[ObjectId]) -> (Vec<u8>, Dictionary) {
        let mut names = Dictionary::new();
        let mut content = b"BT 72 720 Td".to_vec();
        for (k, id) in fonts.iter().enumerate() {
            names.set(format!("F{}", k + 1), *id);
            content.extend(format!(" /F{} 12 Tf (A) Tj", k + 1).into_bytes());
        }
        content.extend(b" ET");
        (content, with_fonts(names))
    }

    // FORK P13: finding 05's shape A. A font that alone passes the bound,
    // here by 78 KB, was never kept, and every page that set it built it
    // again; it is kept, alone, and a book of 300 pages that set it builds
    // it once.
    #[test]
    fn a_font_past_the_bound_alone_is_kept_alone() {
        let doc = document(|doc| {
            let heavy = ranged(doc, 1_400_000);
            (0..300).map(|_| drawn_in(&[heavy])).collect()
        });
        let mut fonts = FontCache::new(&doc);
        let start = std::time::Instant::now(); // FORK P16
        assert!(page(&doc, &mut fonts, 1, 2_000_000).is_some());
        let build = start.elapsed(); // FORK P16
        assert!(fonts.fonts.len() == 1 && fonts.weight > CACHE_BYTES, "{} {}", fonts.fonts.len(), fonts.weight);
        // Building it costs 1.4 million units; each page after reads in a
        // thousand.
        let mut times = Vec::new(); // FORK P16
        for n in 2..=300 {
            let start = std::time::Instant::now(); // FORK P16
            assert!(page(&doc, &mut fonts, n, 1_000).is_some(), "page {}", n);
            times.push(start.elapsed()); // FORK P16
        }
        assert!(middle(times) < build / 100, "{:?}", build); // FORK P16
    }

    // FORK P16: the middle of `times`: what most of the pages took, where
    // another test freeing hundreds of megabytes on another thread can stall
    // one page of this one for most of a second, as the tests of P13 and P16
    // do.
    fn middle(mut times: Vec<std::time::Duration>) -> std::time::Duration {
        times.sort();
        times[times.len() / 2]
    }

    // FORK P13: finding 05's shape B. Two fonts that together pass the
    // bound, both set on every page of 300, emptied the cache at each build
    // and were both built on every page, each page inside its budget, the
    // file past any caller's time. Built again, a font the cache put out
    // spends the file's allowance; past it, a page that needs one is lost
    // at once, nothing built.
    #[test]
    fn fonts_that_together_pass_the_bound_are_built_again_within_the_allowance() {
        let mut ids = Vec::new();
        let doc = document(|doc| {
            ids = vec![ranged(doc, 700_000), ranged(doc, 700_000)];
            (0..300).map(|_| drawn_in(&ids)).collect()
        });
        let start = std::time::Instant::now();
        let mut fonts = FontCache::new(&doc);
        // The first page builds both, and keeps the second.
        assert!(page(&doc, &mut fonts, 1, 2_000_000).is_some());
        let builds = start.elapsed(); // FORK P16
        // The second builds the first again, half the allowance, and puts
        // the second out, which the allowance left cannot build again.
        assert_eq!(page(&doc, &mut fonts, 2, 2_000_000), None);
        assert!(fonts.fonts.len() == 1 && fonts.fonts.contains_key(&ids[0]));
        let (held, weight) = (fonts.fonts[&ids[0]].clone(), fonts.weight);
        // Every page after is lost at once, with no budget to end it, and
        // builds nothing: what is held is as it was.
        let mut times = Vec::new(); // FORK P16
        for n in 3..=300 {
            let lost = std::time::Instant::now(); // FORK P16
            assert_eq!(page(&doc, &mut fonts, n, u64::MAX), None, "page {}", n);
            times.push(lost.elapsed()); // FORK P16
            assert!(last_page_work() < 1_000, "page {}: {}", n, last_page_work()); // FORK P16
            assert!(fonts.fonts.len() == 1 && Rc::ptr_eq(&fonts.fonts[&ids[0]], &held) && fonts.weight == weight);
        }
        assert!(middle(times) < builds / 100, "{:?}", builds); // FORK P16
        assert!(start.elapsed() < std::time::Duration::from_secs(60), "{:?}", start.elapsed());
    }

    // FORK P13: as the budget, the allowance holds only where a budget is
    // set: output_doc, which sets none, reads every page, building again.
    #[test]
    fn with_no_budget_set_a_font_put_out_is_built_again() {
        let doc = document(|doc| {
            let ids = vec![ranged(doc, 700_000), ranged(doc, 700_000)];
            vec![drawn_in(&ids), drawn_in(&ids)]
        });
        let mut text = String::new();
        output_doc(&doc, &mut PlainTextOutput::new(&mut text)).unwrap();
        assert_eq!(text.matches('A').count(), 4, "{:?}", text);
    }

    // FORK P13: a page lost while it builds again a font the cache put out
    // leaves the fonts held as they were; the allowance counts the build
    // begun.
    #[test]
    fn a_page_lost_while_a_font_is_built_again_keeps_the_fonts_held() {
        let mut ids = Vec::new();
        let doc = document(|doc| {
            ids = vec![ranged(doc, 700_000), ranged(doc, 700_000)];
            vec![drawn_in(&ids), drawn_in(&ids[..1])]
        });
        let mut fonts = FontCache::new(&doc);
        assert!(page(&doc, &mut fonts, 1, 2_000_000).is_some());
        assert!(fonts.fonts.len() == 1 && fonts.fonts.contains_key(&ids[1]));
        let weight = fonts.weight;
        assert_eq!(page(&doc, &mut fonts, 2, 1_000), None);
        assert!(fonts.fonts.len() == 1 && fonts.fonts.contains_key(&ids[1]) && fonts.weight == weight);
        assert_eq!(page(&doc, &mut fonts, 2, u64::MAX), None);
        assert!(last_page_work() < 1_000, "{}", last_page_work()); // FORK P16: lost at once, nothing built
    }

    // FORK P14: a Type0 font whose /Encoding is a CMap of `ranges` cid
    // ranges, one to a block, the code 0x0041 in the last, so that a scan
    // for it looks at every range; its map gives the code 0x0041 the
    // character `A`. FORK P17: its codes two bytes, as the code space now
    // says, where four-byte bounds were read as two.
    fn type0(doc: &mut Document, ranges: u32) -> ObjectId {
        let mut cmap = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
                         1 begincodespacerange <0000> <FFFF> endcodespacerange\n".to_vec();
        for k in 0..ranges - 1 {
            cmap.extend(format!("1 begincidrange <{:04x}> <{:04x}> {} endcidrange\n", 0xf000 + k, 0xf000 + k, k).into_bytes());
        }
        cmap.extend(b"1 begincidrange <0041> <0041> 0 endcidrange\nendcmap\n");
        let encoding = doc.add_object(Stream::new(Dictionary::new(), cmap));
        let to_unicode = doc.add_object(Stream::new(Dictionary::new(), b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
            1 begincodespacerange <0000> <ffff> endcodespacerange\n1 beginbfchar <0041> <0041> endbfchar\nendcmap\n".to_vec()));
        let mut descriptor = Dictionary::new();
        descriptor.set("Type", "FontDescriptor");
        descriptor.set("FontName", "Kit");
        let mut cid = Dictionary::new();
        cid.set("Type", "Font");
        cid.set("Subtype", "CIDFontType0");
        cid.set("BaseFont", "Kit");
        cid.set("FontDescriptor", descriptor);
        cid.set("DW", 1000);
        let cid = doc.add_object(cid);
        let mut font = Dictionary::new();
        font.set("Type", "Font");
        font.set("Subtype", "Type0");
        font.set("BaseFont", "Kit");
        font.set("Encoding", encoding);
        font.set("DescendantFonts", vec![cid.into()]);
        font.set("ToUnicode", to_unicode);
        doc.add_object(font)
    }

    // FORK P14: what page `n` charges its budget, its fonts built before.
    fn charged<'a>(doc: &'a Document, fonts: &mut FontCache<'a>, n: u32) -> u64 {
        let id = doc.get_pages()[&n];
        let _budget = WorkBudget::set(u64::MAX);
        output_doc_inner(n, id, doc, fonts, &mut PlainTextOutput::new(&mut String::new())).unwrap();
        u64::MAX - WORK_LEFT.with(|left| left.get()).unwrap()
    }

    // FORK P14: each character's scan of a Type0 font's ranges was charged
    // a unit for each 1,024 ranges, rounded down, so that a scan of 1,019
    // ranges cost nothing; what each scan falls short of a unit is carried
    // to the next, and a page is charged a unit for each 1,024 ranges its
    // characters scan.
    #[test]
    fn a_page_is_charged_for_each_range_its_characters_scan() {
        const CHARS: u64 = 4096;
        let doc = document(|doc| [1, 1019, 1023].iter().map(|&ranges| {
            let font = type0(doc, ranges);
            let content = [&b"BT /F1 12 Tf 72 720 Td ("[..], &b"\x00A".repeat(CHARS as usize), b") Tj ET"].concat();
            (content, f1(font))
        }).collect());
        let mut fonts = FontCache::new(&doc);
        for n in 1..=3 {
            assert_eq!(page(&doc, &mut fonts, n, u64::MAX).map(|t| t.len()), Some(CHARS as usize));
        }
        let (one, most, more) = (charged(&doc, &mut fonts, 1), charged(&doc, &mut fonts, 2), charged(&doc, &mut fonts, 3));
        // Each character scans 4 places of the code space's one range and
        // its font's ranges: 5, 1,023 and 1,027 a character.
        let within = |a: u64, b: u64, ranges: u64| (b - a).abs_diff(CHARS * ranges / 1024) <= 2;
        assert!(within(one, most, 1023 - 5), "{} {} {}", one, most, more);
        assert!(within(most, more, 1027 - 1023), "{} {} {}", one, most, more);
    }

    // FORK P14: a Type0 font of one range whose descendant's /W is
    // `widths` widths written in arrays of `per`, each after its first CID.
    fn type0_widths(doc: &mut Document, widths: u32, per: u32) -> ObjectId {
        let font = type0(doc, 1);
        let cid = doc.get_dictionary(font).unwrap().get(b"DescendantFonts").unwrap().as_array().unwrap()[0].as_reference().unwrap();
        let mut w: Vec<Object> = Vec::new();
        for first in (0..widths).step_by(per as usize) {
            w.push((first as i64).into());
            w.push(Object::Array((first..(first + per).min(widths)).map(|_| 500.into()).collect()));
        }
        doc.get_object_mut(cid).unwrap().as_dict_mut().unwrap().set("W", w);
        font
    }

    // FORK P14: a Type0 font's /W was charged a unit for each 16 widths of
    // each inner array, rounded down, so that arrays of 15 cost nothing
    // beside their two places in the outer array; what each falls short of
    // a unit is carried, and the same widths cost the same in arrays of 15
    // as of 16, but for the outer array's places.
    #[test]
    fn widths_are_charged_however_they_are_split() {
        const WIDTHS: u32 = 61_440;
        let doc = document(|doc| [15, 16].iter().map(|&per| {
            let font = type0_widths(doc, WIDTHS, per);
            (b"BT /F1 12 Tf 72 720 Td (\x00A) Tj ET".to_vec(), f1(font))
        }).collect());
        // Each page builds its font.
        let fifteens = charged(&doc, &mut FontCache::new(&doc), 1);
        let sixteens = charged(&doc, &mut FontCache::new(&doc), 2);
        // The outer arrays' places: 2 for each inner array, 16 a unit.
        let places = (2 * (WIDTHS / 15 - WIDTHS / 16) / 16) as u64;
        assert!(fifteens.abs_diff(sixteens) <= places + 2, "{} {} {}", fifteens, sixteens, places);
        assert!(sixteens >= (WIDTHS / 16) as u64, "{}", sixteens);
    }

    // FORK P15: what each page spent of its budget, read by its caller after
    // the page returned or panicked, each page its own.
    #[test]
    fn a_caller_reads_what_each_page_spent() {
        // On a thread that has read no page: nothing.
        assert_eq!(std::thread::spawn(last_page_work).join().unwrap(), 0);
        let doc = document(|doc| {
            let f = font(doc, map('x'));
            let mut bad = Dictionary::new();
            bad.set("Type", "Font");
            bad.set("Subtype", "Type1");
            bad.set("BaseFont", "Kit");
            bad.set("Encoding", "NoSuchEncoding");
            let bad = doc.add_object(bad);
            vec![
                (DRAW_A.to_vec(), f1(f)),
                ([DRAW_A, b" "].concat().repeat(20), f1(f)),
                (DRAW_A.to_vec(), f1(bad)),
            ]
        });
        // What each page costs, measured as the budget's charges, its fonts
        // as the caller's cache will have them.
        let mut measured = FontCache::new(&doc);
        let (first, second) = (charged(&doc, &mut measured, 1), charged(&doc, &mut measured, 2));
        assert!(first != second);
        let mut fonts = FontCache::new(&doc);
        // A page that reads, then the next: each reports its own.
        assert_eq!(page(&doc, &mut fonts, 1, 2_000_000).as_deref(), Some("x"));
        assert_eq!(last_page_work(), first);
        assert!(page(&doc, &mut fonts, 2, 2_000_000).is_some());
        assert_eq!(last_page_work(), second);
        // A page that ends at its budget spent all of it.
        assert_eq!(page(&doc, &mut FontCache::new(&doc), 1, 50), None);
        assert_eq!(last_page_work(), 50);
        // A page that panics part way, its font's build failing: what it
        // spent until then, the build's start among it.
        assert_eq!(page(&doc, &mut fonts, 3, 2_000_000), None);
        let spent = last_page_work();
        assert!(spent >= 100 && spent < 2_000_000, "{}", spent);
    }

    // FORK P16: finding 08's simple font: its map one bfrange of `codes`
    // codes, its /Widths not running from /FirstChar to /LastChar, so that
    // its build panics at its end, after the map is built.
    fn dying(doc: &mut Document, codes: u32) -> ObjectId {
        let id = ranged(doc, codes);
        let font = doc.get_object_mut(id).unwrap().as_dict_mut().unwrap();
        font.set("FirstChar", 65);
        font.set("LastChar", 90);
        font.set("Widths", vec![500.into(), 501.into()]);
        id
    }

    // FORK P16: the same with a Type0 font whose descendant lacks its
    // /FontDescriptor, found missing after the map is built.
    fn dying_type0(doc: &mut Document, codes: u32) -> ObjectId {
        let font = type0(doc, 1);
        let cid = doc.get_dictionary(font).unwrap().get(b"DescendantFonts").unwrap().as_array().unwrap()[0].as_reference().unwrap();
        doc.get_object_mut(cid).unwrap().as_dict_mut().unwrap().remove(b"FontDescriptor");
        let map = doc.add_object(Stream::new(Dictionary::new(), format!("/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
            1 begincodespacerange <00000000> <ffffffff> endcodespacerange\n\
            1 beginbfrange <00000000> <{:08x}> <0000> endbfrange\nendcmap\n", codes - 1).into_bytes()));
        doc.get_object_mut(font).unwrap().as_dict_mut().unwrap().set("ToUnicode", map);
        font
    }

    // FORK P16: what page `n` panicked with, read within `budget`.
    fn panic_of<'a>(doc: &'a Document, fonts: &mut FontCache<'a>, n: u32, budget: u64) -> String {
        let id = doc.get_pages()[&n];
        let caught = catch_unwind(AssertUnwindSafe(|| {
            output_doc_page_id(doc, &mut PlainTextOutput::new(&mut String::new()), n, id, budget, fonts)
        }));
        let payload = caught.err().expect("the page panics");
        payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string())).unwrap()
    }

    // FORK P16: a book of 17 pages whose every page sets a font whose build
    // panics at its end, after nearly a page's budget of work: the first page
    // builds it and panics with the build's own panic; every later page is
    // lost at once, nothing built.
    fn built_once_then_lost(doc: &Document, why: &str) {
        let mut fonts = FontCache::new(doc);
        let start = std::time::Instant::now();
        let first = panic_of(doc, &mut fonts, 1, 2_000_000);
        let build = start.elapsed();
        assert!(first.contains(why), "{:?}", first);
        // A build of the font spends its map's 1,990,000 units.
        let mut builds = (last_page_work() >= 1_990_000) as u32;
        let mut times = Vec::new();
        for n in 2..=17 {
            let start = std::time::Instant::now();
            assert_eq!(page(doc, &mut fonts, n, 2_000_000), None, "page {}", n);
            times.push(start.elapsed());
            builds += (last_page_work() >= 1_990_000) as u32;
            assert!(last_page_work() < 1_000, "page {}: {}", n, last_page_work());
        }
        assert_eq!(builds, 1);
        // Each later page in a moment beside the build, by the middle of
        // their times.
        assert!(middle(times) < build / 100, "{:?}", build);
    }

    #[test]
    fn a_font_whose_build_panicked_is_not_built_again() {
        let doc = document(|doc| { let f = dying(doc, 1_990_000); (0..17).map(|_| drawn_in(&[f])).collect() });
        built_once_then_lost(&doc, "left == right");
    }

    #[test]
    fn a_type0_font_whose_build_panicked_is_not_built_again() {
        let doc = document(|doc| { let f = dying_type0(doc, 1_990_000); (0..17).map(|_| drawn_in(&[f])).collect() });
        built_once_then_lost(&doc, "required");
    }

    // FORK P16: a build the page's budget cut short, the page having spent
    // its budget first, is no build that panicked: the next page builds the
    // font.
    #[test]
    fn a_font_whose_build_the_budget_cut_is_built_on_the_next_page() {
        let doc = document(|doc| {
            let f = font(doc, map('x'));
            vec![([&b"0 0 m ".repeat(900)[..], DRAW_A].concat(), f1(f)), (DRAW_A.to_vec(), f1(f))]
        });
        let mut fonts = FontCache::new(&doc);
        assert_eq!(page(&doc, &mut fonts, 1, 1_000), None);
        assert_eq!(last_page_work(), 1_000);
        assert_eq!(page(&doc, &mut fonts, 2, 1_000).as_deref(), Some("x"));
        assert_eq!(fonts.fonts.len(), 1);
    }

    // FORK P16: where no budget is set, output_doc panics at the font as
    // upstream does, with the build's own panic.
    #[test]
    fn with_no_budget_set_a_font_whose_build_panics_panics_as_upstream() {
        let doc = document(|doc| { let f = dying(doc, 1_000); (0..3).map(|_| drawn_in(&[f])).collect() });
        let caught = catch_unwind(AssertUnwindSafe(|| output_doc(&doc, &mut PlainTextOutput::new(&mut String::new()))));
        let payload = caught.err().expect("output_doc panics");
        assert!(payload.downcast_ref::<String>().map_or(false, |m| m.contains("left == right")));
    }

    // FORK P17: a Type0 font in Identity-H whose descendant's /W is `w` and
    // its /DW 1000, its map giving the codes 1 to 4 the letters a to d and
    // the code 0x4e2d the character it is.
    fn identity_type0(doc: &mut Document, w: Vec<Object>) -> ObjectId {
        let to_unicode = doc.add_object(Stream::new(Dictionary::new(), b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
            1 begincodespacerange <0000> <ffff> endcodespacerange\n1 beginbfrange <0001> <0004> <0061> endbfrange\n\
            1 beginbfchar <4e2d> <4e2d> endbfchar\nendcmap\n".to_vec()));
        let mut descriptor = Dictionary::new();
        descriptor.set("Type", "FontDescriptor");
        descriptor.set("FontName", "Kit");
        let mut cid = Dictionary::new();
        cid.set("Type", "Font");
        cid.set("Subtype", "CIDFontType2");
        cid.set("BaseFont", "Kit");
        cid.set("FontDescriptor", descriptor);
        cid.set("DW", 1000);
        cid.set("W", w);
        let cid = doc.add_object(cid);
        let mut font = Dictionary::new();
        font.set("Type", "Font");
        font.set("Subtype", "Type0");
        font.set("BaseFont", "Kit");
        font.set("Encoding", "Identity-H");
        font.set("DescendantFonts", vec![cid.into()]);
        font.set("ToUnicode", to_unicode);
        doc.add_object(font)
    }

    // FORK P17: Identity-H and Identity-V, which this change is not to
    // touch, read as they did before it: the text by the code, which is
    // the CID, a two-byte code at a time, the spaces where the widths of
    // the array form of /W put them, and those of its range form, which
    // every CID's width the /DW then (until P18), not changing them: a
    // range-form letter is set beside the next by TJ, which moves from
    // where it ends, whatever its width.
    #[test]
    fn identity_fonts_read_as_before() {
        let w = || vec![1.into(), vec![Object::from(500), Object::from(500)].into(), 3.into(), 4.into(), 500.into(), 0x4e2d.into(), vec![Object::from(1000)].into()];
        let content = b"BT /F1 10 Tf 72 720 Td <00010002> Tj 14 0 Td <00014e2d> Tj 0 -20 Td [<0003> -400 <0004>] TJ ET".to_vec();
        let doc = document(|doc| ["Identity-H", "Identity-V"].iter().map(|&encoding| {
            let font = identity_type0(doc, w());
            doc.get_object_mut(font).unwrap().as_dict_mut().unwrap().set("Encoding", encoding);
            (content.clone(), f1(font))
        }).collect());
        let mut fonts = FontCache::new(&doc);
        for n in 1..=2 {
            assert_eq!(page(&doc, &mut fonts, n, 2_000_000).as_deref(), Some("ab a\u{4e2d}\n\nc d"), "page {}", n);
        }
        let mut doc = Document::with_version("1.5");
        let id = identity_type0(&mut doc, w());
        let font = PdfCIDFont::new(&doc, doc.get_dictionary(id).unwrap());
        let font: &dyn PdfFont = &font;
        let read: Vec<_> = font.char_codes(b"\x00\x01\x4e\x2d\x00\x20").map(|(c, len)| (c, len, font.decode_char(c), font.get_width(c))).collect();
        assert_eq!(read, [(1, 2, "a".to_string(), 500.), (0x4e2d, 2, "\u{4e2d}".to_string(), 1000.), (0x20, 2, "".to_string(), 1000.)]);
    }

    // FORK P17: a Type0 font whose /Encoding is a CMap of its own, `cmap`
    // its code spaces and cid ranges, its /W `w`, and its map giving the
    // codes 0x41, 0x0105, 0x8140 and 0xa1 the letters A, B and C and the
    // half-width full stop, and the code 0x01f9, 505, an X, by which a
    // text looked up by CID 505 would show.
    fn own_cmap_type0(doc: &mut Document, cmap: &str, w: Vec<Object>) -> ObjectId {
        let font = identity_type0(doc, w);
        let encoding = doc.add_object(Stream::new(Dictionary::new(), format!("/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
            {}endcmap CMapName currentdict /CMap defineresource pop end end\n", cmap).into_bytes()));
        let to_unicode = doc.add_object(Stream::new(Dictionary::new(), b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
            1 begincodespacerange <0000> <ffff> endcodespacerange\n\
            5 beginbfchar <0041> <0041> <0105> <0042> <01f9> <0058> <8140> <0043> <a1> <ff61> endbfchar\nendcmap\n".to_vec()));
        let dict = doc.get_object_mut(font).unwrap().as_dict_mut().unwrap();
        dict.set("Encoding", encoding);
        dict.set("ToUnicode", to_unicode);
        font
    }

    const TWO_BYTES: &str = "1 begincodespacerange <0000> <ffff> endcodespacerange\n";

    // FORK P17: the /W of the fonts below, CID 0 250, 65 600, 505 700.
    fn own_w() -> Vec<Object> {
        vec![0.into(), vec![Object::from(250)].into(), 65.into(), vec![Object::from(600)].into(), 505.into(), vec![Object::from(700)].into()]
    }

    // FORK P17: what font `id` of `doc` reads `bytes` as: each code's text
    // and width, or the build's panic.
    fn read_in(doc: &Document, id: ObjectId, bytes: &[u8]) -> Result<Vec<(String, f64)>, Option<String>> {
        catch_unwind(AssertUnwindSafe(|| {
            let font = PdfCIDFont::new(doc, doc.get_dictionary(id).unwrap());
            let font: &dyn PdfFont = &font;
            font.char_codes(bytes).map(|(c, _)| (font.decode_char(c), font.get_width(c))).collect::<Vec<_>>()
        })).map_err(|e| e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())))
    }

    // FORK P17: font `cmap` with `own_w`, reading `bytes`.
    fn own_read(cmap: &str, bytes: &[u8]) -> Result<Vec<(String, f64)>, Option<String>> {
        let mut doc = Document::with_version("1.5");
        let id = own_cmap_type0(&mut doc, cmap, own_w());
        read_in(&doc, id, bytes)
    }

    // FORK P17: the page that draws `content` in font `cmap` with `own_w`.
    fn own_page(cmap: &str, content: &[u8]) -> Option<String> {
        let doc = document(|doc| vec![(content.to_vec(), f1(own_cmap_type0(doc, cmap, own_w())))]);
        let text = page(&doc, &mut FontCache::new(&doc), 1, 2_000_000);
        text
    }

    fn letters(of: &[(&str, f64)]) -> Result<Vec<(String, f64)>, Option<String>> {
        Ok(of.iter().map(|&(s, w)| (s.to_string(), w)).collect())
    }

    // FORK P17, (a): a font whose CMap gives two cid ranges in one block
    // was lost with every page that set it, the block read a value short
    // at each range; its codes now read.
    #[test]
    fn a_cmap_of_two_ranges_in_a_block_reads() {
        let cmap = format!("{}2 begincidrange <0000> <00ff> 0 <0100> <01ff> 500 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x00\x41\x01\x05"), letters(&[("A", 600.), ("B", 700.)]));
        assert_eq!(own_page(&cmap, b"BT /F1 10 Tf 72 720 Td <00410105> Tj ET").as_deref(), Some("AB"));
    }

    // FORK P17, (b): a code in a cid range is the range's first CID and on,
    // first + (code - lo); it was code + first, right only for a range from
    // code 0. 0x0041 in <0040> <0041> 64 is CID 65 at 600, 0x0105 in
    // <0104> <0106> 504 CID 505 at 700, each range its own block.
    #[test]
    fn a_code_in_a_cid_range_is_its_first_cid_and_on() {
        let cmap = format!("{}1 begincidrange <0040> <0041> 64 endcidrange\n1 begincidrange <0104> <0106> 504 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x00\x41\x01\x05"), letters(&[("A", 600.), ("B", 700.)]));
    }

    // FORK P17, (c): a code space of two-byte codes reads two bytes a code;
    // it read one, so that 0x0041 0x0105 were four codes, three of them no
    // letter's.
    #[test]
    fn a_two_byte_code_space_reads_two_bytes_a_code() {
        let cmap = format!("{}1 begincidrange <0000> <ffff> 0 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x00\x41\x01\x05").map(|r| r.len()), Ok(2));
        assert_eq!(own_page(&cmap, b"BT /F1 10 Tf 72 720 Td <00410105> Tj ET").as_deref(), Some("AB"));
    }

    // FORK P17, (d): a code's text is its code's by /ToUnicode, which maps
    // codes, not its CID's: 0x0105, CID 505, is B, not the X the map gives
    // the code 505.
    #[test]
    fn a_codes_text_is_by_its_code_not_its_cid() {
        let cmap = format!("{}1 begincidrange <0100> <01ff> 500 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x01\x05"), letters(&[("B", 700.)]));
    }

    // FORK P17: a code no cid range maps is CID 0, the format's, its text
    // still its code's; it ended its string, the rest of it lost.
    #[test]
    fn a_code_no_cid_range_maps_is_cid_0() {
        let cmap = format!("{}1 begincidrange <0100> <01ff> 500 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x00\x41\x01\x05"), letters(&[("A", 250.), ("B", 700.)]));
    }

    // FORK P17: a range whose last code is before its first maps none of
    // them, and the font reads on.
    #[test]
    fn a_cid_range_whose_end_is_before_its_start_maps_no_code() {
        let cmap = format!("{}2 begincidrange <0105> <0100> 500 <0000> <00ff> 0 endcidrange\n", TWO_BYTES);
        assert_eq!(own_read(&cmap, b"\x00\x41\x01\x05"), letters(&[("A", 600.), ("B", 250.)]));
    }

    // FORK P17: a code whose CID, first + (code - lo), would pass a u32 is
    // refused by its range, and so CID 0, as a code no range maps: not
    // saturated, which would give every such code one CID no glyph has, nor
    // wrapped, which gave them CIDs from 0 again. The codes before it keep
    // their CIDs.
    #[test]
    fn a_cid_past_a_u32_is_refused() {
        let cmap = format!("{}1 begincidrange <0100> <01ff> 4294967295 endcidrange\n", TWO_BYTES);
        let mut doc = Document::with_version("1.5");
        let w = vec![4294967295i64.into(), vec![Object::from(321)].into(), 0.into(), vec![Object::from(250)].into()];
        let id = own_cmap_type0(&mut doc, &cmap, w);
        assert_eq!(read_in(&doc, id, b"\x01\x00\x01\x05"), letters(&[("", 321.), ("B", 250.)]));
    }

    // FORK P17: a font whose code space holds no code, its ranges of no
    // bytes or past four, reads no text, and its page is read.
    #[test]
    fn a_code_space_that_holds_no_code_reads_no_text() {
        let cmap = "2 begincodespacerange <> <> <0000000000> <ffffffffff> endcodespacerange\n1 begincidrange <0000> <ffff> 0 endcidrange\n";
        assert_eq!(own_read(cmap, b"\x00\x41\x01\x05"), Ok(vec![]));
        assert_eq!(own_page(cmap, b"BT /F1 10 Tf 72 720 Td <00410105> Tj ET").as_deref(), Some(""));
    }

    // FORK P17: a code no code space range holds ends its string, as it did:
    // the format's substitute, by a partial match of its bytes, is not
    // read. The next string reads.
    #[test]
    fn a_code_no_code_space_range_holds_ends_its_string() {
        let cmap = "1 begincodespacerange <8140> <9ffc> endcodespacerange\n1 begincidrange <8140> <9ffc> 0 endcidrange\n";
        assert_eq!(own_read(cmap, b"\x81\x40\x41\x81\x40"), letters(&[("C", 250.)]));
        assert_eq!(own_page(cmap, b"BT /F1 10 Tf 72 720 Td <8140> Tj <41> Tj <8140> Tj ET").as_deref(), Some("CC"));
    }

    // FORK P17: a block cut short, or empty, keeps what it has, where the
    // font was lost.
    #[test]
    fn a_cmap_whose_block_is_cut_short_reads_what_it_has() {
        let cmap = format!("{}0 begincidrange endcidrange\n3 begincidrange <0000> <00ff> 0 <0100> <01ff> 500 endcidrange\n", TWO_BYTES);
        assert_eq!(own_page(&cmap, b"BT /F1 10 Tf 72 720 Td <00410105> Tj ET").as_deref(), Some("AB"));
    }

    // FORK P17: code space ranges of two widths, as a CMap shaped like
    // Shift-JIS has, each code read at the width of the range that holds
    // it, by the format's rule: a byte, then two, each byte in its place's
    // bounds. 0x81ff is in no range, byte by byte, and ends its string.
    #[test]
    fn code_space_ranges_of_two_widths_each_read_their_own() {
        let cmap = "3 begincodespacerange <00> <80> <8140> <9ffc> <a0> <df> endcodespacerange\n\
                    3 begincidrange <20> <7e> 1 <8140> <817e> 633 <a1> <df> 327 endcidrange\n";
        let mut doc = Document::with_version("1.5");
        let w = vec![34.into(), vec![Object::from(500)].into(), 633.into(), vec![Object::from(1000)].into(), 327.into(), vec![Object::from(400)].into()];
        let id = own_cmap_type0(&mut doc, cmap, w);
        assert_eq!(read_in(&doc, id, b"\x41\x81\x40\xa1\x41"), letters(&[("A", 500.), ("C", 1000.), ("\u{ff61}", 400.), ("A", 500.)]));
        assert_eq!(read_in(&doc, id, b"\x41\x81\xff\x41"), letters(&[("A", 500.)]));
    }

    // FORK P17: the scans charged as P14 charges them, now that the cid
    // ranges' is made for a width: a page of characters in a font of many
    // code space ranges is charged a part for each, four times, and one
    // for each cid range, the same however wide the ranges.
    #[test]
    fn a_page_is_charged_for_the_ranges_of_both_kinds_its_characters_scan() {
        const CHARS: u64 = 4096;
        let spaces = |n: usize| format!("{} begincodespacerange {}<0000> <ffff> endcodespacerange\n", n, "<00000000> <00000000> ".repeat(n - 1));
        let doc = document(|doc| [
            format!("{}1 begincidrange <0041> <0041> 65 endcidrange\n", spaces(1)),
            format!("{}1 begincidrange <0041> <0041> 65 endcidrange\n", spaces(1000)),
            format!("{}1 begincidrange <0000> <ffff> 0 endcidrange\n", spaces(1)),
        ].iter().map(|cmap| {
            let content = [&b"BT /F1 12 Tf 72 720 Td <"[..], &b"0041".repeat(CHARS as usize), b"> Tj ET"].concat();
            (content, f1(own_cmap_type0(doc, cmap, own_w())))
        }).collect());
        let mut fonts = FontCache::new(&doc);
        for n in 1..=3 {
            assert_eq!(page(&doc, &mut fonts, n, u64::MAX).map(|t| t.len()), Some(CHARS as usize));
        }
        let (one, many, wide) = (charged(&doc, &mut fonts, 1), charged(&doc, &mut fonts, 2), charged(&doc, &mut fonts, 3));
        // Each character's scan, and the one that finds the string's end.
        assert!((many - one).abs_diff((CHARS + 1) * 4 * 999 / 1024) <= 2, "{} {}", one, many);
        assert!(wide.abs_diff(one) <= 1, "{} {}", one, wide);
    }

    // FORK P18: the range form of a /W, `c_first c_last w`, was read with
    // all three from the first's place, a range from a CID to itself, end
    // excluded, and gave no CID its width: each fell back to the /DW.
    #[test]
    fn a_w_arrays_range_form_gives_each_cid_of_the_range_its_width() {
        let mut doc = Document::with_version("1.5");
        let w = vec![1.into(), 3.into(), 500.into(), 10.into(), vec![Object::from(600)].into(), 20.into(), 20.into(), Object::Real(250.5)];
        let id = identity_type0(&mut doc, w);
        let font = PdfCIDFont::new(&doc, doc.get_dictionary(id).unwrap());
        let widths: Vec<f64> = [0, 1, 2, 3, 4, 10, 19, 20, 21].iter().map(|&cid| font.get_width(cid)).collect();
        assert_eq!(widths, [1000., 500., 500., 500., 1000., 600., 1000., 250.5, 1000.]);
    }

    // FORK P18: and so its text. Two words of two letters in a font whose
    // /W gives each letter 500 in the range form, the second word set by
    // its own Td 4 points past where the first ends: with each letter
    // taken at the /DW's 1000 the first word seemed to end past where the
    // second begins, and the two read as one.
    #[test]
    fn words_set_apart_in_a_font_of_range_form_widths_read_apart() {
        let doc = document(|doc| {
            let font = identity_type0(doc, vec![1.into(), 4.into(), 500.into()]);
            vec![(b"BT /F1 10 Tf 72 720 Td <00010002> Tj 14 0 Td <00030004> Tj ET".to_vec(), f1(font))]
        });
        assert_eq!(page(&doc, &mut FontCache::new(&doc), 1, 2_000_000).as_deref(), Some("ab cd"));
    }

    // FORK P18: a range fills an entry for each CID in it from three of the
    // file's items, so it is charged as a bfrange's code is (P9), a unit
    // for each CID, before any is filled: a range of 60,000 costs about
    // 60,000. Its CIDs are those a CID can be, 0 to 65,535, so that a range
    // to 4,294,967,295, or from i64::MIN to i64::MAX, fills and costs
    // 65,536 and its page reads, where it would have asked for four
    // thousand million units and ended its page at the budget. A range
    // whose end is before its start fills nothing and costs nothing, and
    // the range's end is the last CID in it.
    #[test]
    fn a_w_arrays_range_form_is_charged_for_each_cid_before_it_is_filled() {
        let draw = b"BT /F1 10 Tf 72 720 Td <0001> Tj ET".to_vec();
        let doc = document(|doc| vec![
            vec![1.into(), vec![Object::from(500)].into()],
            vec![1.into(), 60_000.into(), 500.into()],
            vec![5.into(), 1.into(), 500.into()],
            vec![0.into(), 4_294_967_295i64.into(), 500.into()],
            vec![i64::MIN.into(), i64::MAX.into(), 500.into()],
        ].into_iter().map(|w| (draw.clone(), f1(identity_type0(doc, w)))).collect());
        let charges: Vec<u64> = (1..=5).map(|n| charged(&doc, &mut FontCache::new(&doc), n)).collect();
        let one = charges[0];
        assert!((charges[1] - one).abs_diff(60_000) <= 2, "{:?}", charges);
        assert!(charges[2].abs_diff(one) <= 2, "{:?}", charges);
        assert!((charges[3] - one).abs_diff(65_536) <= 2 && (charges[4] - one).abs_diff(65_536) <= 2, "{:?}", charges);
        for n in [4, 5] {
            assert_eq!(page(&doc, &mut FontCache::new(&doc), n, 2_000_000).as_deref(), Some("a"));
        }
        let mut doc = Document::with_version("1.5");
        let id = identity_type0(&mut doc, vec![1.into(), 4_294_967_295i64.into(), 500.into()]);
        let font = PdfCIDFont::new(&doc, doc.get_dictionary(id).unwrap());
        assert_eq!((font.widths.len(), font.widths.get(&1), font.widths.get(&65_535), font.widths.get(&65_536)), (65_535, Some(&500.), Some(&500.), None));
    }
}
