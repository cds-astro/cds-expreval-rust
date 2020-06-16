# expr-eval

Expreval is another expression evaluator in Rust.  
The purpose is to parse expression to select rows of a relational table
and compute new columns on-the-fly.
It partly supports the SQL syntax (`IS NULL`, `LIKE`, 'AND', 'OR') in addition
to a more programming language oriented syntax (`&&`,  `||`, ...).

## Techno

The lexer is based on nom.  
The shunting-yard algortihm is used together with a first evaluation of constant term.  
Post compilation is base on trait objects (`Box<dyn Closure>`).

## TODO

* [X] Add column index and column name:  `$i`, `${name}`
* [X] Add binary relational operators: `<`, '<=', `>`, `>=`, `=`, `==`, `!=`, `<>`, `EQ`, `NE`, `LT`, `LE`, `GE`, `GE`, `EQ`, `NE` (case insensitive)
* [X] Add unary relational operators: `IS NULL`, `IS NOT NULL`, `LIKE` (case insensitive)
* [X] Add logical operators: `&&`, `||`, `AND`, `OR` (case insensitive)
* [X] Add unary logical operator: `NOT`, `!`
* [X] Add ternary operator: `condition ? branch true : branch false`
* [X] Add functions (all case insensitive)
    + `abs`, `ln`, `log`, `log10`, `pow`, `exp`, `sqrt`
    + trigo: `cos`, `sin`, `tan`, `acos`, `asin`, `atan`, `atan2`
    + conversion: `to_degrees`, `to_radians`, `to_deg`, `to_rad`, `toDegrees`, `toRadians`, `toDeg`, `toRad`
* [X] Add variadic functions: `cmin`, `cmax`, `cavg`
* [X] Support pre-computation of constant terms: e.g. `sin(to_radians(45))` is transformed in `0.70710678118654752`
* [X] Support kind of compilation for faster evaluation (but not as fast as real compilation)
* [ ] Add cast operators
* [ ] Add bitwise operators

## Benches

`cargo test test_dummy --release -- --nocapture`

## Some useful resources

* [Function pointers](https://doc.rust-lang.org/reference/types/function-pointer.html)
    + `type Binop = fn(i32, i32) -> i32;`
* [Closures](https://doc.rust-lang.org/book/ch19-05-advanced-functions-and-closures.html)
    + "It's best to write functions using a generic type and one of the closure traits so your functions can accept either functions or closures"
* Function composition on [reddit](https://www.reddit.com/r/rust/comments/bac466/how_to_compose_functions_in_rust/), [stackoverflow](https://stackoverflow.com/questions/45786955/how-to-compose-functions-in-rust) 
```rust
fn compose<A, B, C, G, F>(f: F, g: G) -> impl Fn(A) -> C
  where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
  move |x| g(f(x))
}
```
* [impl and dyn](https://medium.com/@vikram.fugro/dyn-impl-and-trait-objects-rust-fd7280521bea)
* Operator precedence in [C](https://en.cppreference.com/w/c/language/operator_precedence)
* Operator precedence in [Java](https://www.quora.com/What-is-the-precedence-of-operators-in-Java)
* Shunting-yard algo:
    + [Wikipedia](https://en.wikipedia.org/wiki/Shunting-yard_algorithm)
    + [Rosetta code](https://rosettacode.org/wiki/Parsing/Shunting-yard_algorithm#Rust)
* Parsing
    + [nom](https://github.com/Geal/nom)
    + [nom functions](https://docs.rs/nom/6.0.0-alpha1/nom/all.html)
    + [nom-sql](https://github.com/ms705/nom-sql)

## Some resources to be looked at for runtime compilation

Dynamic library loading
* [libloading](https://docs.rs/libloading/0.6.2/libloading/)

Plugins, using `libloading`
* [This post](http://adventures.michaelfbryan.com/posts/plugins-in-rust/)
* [This similar post](https://michael-f-bryan.github.io/rust-ffi-guide/dynamic_loading.html)
* [Stackoverflow question](https://stackoverflow.com/questions/44708483/idiomatic-rust-plugin-system)

## Other related projects in Rust

* [fasteval](https://github.com/likebike/fasteval)
* [evcxr](https://github.com/google/evcxr/) compile and load results?
* [eval](https://github.com/fengcen/eval): abandoned, continued in `evalexpr`
* [evalexpr](https://github.com/ISibboI/evalexpr): from a fork of `eval`
* [meval-rs](https://github.com/rekka/meval-rs)
* [yard](https://github.com/squiidz/yard)
* [rust-yard](https://github.com/simon-whitehead/rust-yard/)


