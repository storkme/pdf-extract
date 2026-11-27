## pdf-extract

## This fork

The `wfb` branch is upstream 0.12.1 with a few small changes, most of them
for reading files from strangers: a file built to crash the reader, or to
keep it running without end, should cost a page or a file and not the
process. `master` is upstream's, untouched.

| change | what it is for |
|---|---|
| `Do` draws only form XObjects | an image's pixel data was parsed as page content: a lost page, or text no viewer shows (upstream issue 153; the image half of upstream pull request 161) |
| `Do` nests forms at most 32 deep | a form that draws itself overflowed the stack and aborted the process |
| `get_inherited` climbs at most 64 parents | a looping `/Parent` chain never ended |
| `output_doc_page_id` | one page by its object id, so a caller that reads page by page walks the page tree once |
| a `/ToUnicode` CMap that cannot be parsed is no map | one malformed CMap panicked every page that used the font |
| lopdf 0.47 | an object stream whose `/Length` points into itself overflowed the stack at load |
| the `postscript` dependency dropped | it was declared and never used, so every build compiled a crate nothing calls |
| the `'` and `"` text operators | a line drawn with either was missing from its page's text, as in files from Ghostscript's PDF writer (upstream pull request 168, carried as its author wrote it) |
| `output_doc_page_id` takes a budget on the page's work | a form drawn twice at each level below the bound on nesting, or a stream decoded again at each use, kept one page running far longer than any caller waits; past the budget, one unit an operator and one for each 64 bytes of a stream decoded, the page panics, and a caller that catches it loses that page alone |
| the CMap and Type1 parsers carried here, their nesting bounded | a font's `/ToUnicode` map, a Type0 font's `/Encoding` or a Type1 font's program nested a few thousand deep overflowed the stack and aborted the process; adobe-cmap-parser and type1-encoding-parser are now modules of this crate, where each level of nesting is counted, and past 64 the parse fails as at bytes it cannot read |
| work the page's budget did not count, counted | a page could run for as long as a caller waits and charge next to nothing: a missing width sorted the whole width map at each character shown, characters cost nothing, a font's CMap or Type1 program was charged as the bytes of its stream decoded, a thirtieth of what parsing it costs and less where it nests, and each `q` copied the colour space's whole profile; each loop a file sizes is now charged at about the budget's price, about a microsecond a unit, or made constant |
| `output_doc_page_id` takes a `FontCache`, the document's fonts, built once | every font a page sets was built again on each page, its `/ToUnicode` map parsed again, so that a book of 300 pages in six fonts, each with a map of 40 KB, took over 20 seconds; a font the resources name by its object id is now built at the first page that sets it and kept in the cache, which the caller makes for the document and hands to each page's call, a later page charged a unit for it, and what the cache keeps is bounded at about 128 MiB of its fonts' tables. A page keeps its own fonts by their dictionaries, not by their names, which are each resource dictionary's own: a form's `/F1` was read by its page's |
| a font a form's resources lack is looked up in what drew the form | since the change above, a form's font was looked up in the form's own resources alone, and a form whose resources lack a font its content sets, as some producers write them, lost its whole page, which read before; the name is now looked up outward, through the resources of each form that drew it and then the page's, the nearest that holds it taken, as viewers do, a unit for each dictionary looked in past the form's own, and a form whose own resources hold the name still reads by its own font. Found nowhere, the page is lost as before |
| a Type1 font's program is parsed, and charged, up to its `eexec` | the budget charged half a unit for each byte of a font's program handed to the Type1 parser, the price set on a Unicode map, whose bytes are all read; but a program's cleartext part ends at `currentfile eexec`, the encrypted part after it is most of an embedded font's bytes, and the parser stopped at the first of them it could not read, so a page of ten fonts of 450 KB was charged 2.3 million units for some 20 ms of work and lost; the program handed to the grammar now ends at its first `eexec` token, outside a comment or a string, and only that is charged. What follows `eexec` is encrypted in the format and was never the font's encoding to this parser, and it is no longer read. A long comment in the cleartext part is still charged as if parsed, at some seventy times its cost |

Each commit's message says what input caused what fault. The changes are
under the same terms as upstream's code (MIT, as its `Cargo.toml` says),
and any of them may be taken upstream.

[![Build Status](https://github.com/jrmuizel/pdf-extract/actions/workflows/rust.yml/badge.svg)](https://github.com/jrmuizel/pdf-extract/actions)
[![crates.io](https://img.shields.io/crates/v/pdf-extract.svg)](https://crates.io/crates/pdf-extract)
[![Documentation](https://docs.rs/pdf-extract/badge.svg)](https://docs.rs/pdf-extract)

A rust library to extract content from PDF files.

```rust
let bytes = std::fs::read("tests/docs/simple.pdf").unwrap();
let out = pdf_extract::extract_text_from_mem(&bytes).unwrap();
assert!(out.contains("This is a small demonstration"));
```

## See also

- https://github.com/elacin/PDFExtract/
- https://github.com/euske/pdfminer / https://github.com/pdfminer/pdfminer.six
- https://gitlab.com/crossref/pdfextract
- https://github.com/VikParuchuri/marker
- https://github.com/kermitt2/pdfalto used by [grobid](https://github.com/kermitt2/grobid/)
- https://github.com/opendatalab/MinerU (uses PyMuPDF and pdfminer.six)

### Not PDF specific
- https://github.com/Layout-Parser/layout-parser
