// lexer module
pub mod lexer_regex;

// parser module
pub mod parser_regex;
pub use parser_regex::{Parser, write_bnf_file, run_and_print, FnDecl, VarDecl, Param, Stmt, Expr, TypeTok, Decl};

// scope analyzer module
pub mod scope_analyzer;
pub use scope_analyzer::ScopeAnalyzer;

// type checker module
pub mod type_check;
pub use type_check::{TypeChecker, TypeChkError};

// ir module
pub mod ir_gen;
pub use ir_gen::{IRGenerator, FunctionIR, Instr, Operand, IRGenError};
