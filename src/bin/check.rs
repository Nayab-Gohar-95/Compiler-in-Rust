use std::fs;
use lexer_project::lexer_regex::Lexer;
use lexer_project::parser_regex::Parser;
use lexer_project::scope_analyzer::ScopeAnalyzer;
use lexer_project::TypeChecker;

fn main() {
    let src = fs::read_to_string("input.check")
        .expect("Failed to read input file");

    let lexer = Lexer::new();
    let tokens = lexer.tokenize(&src);
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_program().expect("parse error");

    let mut sa = ScopeAnalyzer::new();
    sa.analyze(&ast);

    let mut tc = TypeChecker::new(&mut sa);
    let has_errors = tc.check_program(&ast);

    if has_errors {
        println!("Type check errors:");
        for e in tc.errors {
            println!("{:?}", e);
        }
    } else {
        println!("No type errors");
    }
}
