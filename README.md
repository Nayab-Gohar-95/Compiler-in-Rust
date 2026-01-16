

# Custom C Compiler (Rust)

A compiler for a custom C-like language implemented in **Rust**.  
It demonstrates a full compilation pipeline from source code to intermediate representation.

---

## Features

- Regex-based lexer
- Recursive-descent parser (AST)
- Scope analysis with symbol tables
- Static type checking (including `void`)
- Three-Address Code (TAC) IR generation

---

## Language Support

- Types: `int`, `float`, `bool`, `string`, `void`
- Variables and assignments
- Arithmetic and logical expressions
- Functions and function calls
- `if / else`, `while`, `return`

---

## Project Structure

```text
src/
├── lexer_regex.rs
├── parser_regex.rs
├── scope_analyzer.rs
├── type_check.rs
├── ir_gen.rs
├── lib.rs
└── bin/
    ├── parser.rs
    ├── lexer.rs
    ├── scope.rs
    ├── check.rs
    ├── ir.rs
````

---

## Intermediate Representation (TAC)

Example output:

```text
func add begin
v_x = arg0
v_y = arg1
t0 = v_x + v_y
v_z = t0
return v_z
func add end
```

---

## Build & Run

Build the project:

```bash
cargo build
```

Generate IR:

```bash
cargo run --bin ir
```

---

## Technologies

* Rust






