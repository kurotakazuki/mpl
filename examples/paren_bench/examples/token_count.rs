fn main() {
    use paren_bench::{bub_input, mpl_fast_gen};

    for n in [1, 4, 16, 64, 256] {
        let input = bub_input(n);
        let parser = mpl_fast_gen::BubFastParser;
        let tokens = parser.fast_parse(input.as_bytes()).expect("parse failure");
        println!(
            "bub_input({}): {} input bytes -> {} tokens ({:.1} per byte)",
            n,
            input.len(),
            tokens.len(),
            tokens.len() as f64 / input.len() as f64,
        );
    }

    let p_inputs = [
        ("nested-128", "(".repeat(128) + &")".repeat(128)),
        ("nested-1024", "(".repeat(1024) + &")".repeat(1024)),
        ("flat-1024", "()".repeat(1024)),
    ];
    let parser = mpl_fast_gen::ParenFastParser;
    for (label, input) in p_inputs {
        let tokens = parser.fast_parse(input.as_bytes()).expect("parse failure");
        println!(
            "{}: {} input bytes -> {} tokens ({:.1} per byte)",
            label,
            input.len(),
            tokens.len(),
            tokens.len() as f64 / input.len() as f64,
        );
    }
}
