use std::hint::black_box;
use std::time::Duration;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use paren_bench::{
    bub, bub_input, chumsky_paren, flat, json, lsum, mpl_fast_bub, mpl_fast_gen, mpl_fast_paren,
    mpl_packrat_parse, mpl_parse, mpl_rules, mpl_squirrel_parse, nested, nom_paren, peg_bub,
    peg_paren, pest_bub, pest_paren, winnow_paren, MplParenParser,
};

fn bench_bub(c: &mut Criterion) {
    let inputs: Vec<(&str, String)> = vec![
        ("bub-1", bub_input(1)),
        ("bub-4", bub_input(4)),
        ("bub-16", bub_input(16)),
        ("bub-64", bub_input(64)),
        ("bub-256", bub_input(256)),
    ];

    let mut group = c.benchmark_group("bub");

    for (label, input) in &inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(BenchmarkId::new("mpl", label), input, |b, input| {
            b.iter(|| {
                let _ = bub::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("mpl-packrat", label), input, |b, input| {
            b.iter(|| {
                let _ = bub::packrat_parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("mpl-fast", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_fast_bub::recognize(black_box(input.as_str()));
            });
        });

        // Recognition-only path: token writes elided. Apples-to-apples
        // with peg's `Result<(), _>` return.
        group.bench_with_input(
            BenchmarkId::new("mpl-fast-check", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = mpl_fast_bub::recognize_only(black_box(input.as_str()));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("mpl-fast-gen", label),
            input,
            |b, input| {
                let p = mpl_fast_gen::BubFastParser;
                b.iter(|| {
                    let _ = p.fast_recognize(black_box(input.as_bytes()));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("mpl-fast-gen-check", label),
            input,
            |b, input| {
                let p = mpl_fast_gen::BubFastParser;
                b.iter(|| {
                    let _ = p.fast_recognize_only(black_box(input.as_bytes()));
                });
            },
        );

        group.bench_with_input(BenchmarkId::new("pest", label), input, |b, input| {
            b.iter(|| {
                let _ = pest_bub::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("peg", label), input, |b, input| {
            b.iter(|| {
                let _ = peg_bub::parse(black_box(input.as_str()));
            });
        });
    }

    group.finish();
}

fn bench_paren(c: &mut Criterion) {
    let parser = MplParenParser;
    let rules = mpl_rules();

    // Log-scale sweep: power-of-4 input sizes verify O(n) recognition
    // and surface any hidden quadratic behavior at larger inputs.
    let inputs: Vec<(&str, String)> = vec![
        ("nested-16", nested(16)),
        ("nested-64", nested(64)),
        ("nested-256", nested(256)),
        ("nested-1024", nested(1024)),
        ("nested-4096", nested(4096)),
        ("flat-16", flat(16)),
        ("flat-64", flat(64)),
        ("flat-256", flat(256)),
        ("flat-1024", flat(1024)),
        ("flat-4096", flat(4096)),
    ];

    let mut group = c.benchmark_group("parens");

    for (label, input) in &inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(BenchmarkId::new("mpl", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_parse(&parser, &rules, black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("mpl-packrat", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_packrat_parse(&parser, &rules, black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("mpl-fast", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_fast_paren::recognize(black_box(input.as_str()));
            });
        });

        // Recognition-only: apples-to-apples with peg.
        group.bench_with_input(
            BenchmarkId::new("mpl-fast-check", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = mpl_fast_paren::recognize_only(black_box(input.as_str()));
                });
            },
        );

        group.bench_with_input(BenchmarkId::new("pest", label), input, |b, input| {
            b.iter(|| {
                let _ = pest_paren::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("peg", label), input, |b, input| {
            b.iter(|| {
                let _ = peg_paren::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("winnow", label), input, |b, input| {
            b.iter(|| {
                let _ = winnow_paren::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("nom", label), input, |b, input| {
            b.iter(|| {
                let _ = nom_paren::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("chumsky", label), input, |b, input| {
            b.iter(|| {
                let _ = chumsky_paren::parse(black_box(input.as_str()));
            });
        });
    }

    group.finish();
}

/// Use criterion's standard configuration (sample_size = 100,
/// warm_up = 3 s, measurement = 5 s). Locking it in here so CLI flags
/// can't accidentally produce noisy results.
///
/// To run the bench:
/// ```bash
/// RUSTFLAGS="-C target-cpu=native" cargo bench --package paren_bench
/// ```
fn config() -> Criterion {
    Criterion::default()
        .sample_size(100)
        .warm_up_time(Duration::from_secs(3))
        .measurement_time(Duration::from_secs(5))
}

/// Left-recursive grammar bench: exercises seed-growing convergence
/// across input sizes. Compared head-to-head against peg's
/// `#[cache_left_rec]` (van Rossum-style seed growing).
fn bench_lsum(c: &mut Criterion) {
    let inputs: Vec<(&str, String)> = vec![
        ("lsum-4", lsum::input_of(4)),
        ("lsum-16", lsum::input_of(16)),
        ("lsum-64", lsum::input_of(64)),
        ("lsum-256", lsum::input_of(256)),
        ("lsum-1024", lsum::input_of(1024)),
    ];

    let mut group = c.benchmark_group("lsum");

    for (label, input) in &inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("mpl-squirrel", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = lsum::squirrel_parse(black_box(input.as_str()));
                });
            },
        );

        // Recognition-only Squirrel: position-only memo, no AST clone.
        // Apples-to-apples with peg's `#[cache_left_rec]` returning ().
        group.bench_with_input(
            BenchmarkId::new("mpl-squirrel-recognize", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = lsum::squirrel_recognize(black_box(input.as_str()));
                });
            },
        );

        // Auto-generated FastParse+Squirrel: static codegen, no Rules
        // HashMap dispatch. Upper bound of what mpl-macro can do for LR
        // grammars without a hand-rolled parser.
        group.bench_with_input(
            BenchmarkId::new("mpl-fast-gen-recognize", label),
            input,
            |b, input| {
                let p = mpl_fast_gen::LSumFastParser;
                b.iter(|| {
                    let _ = p.fast_recognize_only(black_box(input.as_bytes()));
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("peg-cache-lr", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = lsum::peg_lsum::parse(black_box(input.as_str()));
                });
            },
        );
    }

    group.finish();
}

/// Squirrel overhead on a non-LR grammar (parens). Measures the cost of
/// seed-growing iteration on grammars that don't actually need it.
fn bench_squirrel_overhead(c: &mut Criterion) {
    let parser = MplParenParser;
    let rules = mpl_rules();

    let inputs: Vec<(&str, String)> =
        vec![("nested-128", nested(128)), ("nested-1024", nested(1024))];

    let mut group = c.benchmark_group("parens-non-lr-squirrel");

    for (label, input) in &inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(BenchmarkId::new("mpl-parse", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_parse(&parser, &rules, black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("mpl-packrat", label), input, |b, input| {
            b.iter(|| {
                let _ = mpl_packrat_parse(&parser, &rules, black_box(input.as_str()));
            });
        });

        group.bench_with_input(
            BenchmarkId::new("mpl-squirrel", label),
            input,
            |b, input| {
                b.iter(|| {
                    let _ = mpl_squirrel_parse(&parser, &rules, black_box(input.as_str()));
                });
            },
        );
    }

    group.finish();
}

/// JSON benchmark: synthetic JSON of varying record counts measured
/// against pest, peg, and `serde_json` (the de-facto reference). The
/// `canada`/`twitter`/`citm` shapes mirror the canonical
/// serde-rs/json-benchmark corpora (deep nested arrays / escaped
/// strings / integer-keyed maps respectively).
fn bench_json(c: &mut Criterion) {
    let inputs: Vec<(&str, String)> = vec![
        ("json-4", json::synthetic(4)),
        ("json-16", json::synthetic(16)),
        ("json-64", json::synthetic(64)),
        ("json-256", json::synthetic(256)),
        ("json-1024", json::synthetic(1024)),
        ("canada-256", json::canada_like(256)),
        ("canada-1024", json::canada_like(1024)),
        ("twitter-64", json::twitter_like(64)),
        ("twitter-256", json::twitter_like(256)),
        ("citm-256", json::citm_like(256)),
        ("citm-1024", json::citm_like(1024)),
    ];

    let mut group = c.benchmark_group("json");

    for (label, input) in &inputs {
        group.throughput(Throughput::Bytes(input.len() as u64));

        // Tier 1 — recognition only (CheckState, no tokens). Apples-to-
        // apples with peg's `Result<(), _>`-returning grammar.
        group.bench_with_input(
            BenchmarkId::new("mpl-fast-gen-recognize", label),
            input,
            |b, input| {
                let p = mpl_fast_gen::JsonFastParser;
                b.iter(|| {
                    let _ = p.fast_recognize_only(black_box(input.as_bytes()));
                });
            },
        );

        // Tier 2 — flat token buffer (`Vec<Token>`). Apples-to-apples
        // with pest's Pair queue (`Vec<QueueableToken>`).
        group.bench_with_input(
            BenchmarkId::new("mpl-fast-gen-tokens", label),
            input,
            |b, input| {
                let p = mpl_fast_gen::JsonFastParser;
                b.iter(|| {
                    let _ = p.fast_parse(black_box(input.as_bytes()));
                });
            },
        );

        group.bench_with_input(BenchmarkId::new("pest", label), input, |b, input| {
            b.iter(|| {
                let _ = json::pest_json::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("peg", label), input, |b, input| {
            b.iter(|| {
                let _ = json::peg_json::parse(black_box(input.as_str()));
            });
        });

        group.bench_with_input(BenchmarkId::new("serde_json", label), input, |b, input| {
            b.iter(|| {
                let _ = json::serde_json_ref::parse(black_box(input.as_str()));
            });
        });
    }

    group.finish();
}

criterion_group! {
    name = benches;
    config = config();
    targets = bench_paren, bench_bub, bench_lsum, bench_squirrel_overhead, bench_json
}
criterion_main!(benches);
