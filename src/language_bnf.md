
# Language BNF (simple, partial)

<program> ::= { <declaration> }

<declaration> ::= <function-decl> | <var-decl>

<function-decl> ::= "fn" <type> <identifier> "(" [ <param-list> ] ")" "{" { <statement> } "}"

<param-list> ::= <type> <identifier> { "," <type> <identifier> }

<var-decl> ::= <type> <identifier> [ "=" <expression> ] ";"

<statement> ::= <var-decl>
              | "return" [ <expression> ] ";"
              | "if" "(" <expression> ")" "{" { <statement> } "}" [ "else" "{" { <statement> } "}" ]
              | "while" "(" <expression> ")" "{" { <statement> } "}"
              | <expression> ";"
              | "{" { <statement> } "}"

<expression> ::= <assignment>
<assignment> ::= <logical-or> [ "=" <assignment> ]
<logical-or> ::= <logical-and> { "||" <logical-and> }
<logical-and> ::= <equality> { "&&" <equality> }
<equality> ::= <comparison> { ("==" | "!=") <comparison> }
<comparison> ::= <term> { ("<" | "<=" | ">" | ">=") <term> }
<term> ::= <factor> { ("+" | "-") <factor> }
<factor> ::= <unary> { ("*" | "/") <unary> }
<unary> ::= ("!" | "-") <unary> | <call>
<call> ::= <primary> { "(" [ <arg-list> ] ")" }
<primary> ::= <integer> | <float> | <string> | <identifier> | "(" <expression> ")"

<arg-list> ::= <expression> { "," <expression> }
<type> ::= "int" | "float" | "string" | "bool"
