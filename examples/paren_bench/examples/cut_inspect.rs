fn main() {
    let needs = paren_bench::mpl_fast_gen::BubFastParser::fast_needs_memo();
    let names = [
        "BubFns","ZeroOrMoreBubFns","SpaceAndBubFn","BubFn","BubFn1","BubFn2","BubFn3","BubFn4",
        "SumAndSpace","OrOrExprAndSpace","OrOrExpr","OrOrExpr1","OrOr","AndAndExpr","AndAndExpr1","AndAnd",
        "ComparisonExpr","ComparisonExpr1","Comparison","Comparison1","Comparison2","Comparison3","Comparison4","Comparison5",
        "EqEq","Ne","Ge","Le","Gt","Lt","Sum","ZeroOrMorePlusOrMinusAndTerms","PlusOrMinusAndTerm",
        "Term","ZeroOrMoreStarOrSlashAndFactors","StarOrSlashAndFactor","Factor","Power","PowerAndFactor",
        "Atom","Atom1","Atom2","Atom3","Atom4","Atom5",
        "Variable","Variable1","Variable2","Variable3","Variable4","Variable5","Variable6","Variable7","Variable8","Variable9",
        "UppercaseX","UppercaseY","UppercaseZ","LowercaseX","LowercaseY","LowercaseZ","UppercaseN","LowercaseN","UppercaseF","UppercaseS",
        "Constant","Constant1","E","Pi",
        "Function","Function1","Function2","Function3","Function4","Sine","Cosine","Tangent","Ln","Lg",
        "ExprInParentheses","ExprAndClose",
        "IntegerLiteral","FloatLiteral","PointAndDecLiteral","DecLiteral","ZeroOrMoreDecDigits",
        "DecDigit","DecDigit1","DecDigit2","DecDigit3","DecDigit4","DecDigit5","DecDigit6","DecDigit7","DecDigit8",
        "PlusOrMinus","PlusOrMinus1","Plus","Minus","StarOrSlash","StarOrSlash1","Star","Slash","Space"
    ];
    println!("Rules: {}, NEEDS_MEMO len: {}", names.len(), needs.len());
    println!("Rules requiring memoisation:");
    for (i, &b) in needs.iter().enumerate() {
        if b {
            println!("  [{i:>3}] {}", names.get(i).unwrap_or(&"?"));
        }
    }
}
