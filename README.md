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
| `output_doc_page_id` takes a `FontCache`, the document's fonts, built once | every font a page sets was built again on each page, its `/ToUnicode` map parsed again, so that a book of 300 pages in six fonts, each with a map of 40 KB, took over 20 seconds; a font the resources name by its object id is now built at the first page that sets it and kept in the cache, which the caller makes for the document and hands to each page's call, a later page charged a unit for it, and what the cache keeps is bounded at about 128 MiB of its fonts' tables. A font was built once for the file only while its fonts fitted the bound: one that alone passed it was not kept, and one that would take the cache past it emptied the cache, so that fonts past the bound, set on every page, were built again on every page, each page inside its budget, and a book of 100 KB ran past a caller's time again (until the change below on the cache's bound). A page keeps its own fonts by their dictionaries, not by their names, which are each resource dictionary's own: a form's `/F1` was read by its page's |
| a font a form's resources lack is looked up in what drew the form | since the change above, a form's font was looked up in the form's own resources alone, and a form whose resources lack a font its content sets, as some producers write them, lost its whole page, which read before; the name is now looked up outward, through the resources of each form that drew it and then the page's, the nearest that holds it taken, as viewers do, a unit for each dictionary looked in past the form's own, and a form whose own resources hold the name still reads by its own font. Found nowhere, the page is lost as before |
| a Type1 font's program is parsed, and charged, up to its `eexec` | the budget charged half a unit for each byte of a font's program handed to the Type1 parser, the price set on a Unicode map, whose bytes are all read; but a program's cleartext part ends at `currentfile eexec`, the encrypted part after it is most of an embedded font's bytes, and the parser stopped at the first of them it could not read, so a page of ten fonts of 450 KB was charged 2.3 million units for some 20 ms of work and lost; the program handed to the grammar now ends at its first `eexec` token, outside a comment or a string, and only that is charged. What follows `eexec` is encrypted in the format and was never the font's encoding to this parser, and it is no longer read. A long comment in the cleartext part is still charged as if parsed, at some seventy times its cost |
| the font cache keeps a font past its bound, and builds again a font it put out only within an allowance for the file | a book of 300 pages, 100 KB of file, whose every page set one font of 1,400,000 codes in one bfrange, or two fonts of 700,000, built them again on every page, the cache never keeping the one and emptied by each of the two, each page inside its budget, and ran past a caller's time; every font built is now kept, one past the bound alone, the cache emptied of the others first, and a font the cache put out is built again only out of an allowance for the file, 128 MiB of fonts' weights, past which a page that sets one is lost at once, as a page past its budget is, nothing built. Two costs of this: a font that alone passes the bound and is put out by another can never be built again, its weight past the allowance, so a file whose pages each set it and any other font loses every page after the first; and the most memory the fonts hold is now one font past the bound, kept, and one being built, where it was 128 MiB and one being built. The first book now reads in about the time of one font's build; the second reads its first page and loses the rest, in about the time of three builds. Not changed: a file whose pages each have a font object of their own with a large map, or each draw in a font written inline, or each spend their budget another way, still runs as long as its pages' budgets let it, past a caller's time |
| a Type0 font's scans of its CMap's ranges charged in full | each character's scan of a Type0 font's ranges was charged a unit for each 1,024 ranges, rounded down, so a scan of up to 1,023 cost nothing, and a page of 7 million characters in a font of 1,019 ranges read in about 3 seconds where the budget's price is under one; what each character's scan falls short of a unit is now carried to the next, so a page is charged a unit for each 1,024 ranges its characters scan. An ordinary font of a range or two now costs a unit for every two hundred characters or so, which takes a made-up page of 7 million characters, 98% of its budget before, past it. The same rounding charged a Type0 font's `/W` a unit for each 16 widths of each inner array, so that arrays of 15 cost nothing beside their places in the outer array, up to 120 widths a unit; what each falls short is carried too, and widths cost a unit for 16 however they are split |
| `last_page_work`, what a page spent of its budget | a caller that keeps a budget for a whole file beside each page's had no way to know what a page spent; `last_page_work()` gives the units the page last read on the thread by `output_doc_page_id` spent, the budget less what was left when the call returned or its panic unwound, all of it for a page that ended at its budget, and 0 on a thread that has read no page. A reader on the thread, not a value returned, as a page that panics returns nothing, and no existing signature changes |
| a font whose build panicked is not built again | a font named by its object id whose build panicked at its end, after its map was built (an `assert_eq!` on `/Widths`, an `expect` on `/FontDescriptor`), was never kept and so never counted by the allowance above: every page that set it built it again, each page inside its budget, and a file of 3 KB and 17 pages ran past a caller's time; the cache now remembers such a font, its panic caught, recorded and resumed so that it reaches the caller as before, and a later page that sets it is lost at once, as it would be after the same work. A build the page's budget cut short is not remembered, as a later page with its budget whole may finish it: those tries are bounded by each page's budget and by the file's that the caller keeps (`last_page_work`). Not changed: a font written inline in a resource dictionary that every page shares, with no object id, is built on each page that sets it |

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
