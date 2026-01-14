use std::fs;
use lexer_project::lexer_regex::Lexer;
use lexer_project::parser_regex::Parser;
use lexer_project::ir_gen::IRGenerator; 
use lexer_project::Decl;

fn main() {
    let filename = "input.ir";

    let src = fs::read_to_string(filename)
        .expect(&format!("Failed to read file '{}'", filename));

    let lexer = Lexer::new();
    let tokens = lexer.tokenize(&src);
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_program().expect("parse failed");

    let mut irgen = IRGenerator::new();
    let funcs = irgen.generate(&ast);

    for func in funcs {
        println!("Function: {}", func.name);
        for inst in func.instrs {
            print!("{}", inst); 
        }
        println!();
    }

    if !irgen.errors.is_empty() {
        println!("IR errors: {:?}", irgen.errors);
    }
}
