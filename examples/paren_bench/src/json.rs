//! JSON parsers across mpl, pest, peg, and serde_json for fair benchmarking.
//!
//! The mpl, pest, and peg grammars are intentionally a pragmatic subset:
//! integers only (no exponents / negatives / floats), ASCII strings with
//! short escapes (no `\\u`), standard objects/arrays/literals. This
//! matches what most micro-benchmarks measure and lets us compare
//! across libraries without grammar-level differences skewing results.
//!
//! `serde_json` is the de-facto reference parser; we always include it
//! as the gold standard for "what a hand-tuned production parser does".

// ---------- pest ----------
pub mod pest_json {
    use pest::Parser;
    use pest_derive::Parser;

    #[derive(Parser)]
    #[grammar = "../grammars/json.pest"]
    pub struct JsonPestParser;

    pub fn parse(input: &str) -> bool {
        JsonPestParser::parse(Rule::json, input).is_ok()
    }
}

// ---------- peg ----------
pub mod peg_json {
    peg::parser! {
        pub grammar json_grammar() for str {
            pub rule entry() = ws() value() ws() ![_]

            rule value() =
                object()
              / array()
              / string()
              / number()
              / "true"
              / "false"
              / "null"

            rule object() = "{" ws() (pair() ** comma()) ws() "}"
            rule pair()   = string() ws() ":" ws() value()
            rule array()  = "[" ws() (value() ** comma()) ws() "]"
            rule comma()  = ws() "," ws()

            rule string() = "\"" string_char()* "\""
            rule string_char()
                = "\\" ['"' | '\\' | '/' | 'n' | 't' | 'r' | 'b' | 'f']
                / [^'"' | '\\']

            rule number() = ['0'..='9']+
            rule ws() = quiet!{ ([' ' | '\t' | '\n' | '\r'])* }
        }
    }

    pub fn parse(input: &str) -> bool {
        json_grammar::entry(input).is_ok()
    }
}

// ---------- serde_json reference ----------
pub mod serde_json_ref {
    pub fn parse(input: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(input).is_ok()
    }
}

// ---------- synthetic JSON corpus ----------
//
// Three shape families, each parameterised by `n`, mirroring the
// structures of the canonical serde-rs/json-benchmark corpora:
//
// * `synthetic(n)`     — uniform records (flat-records-array shape)
// * `canada_like(n)`   — deeply nested arrays of integer pairs
//                        (proxy for `canada.json`'s coordinate lists)
// * `twitter_like(n)`  — mixed-string array of objects with embedded
//                        whitespace and escaped quotes
//                        (proxy for `twitter.json`)
// * `citm_like(n)`     — integer-keyed map of event records with
//                        nested arrays
//                        (proxy for `citm_catalog.json`)
//
// The generators are deterministic so benchmark numbers are
// reproducible; each `n` produces a document whose size grows roughly
// linearly with `n`.

/// Uniform record-array document. Size scales as ~64 bytes per record.
pub fn synthetic(n: usize) -> String {
    let mut s = String::with_capacity(n * 64);
    s.push_str("{\"records\":[");
    for i in 0..n {
        if i > 0 {
            s.push(',');
        }
        let active = if i & 1 == 0 { "true" } else { "false" };
        let role = match i % 3 {
            0 => "admin",
            1 => "user",
            _ => "guest",
        };
        s.push_str(&format!(
            "{{\"id\":{i},\"name\":\"item_{i}\",\"role\":\"{role}\",\"active\":{active},\"score\":{},\"tags\":[\"x\",\"y\",\"z\"]}}",
            i * 7
        ));
    }
    s.push_str("]}");
    s
}

/// `canada.json`-style: deeply nested integer-pair arrays. Whitespace
/// (newlines, indentation) included to exercise the WS rule.
pub fn canada_like(n: usize) -> String {
    let mut s = String::with_capacity(n * 32);
    s.push_str("{\n  \"type\": \"FeatureCollection\",\n  \"coords\": [\n");
    for i in 0..n {
        if i > 0 {
            s.push_str(",\n");
        }
        s.push_str(&format!("    [{}, {}]", i * 13, i * 17));
    }
    s.push_str("\n  ]\n}");
    s
}

/// `twitter.json`-style: array of objects with strings that include
/// escaped quotes and JSON-spec whitespace between tokens.
pub fn twitter_like(n: usize) -> String {
    let mut s = String::with_capacity(n * 96);
    s.push_str("{\n  \"statuses\":[\n");
    for i in 0..n {
        if i > 0 {
            s.push_str(",\n");
        }
        s.push_str(&format!(
            "    {{\n      \"id\": {i},\n      \"text\": \"hello \\\"world\\\" #{i}\",\n      \"user\": {{\"name\": \"user_{i}\", \"verified\": {}}}\n    }}",
            if i % 5 == 0 { "true" } else { "false" }
        ));
    }
    s.push_str("\n  ]\n}");
    s
}

/// `citm_catalog.json`-style: object keyed by integer-stringified ids,
/// each pointing at a small event record.
pub fn citm_like(n: usize) -> String {
    let mut s = String::with_capacity(n * 80);
    s.push_str("{\"events\":{");
    for i in 0..n {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "\"{}\":{{\"id\":{i},\"name\":\"Event_{i}\",\"prices\":[{},{},{}]}}",
            100_000 + i,
            10 + (i % 30),
            20 + (i % 50),
            50 + (i % 100)
        ));
    }
    s.push_str("}}");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_inputs() -> Vec<&'static str> {
        vec![
            "1",
            "true",
            "null",
            "[]",
            "{}",
            "[1, 2, 3]",
            "{\"a\": 1}",
            "{\"a\": [1, 2], \"b\": {\"c\": null}}",
            "\"hello\"",
            "\"he said \\\"hi\\\"\"",
            // Inter-token whitespace beyond ASCII space.
            "{\n  \"a\": 1,\n  \"b\": [2,\t3]\n}",
        ]
    }

    fn small_invalid() -> Vec<&'static str> {
        vec!["", "{", "[1,]", "\"unterminated", "tru"]
    }

    #[test]
    fn all_json_parsers_agree_on_valid() {
        for s in small_inputs() {
            assert!(serde_json_ref::parse(s), "serde_json should accept {s:?}");
            assert!(pest_json::parse(s), "pest should accept {s:?}");
            assert!(peg_json::parse(s), "peg should accept {s:?}");
            assert!(
                crate::mpl_fast_gen::JsonFastParser.fast_recognize_only(s.as_bytes()),
                "mpl-fast should accept {s:?}"
            );
        }
    }

    #[test]
    fn all_json_parsers_agree_on_invalid() {
        for s in small_invalid() {
            assert!(!pest_json::parse(s), "pest should reject {s:?}");
            assert!(!peg_json::parse(s), "peg should reject {s:?}");
            assert!(
                !crate::mpl_fast_gen::JsonFastParser.fast_recognize_only(s.as_bytes()),
                "mpl-fast should reject {s:?}"
            );
        }
    }

    #[test]
    fn synthetic_inputs_parse() {
        for n in [4, 16, 64] {
            let s = synthetic(n);
            assert!(serde_json_ref::parse(&s));
            assert!(pest_json::parse(&s));
            assert!(peg_json::parse(&s));
            assert!(
                crate::mpl_fast_gen::JsonFastParser.fast_recognize_only(s.as_bytes()),
                "mpl-fast should accept synthetic({n})"
            );
        }
    }

    #[test]
    fn corpus_shapes_parse() {
        // canada-like: deep nested arrays + JSON-spec whitespace
        // twitter-like: escaped quotes inside strings
        // citm-like: integer-keyed maps
        for n in [4, 16, 64] {
            for (name, s) in [
                ("canada", canada_like(n)),
                ("twitter", twitter_like(n)),
                ("citm", citm_like(n)),
            ] {
                assert!(serde_json_ref::parse(&s), "{name}({n}) serde");
                assert!(peg_json::parse(&s), "{name}({n}) peg");
                assert!(pest_json::parse(&s), "{name}({n}) pest");
                assert!(
                    crate::mpl_fast_gen::JsonFastParser.fast_recognize_only(s.as_bytes()),
                    "{name}({n}) mpl-fast"
                );
            }
        }
    }
}
