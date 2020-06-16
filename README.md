# expr-eval

Expreval is another expression evaluator in Rust.  
The purpose is to parse expression to select rows of a relational table
and compute new columns on-the-fly.
It partly supports the SQL syntax (`IS NULL`, `LIKE`, 'AND', 'OR') in addition
to a more programming language oriented syntax (`&&`,  `||`, ...).

## Techno

The lexer is based on nom.
The shunting-yard algortihm is used together with a first evaluation of constant term.
Post compilation?

## Benches

## Other similar projects

* 


