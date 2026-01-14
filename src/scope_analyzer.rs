use std::collections::HashMap;
use crate::parser_regex::{Decl, FnDecl, Param, Stmt, TypeTok};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeError {
    UndeclaredVariableAccessed { name: String },
    UndefinedFunctionCalled { name: String },
    VariableRedefinition { name: String },
    FunctionPrototypeRedefinition { name: String },
    TypeMismatch { expected: TypeTok, found: TypeTok },
    ArgCountMismatch { expected: usize, found: usize },
}

#[derive(Debug, Clone)]
pub enum Symbol {
    Var { type_tok: TypeTok },
    Fn { return_type: TypeTok, params: Vec<Param> },
}

pub struct ScopeAnalyzer {
    scopes: Vec<HashMap<String, Symbol>>,
    functions: HashMap<String, Symbol>,
    pub errors: Vec<ScopeError>,
}

impl ScopeAnalyzer {
    pub fn new() -> Self {
        ScopeAnalyzer {
            scopes: Vec::new(),
            functions: HashMap::new(),
            errors: Vec::new(),
        }
    }

    pub fn functions_map(&self) -> &HashMap<String, Symbol> {
        &self.functions
    }

    pub fn global_scope(&self) -> Option<&HashMap<String, Symbol>> {
        self.scopes.first()
    }

    pub fn get_var(&self, name: &str) -> Option<&Symbol> {
        for scope in self.scopes.iter().rev() {
            if let Some(sym) = scope.get(name) {
                if let Symbol::Var { .. } = sym { return Some(sym); }
            }
        }
        None
    }

    pub fn insert_var(&mut self, name: String, sym: Symbol) -> bool {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, sym);
            true
        } else {
            false
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn analyze(&mut self, prog: &Vec<Decl>) -> bool {
        self.push_scope(); // global

        for decl in prog.iter() {
            match decl {
                Decl::FnDecl(f) => {
                    let name = f.ident.clone();
                    if self.functions.contains_key(&name) {
                        self.errors.push(ScopeError::FunctionPrototypeRedefinition { name });
                    } else {
                        let sym = Symbol::Fn {
                            return_type: f.type_tok.clone(),
                            params: f.params.clone(),
                        };
                        self.functions.insert(name, sym);
                    }
                }
                Decl::VarDecl(v) => {
                    let name = v.ident.clone();
                    if self.scopes.last().unwrap().contains_key(&name) {
                        self.errors.push(ScopeError::VariableRedefinition { name });
                    } else {
                        self.insert_var(name, Symbol::Var { type_tok: v.type_tok.clone() });
                    }
                }
            }
        }

        self.pop_scope();
        !self.errors.is_empty()
    }
}
