//! We start with something easy to parse, using an all explicit functional notation:
//! * column number: $i
//! * column name: ${}
//! * Logical operators: not(), and(,), or(,), xor(,)
//! * Comparison operators: eq(,), ne(,), lt(,), le(,), ge(,), gt(,)
//! * Bitwise operators: bnot(), band(,), bor(,), bxor(,), shl( ,u8), shr(,u8)
//! * Unary arithmetic operator: op(), inv()
//! * Arithmetic operator: add(,), sub(,), mult(,), div(,)
//! * Constant declaration:
//!     + char(..) or '..'
//!     + u8/16/32/64(..), i8/16/32/64(..)
//!     + f32(..), f64(..)
//!     + string(..) or ".."
//! * Explicit cast: ::u8 to_char(..), to_[ui]8/16/2/64(..), to_f32(..), to_f64(..), to_string(..)
//! * Ternary operator: () ? {} : {}
//!
//!
//! Why a dedicated language:
//! * easy (and hence fast) to parse
//! * functional logic => also fast to execute
// See shunting-yard algo
// * https://rosettacode.org/wiki/Parsing/Shunting-yard_algorithm#Rust
// * https://en.wikipedia.org/wiki/Shunting-yard_algorithm
// See precedence here:
// * https://en.cppreference.com/w/c/language/operator_precedence
// See nom parse, with the example of nom-sql
// * https://github.com/Geal/nom
//    + functions: https://docs.rs/nom/6.0.0-alpha1/nom/all.html
// * https://github.com/ms705/nom-sql

// Dynamic library loading
// * https://docs.rs/libloading/0.6.2/libloading/
// Plugin
// * http://adventures.michaelfbryan.com/posts/plugins-in-rust/
// * https://michael-f-bryan.github.io/rust-ffi-guide/dynamic_loading.html
// * https://stackoverflow.com/questions/44708483/idiomatic-rust-plugin-system

// Other resources:
// * https://github.com/likebike/fasteval
// * https://github.com/google/evcxr/
// * https://github.com/fengcen/eval (abandoned)
// * https://github.com/rekka/meval-rs
// * https://github.com/ISibboI/evalexpr (from a fork of eval)
// * https://github.com/squiidz/yard
// * https://github.com/simon-whitehead/rust-yard/
// Operator precedence in Java:
// * https://www.quora.com/What-is-the-precedence-of-operators-in-Java

use std::str::{self, FromStr};
use std::error::Error as StdError;
use std::num::ParseIntError;
use std::fmt::{self, Display};
use std::borrow::{Cow, BorrowMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::cell::{RefCell, Cell};
use std::rc::Rc;

use nom::branch::alt;
use nom::character::complete::{char, alphanumeric1, digit1, line_ending, multispace0, multispace1, one_of, digit0, none_of, space0};
use nom::character::is_alphanumeric;
use nom::combinator::{map, not, peek, recognize, value, cut};
use nom::{IResult, InputLength};
use nom::bytes::complete::{is_not, tag, tag_no_case, take, take_until, take_while1, escaped_transform, escaped};
use nom::combinator::opt;
use nom::error::{ErrorKind, ParseError, context};
use nom::multi::{fold_many0, many0, many1, fold_many1};
use nom::sequence::{delimited, pair, preceded, separated_pair, terminated, tuple};
use nom::lib::std::fmt::Formatter;

mod fieldtype;
mod literal;
mod var;
mod func;
mod var_func;
mod branch;
mod logical_op;
mod relational_op;
mod arithmetic_op;
mod table;
mod compiled;

use self::literal::Literal;
use self::var::Variable;
use self::func::Func;
use self::var_func::{VarFunc, VarFuncImpl};
use self::branch::Branch;
use self::logical_op::{UnaryLogicalOperator, LogicalOperator};
use self::relational_op::{RelationalOperator, UnaryRelationalOperator};
use self::arithmetic_op::{UnaryArithmeticOperator, ArithmeticOperator, parse_arithmetic_op};

/*
pub fn parse_bool_exp(expr: &str, schema: &TupleSchema) -> Result<ParsedBooleanExpr, Error> {
  Ok(ParsedBooleanExpr { })
}*/

// https://github.com/bytecodealliance/wasmtime/blob/master/cranelift/docs/ir.md
// * https://github.com/bytecodealliance/simplejit-demo
// * https://github.com/bytecodealliance/wasmtime/tree/master/cranelift
// https://users.rust-lang.org/t/in-memory-compilation-and-execution/30080/7
// https://github.com/bytecodealliance/lucet
// * https://bytecodealliance.github.io/lucet/lucet-runtime.html
// * https://www.fastly.com/blog/announcing-lucet-fastly-native-webassembly-compiler-runtime
// http://adventures.michaelfbryan.com/posts/plugins-in-rust/


// TODO: Add cast/aggregation?/in?

// To Generate an AST instead of a RPN:
// https://stackoverflow.com/questions/53839427/is-it-custumary-to-convert-from-infix-to-postfix-and-then-build-an-ast-on-math-e

trait Operator<'a> {
    fn precedence(&self) -> u8;
    fn is_left_associative(&self) -> bool;
    //  fn eval_uncheked(&self, stack: &mut Vec<Literal>);
    fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String>;
    /// Returns if succeed, in this case, the operator **MUST NOT** ne pushed on the output stack.
    /// Else, the stack is intact and the operator **MUST** be pushed in.
    fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String>;
}

// KEEP IN MIND THAT WE MAY WANT TO GEN CODE TO COMPILE IT AND LOAD IT DYNAMICALLY!!
// mode: interpreted/compiled
#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    // Variable: column index or column name
    Variable(Variable<'a>),
    // Literal expression (constants): Null, Bool, Char, UInt, Int, Float, String
    Literal(Literal),
    // Function name
    Function(Func),
    // Variadic function
    // - result of  the tokenizer
    VarFuncName(VarFunc),
    // - result after computing the number of arguments
    VarFunc(VarFuncImpl),
    // Expression
//   Operator(Operator),

    // Operators
    // -- cast operators CAST => MAY LOOSE PRECISION!! (Needed when From not implemented!)
    //     -- SQL style: CAST(xx, cast) = function
    //     -- PSQL style: xx::cast
    //     -- Java style: (cast) (xx)
    //     -- Rust style: xxcast
    UnaryLogicalOperator(UnaryLogicalOperator),
    LogicalOperator(LogicalOperator),
    UnaryRelationalOperator(UnaryRelationalOperator),
    RelationalOperator(RelationalOperator),
    UnaryArithmeticOperator(UnaryArithmeticOperator),
    ArithmeticOperator(ArithmeticOperator),
    // Delimiteurs
    Coma,         // ',' only used in mutli-valued function
    LeftParen,    // '('
    RightParen,   // ')'
    // Ternary operator elements
    QuestionMark, // '?'
    Colon, // :
    EOFA,                  // End Of (Variadic) Function Arguments, not used by the lexer
    Branch(Branch<'a>)
    // LeftBracket,  // '[' used in arrays
    // RightBracket, // ']' used in arrays
    // LeftBrace,    // '{' used in column name
    // RightBrace,   // '}' used in columns name
}

impl<'a> Token<'a> {
    pub fn lex_parse<E>(input: &'a str) -> IResult<&'a str, Vec<Token<'a>>, E>
        where E: ParseError<&'a str> {
        // '-' and '+' can be:
        //   - a uniray minus (or part of a literal)
        //   - a binary subtract
        //   if follows another operator or a left parenthesis => always unary (or part of the literal operand)
        //   if follows an operand or a right parenthesis => always binary
        let unary = Rc::new(Cell::new(true));
        let uref1 = unary.clone();
        let uref2 = unary.clone();
        let uref3 = unary.clone();
        let uref4 = unary.clone();
        let uref5 = unary.clone();
        let uref6 = unary.clone();
        let uref7 = unary.clone();
        let uref8 = unary.clone();
        let uref9 = unary.clone();
        let uref10 = unary.clone();
        let uref11 = unary.clone();
        let res = many1(
            delimited(
                space0,
                alt((
                    /*value(Token::LeftParen, char('(')),
                    value(Token::RightParen, char(')')),
                    value(Token::Coma, char(',')),*/
                    map(char('('), move |_| { uref1.set(true); Token::LeftParen} ),
                    map(char(')'), move |_| { uref2.set(false); Token::RightParen} ),
                    map(char(','), move |_| { uref3.set(true); Token::Coma }),
                    map(char(':'), move |_| { uref4.set(true); Token::Colon }),
                    map(char('?'), move |_| { uref5.set(true); Token::QuestionMark }),
                    map(Variable::parse(), move |v| { uref6.set(false); Token::Variable(v) }),
                    // Either 2 consecutive literal => addition OR place this after arithm_op but => no way to detect negative values...
                    // map(Literal::parse, move |l| { uref5.set(false); Token::Literal(l) } ), // look for simple expr to be able to parse a+b (+b must not be detected as a litteral)
                    map(Func::parse, |f| Token::Function(f)), // function name only
                    map(VarFunc::parse, |f| Token::VarFuncName(f)), // variadic function name only
                    map(UnaryRelationalOperator::parse, |r| Token::UnaryRelationalOperator(r)),
                    map(RelationalOperator::parse, |r| { uref7.set(true); Token::RelationalOperator(r) } ),
                    map(LogicalOperator::parse, |l| { uref8.set(true); Token::LogicalOperator(l) } ),
                    // Must be place after RelationalOperator since RelationalOperator
                    // contains the != tag
                    map(UnaryLogicalOperator::parse, move |l| {
                        // assert!(uref6.get()); but this error will shows up later in the shunting yard algo
                        uref9.set(false);
                        Token::UnaryLogicalOperator(l)
                    }),
                    // add bitwise operators here? (TODO later)
                    parse_arithmetic_op(uref10),
                    map(Literal::parse, move |l| { uref11.set(false); Token::Literal(l) } ), // look for simple expr to be able to parse a+b (+b must not be detected as a litteral)
                )),
                space0
            )
        )(input);
        res
    }

    fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>, pos: &str) -> Result<bool, String> {
        // println!("Try eval {}; op: {:?}; output: {:?}", pos, &self, stack);
        match self {
            Token::UnaryLogicalOperator(o) => o.try_eval_literal(stack),
            Token::LogicalOperator(o) => o.try_eval_literal(stack),
            Token::UnaryRelationalOperator(o) => o.try_eval_literal(stack),
            Token::RelationalOperator(o) => o.try_eval_literal(stack),
            Token::UnaryArithmeticOperator(o) => o.try_eval_literal(stack),
            Token::ArithmeticOperator(o) => o.try_eval_literal(stack),
            Token::Function(o) => o.try_eval_literal(stack),
            Token::VarFunc(o) => o.try_eval_literal(stack),
            Token::Branch(o) => o.try_eval_literal(stack),
            _ => Ok(false), //Err(String::from("Oups!!")),
        }
    }
}

// Shunting yard algo:
// * http://wcipeg.com/wiki/Shunting_yard_algorithm
// * http://wcipeg.com/wiki/Shunting_yard_algorithm/foo.hs
// * http://www.reedbeta.com/blog/the-shunting-yard-algorithm/

// # Unary operators
// * A unary minus sign does not cause any operators to be popped from the stack.
//   This is because, in the postfix output, the unary minus sign will always immediately follow
//   its operand (whereas it always immediately precedes it in the infix), so no other operators
//   can be popped before it at this point.
// * ...
// It should also be pointed out that the unary minus sign is usually treated as though it
// has higher precedence than * and /
//
// # Functions
// Infix expressions often contain not only basic operands and parentheses but also more complex
// mathematical functions such as gcd(20,12). These are not hard to parse, either.
// When a function name like gcd is encountered, it is pushed onto the stack; immediately afterward,
// the following opening parenthesis will also be pushed onto the stack. Each comma behaves like
// a closing parenthesis, because it completes a subexpression—except that it does not cause the
// opening parenthesis to be popped. When the closing parenthesis is finally encountered,
// the opening parenthesis is popped, and if the top of the stack is now a function name,
// it too is popped, and transferred to the output stream.
//
// # Variadic functions
// Variadic functions (that is, functions that do not have a fixed arity, but can take varying
// numbers of arguments) present an especial difficulty. Like the unary and binary minus signs,
// these may cause ambiguity once converted into postfix, so we must find some way to tag such
// functions in the postfix output so that the evaluator can determine how many of the preceding
// arguments belong to them. Note that, unlike in the case of the unary and binary minus signs,
// we cannot determine in advance while scanning the input how many arguments the function is taking.
// The easiest way to handle this is to maintain a second stack, which we might call the arity stack.
// Every time we encounter a function name, we push the number 1 onto the arity stack. Every time we
// encounter a comma, we increment the number on the top of the arity stack, since the comma
// indicates another argument to the function. Finally, when it comes time to pop off the function
// name from the operator stack, we also pop the number off the top of the arity stack;
// this tells us the arity of the function.

// Try to evaluate, see variations here: http://wcipeg.com/wiki/Shunting_yard_algorithm

trait Stack<T> {
    fn top(&self) -> Option<T>;
    fn top1(&self) -> Option<T>;
    fn topn(&self, n: usize) -> Option<T>;
}

impl<T: Clone> Stack<T> for Vec<T> {
    fn top(&self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.get(self.len() - 1).map(|value| value.clone())
    }
    fn top1(&self) -> Option<T> {
        if self.len() < 2 {
            return None;
        }
        self.get(self.len() - 2).map(|value| value.clone())
    }
    fn topn(&self, n: usize) -> Option<T> {
        if self.len() < (n + 1) {
            return None;
        }
        self.get(self.len() - (n + 1)).map(|value| value.clone())
    }
}

/// Structure used when applying the shunting yard algo.
struct ShuntingYard<'a> {
    branches: Vec<Vec<Token<'a>>>,
    branch: Vec<Token<'a>>,
    operators: Vec<Token<'a>>,
    func_ncoma_stack: Vec<usize>,
    func_ncoma: Option<usize>,
}

impl<'a> ShuntingYard<'a> {

    fn new() -> ShuntingYard<'a> {
        ShuntingYard {
            branches: Vec::new(),
            branch: Vec::new(),
            operators: Vec::new(),
            func_ncoma_stack: Vec::new(),
            func_ncoma: None,
        }
    }

    fn end(self) -> Result<Vec<Token<'a>>, String> {
        if !self.branches.is_empty() {
            Err(String::from("Unclosed branch (ternary operator '?:')"))
        } else if !self.operators.is_empty() {
            Err(String::from("Operators remaining on the stack"))
        } else {
            Ok(self.branch)
        }
    }

    fn push(&mut self, token: Token<'a>) {
        self.branch.push(token)
    }

    fn push_op(&mut self, token: Token<'a>) {
        self.operators.push(token)
    }

    fn push_fn(&mut self, token: Token<'a>) {
        if let Some(n_coma) = self.func_ncoma.replace(0) {
            self.func_ncoma_stack.push(n_coma);
        };
        self.operators.push(token)
    }

    /*fn push_var_fn(&mut self, token: Token<'a>) {
      if let Some(ft) = self.func_type.replace(FuncType::Variadic{n_coma: 0}) {
        self.func_types_stack.push(ft);
      };
      self.operators.push(token)
    }*/

    fn push_coma(&mut self) -> Result<(), String> {
        if !self.tilt_until(Token::LeftParen, true)? {
            return Err(String::from("Mismatched ')'"));
        }
        // Increment argument count
        match self.func_ncoma {
            Some(ref mut n_coma) => { *n_coma += 1; Ok(()) },
            None => Err(String::from("Coma encountered, but no function on the stack")),
        }
    }

    fn pop_fn(&mut self) -> Token<'a> {
        self.func_ncoma = self.func_ncoma_stack.pop();
        self.operators.pop().unwrap()
    }

    fn push_right_paren(&mut self) -> Result<(), String> {
        if !self.tilt_until(Token::LeftParen, false)? {
            return Err(String::from("Mismatched ')'"));
        }
        if let Some(top) = self.operators.top() {
            match top {
                Token::Function(func) =>
                    if let Some(n_coma) = self.func_ncoma {
                        let n_args = n_coma + 1; // WARNING: does not handle func with 0 params
                        let n_params = func.n_params();
                        if n_params as usize == n_args {
                            let mut token = self.pop_fn();
                            if !token.try_eval_literal(&mut self.branch, "tilt_until")? {
                                self.branch.push(token);
                            }
                            Ok(())
                        } else {
                            Err(format!("Wrong number of arguments for {:?}. Actual: {}, Expected: {}", &func, n_args, n_params))
                        }
                    } else {
                        Err(String::from("Mismatched: number of arguments expected."))
                    },
                Token::VarFuncName(func) =>
                    if let Some(n_coma) = self.func_ncoma {
                        let n_args = n_coma + 1; // WARNING: does not handle func with 0 params
                        self.pop_fn();
                        let mut token = Token::VarFunc(func.with_n_args(n_args as u16));
                        eprintln!("STACK: {:?}", self.branch);
                        if !token.try_eval_literal(&mut self.branch, "tilt_until")? {
                            self.branch.push(token);
                        }
                        Ok(())
                    } else {
                        Err(String::from("Mismatched: number of arguments expected."))
                    },
                _ => Ok(()),
            }
        } else {
            Ok(())
        }
    }


    fn new_branch(&mut self) {
        self.branches.push(
            std::mem::replace(
                &mut self.branch,
                Vec::new()
            )
        );
    }

    fn pop_branch(&mut self) -> Result<Vec<Token<'a>>, String> {
        Ok(
            std::mem::replace(
                &mut self.branch,
                self.branches.pop().ok_or(String::from("Mismatched in ternary operator"))?
            )
        )
    }

    fn tilt_until(&mut self, stop: Token, keep_token: bool) -> Result<bool, String> {
        while let Some(mut token) = self.operators.pop() {
            if token == stop {
                if keep_token {
                    self.operators.push(token);
                }
                return Ok(true);
            } else if token == Token::Colon {
                let bfals = self.pop_branch()?;
                let btrue = self.pop_branch()?;
                token = Token::Branch(Branch::new(btrue, bfals));
            }
            if !token.try_eval_literal(&mut self.branch, "tilt_until")? {
                self.branch.push(token);
            }
        }
        Ok(false)
    }

    /// Tilt until encouters one of the folowing separtors: '(', or ',' or '?' o r ':'.
    /// Do not remove the separator.
    fn tilt_until_one_sep(&mut self) -> Result<bool, String> {
        while let Some(mut token) = self.operators.pop() {
            if token == Token::LeftParen || token == Token::Coma
              || token == Token::QuestionMark || token == Token::Colon {
                self.operators.push(token);
                return Ok(true);
            }
            //let tel = token.try_eval_literal(&mut self.branch, "tilt_until")?;
            //eprintln!("R: {:?}", &tel);
            //if !tel {
            if !token.try_eval_literal(&mut self.branch, "tilt_until")? {
                self.branch.push(token);
            }
        }
        Ok(false)
    }

    //


}


///
///
/// Then needs a re-analyze to:
/// * add casts where necessary
/// * pre-compute what can be pre-computed
/// (* from here, write LLVM-IR or cranelif-IR code for optimized compiled version?)
///
/// # Output
/// - `Vec<Token>`: the token vector
/// - `Vec<&mut Variable>`: pointer to variable that must be updated before computation
fn shunting_yard<'a>(tokens: Vec<Token<'a>>) -> Result<Vec<Token<'a>>, String> {
    let mut sy = ShuntingYard::new();
    for token in tokens {
        match token.clone() {
            Token::Variable(_) | Token::Literal(_)=> sy.push(token),
            Token::LeftParen => sy.push_op(token),
            Token::LogicalOperator(op) => shunting_yard_op(token, op, &mut sy)?,
            Token::RelationalOperator(op) => shunting_yard_op(token, op, &mut sy)?,
            Token::ArithmeticOperator(op) => shunting_yard_op(token, op, &mut sy)?,
            Token::UnaryLogicalOperator(op) => {
                match op {
                    UnaryLogicalOperator::Not => sy.push_op(token), //shunting_yard_op(token, op, &mut output, &mut operators)?,
                }
            },
            Token::UnaryArithmeticOperator(op) => {
                match op {
                    UnaryArithmeticOperator::Plus => { /* this is a no operation */ },
                    UnaryArithmeticOperator::Minus => shunting_yard_op(token, op, &mut sy)?,
                }
            },
            Token::UnaryRelationalOperator(op) => { // is null, like,
                shunting_yard_op(token, op, &mut sy)?
            },
            Token::Function(func) => sy.push_fn(token),
            Token::VarFuncName(func) => sy.push_fn(token),
            Token::Coma => sy.push_coma()?,
            Token::RightParen => sy.push_right_paren()?,
            Token::QuestionMark => {
                sy.tilt_until_one_sep()?;
                sy.new_branch();   // starts eval=true branch
                sy.push_op(token); // push '?' on the operator stack
            },
            Token::Colon => { // starts a branch
                // Here the output stack is the eval=true branch
                // Put every operators till '?' to the output stack and remove '?' from the operator branch
                if !sy.tilt_until(Token::QuestionMark, false)? {
                    return Err(String::from("Mismatched ')'"));
                }
                sy.new_branch();   // starts eval=false branch
                sy.push_op(token); // push the ':' to the operator branch
                // only coma has an higher precedence
                // push the ':' to the operator branch ?
                // End of the branch when we encounter the ':' on the operator stack?
                //   after a ')' or a ',' ?

                // Then stars the second part of the branch
                // From here, all literal pushed on the `bfalse` output stack
                // The, when find the question mark (or at the end), pop the outputs!!!
            },
            _ => return Err(format!("Token '{:?} not yet implemented :o/", &token))
        }
    }

    if sy.tilt_until(Token::LeftParen, false)? {
        return Err(String::from("Mismatched '('"));
    }
    sy.end()
}

fn shunting_yard_op<'a, O: Operator<'a>>(
    token: Token<'a>,
    operator: O,
    sy: &mut ShuntingYard<'a>
) -> Result<(), String> {
    while let Some(top) = sy.operators.top() {
        match top {
            Token::LeftParen | Token::Colon => break,
            Token::LogicalOperator(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            Token::UnaryRelationalOperator(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            Token::RelationalOperator(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            Token::ArithmeticOperator(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            Token::UnaryArithmeticOperator(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            Token::Function(top_op) => if in_shunting_yard_op(&operator, top_op, sy)? { break; },
            /*Token::QuestionMark => { // right-to_left, precedence = 13
              let q = operator.precedence();
              if (p < q) || (p == q && operator.is_left_associative()) {
                let rop = operators.pop().unwrap();
                if !rop.try_eval_literal(output, "arith op")? {
                  output.push(rop);
                }
              } else {
                break;
              }
            },
            Token::Colon => {  // right-to_left, precedence = 13

            }*/
            _ => unreachable!("{:?} must not be on operator stack", top),
        }
    }
    sy.push_op(token);
    Ok(())
}

fn in_shunting_yard_op<'a, O, P>(operator: &O, top_op: P, sy: &mut ShuntingYard<'a>) -> Result<bool, String>
    where
      O: Operator<'a>,
      P: Operator<'a>,
{
    let p = top_op.precedence();
    let q = operator.precedence();
    if (p < q) || (p == q && operator.is_left_associative()) {
        // Here pop() return the top_op (previously acquired using a top())
        let mut rop = sy.operators.pop().unwrap();
        if !rop.try_eval_literal(&mut sy.branch, "logic op")? {
            sy.push(rop);
        }
        Ok(false)
    } else {
        Ok(true)
    }
}


// Should make thing method infaible (i.e. does not returns a Result, but a literal)
pub fn eval(postfix_tokens: &Vec<Token>) -> Result<literal::Literal, String> {
    let mut stack = Vec::with_capacity(postfix_tokens.len());

    for token in postfix_tokens {
        match token {
            Token::Literal(l) => stack.push(l.clone()),
            Token::Function(f) => f.eval(&mut stack)?,
            Token::UnaryLogicalOperator(f) => f.eval(&mut stack)?,
            Token::LogicalOperator(f) => f.eval(&mut stack)?,
            Token::UnaryRelationalOperator(f) => f.eval(&mut stack)?,
            Token::RelationalOperator(f) => f.eval(&mut stack)?,
            Token::UnaryArithmeticOperator(f) => f.eval(&mut stack)?,
            Token::ArithmeticOperator(f) => f.eval(&mut stack)?,
            Token::Branch(b) => b.eval(&mut stack)?,
            //Ternary operator elements
            // Token::QuestionMark => , // '?'
            // Token::EOFA => ,                  // End Of (Variadic) Function Arguments, not used by the lexer
            // Token::Branch(Vec<Token<'a>>)  => ,

            /*Token::Digit(number) => stack.push(number),
            Token::Operator(operator) => {
              if let Some(y) = stack.pop() {
                if let Some(x) = stack.pop() {
                  stack.push(operator.apply(x, y));
                  continue;
                }
              }
              return Err(format!("Missing operand for operator '{}'", operator.token));
            }*/
            _ => unreachable!("Unexpected token {:?} during calculation", token),
        }
    }

    assert!(stack.len() == 1, "stack.len(). Expected: 1. Actual: {}", stack.len());
    Ok(stack.pop().unwrap())
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::literal::Literal;
    use nom::error::{VerboseError, convert_error};

    #[test]
    fn test_1() {
        let s = "-2*todeg( atan2( sin(torad(30)), cos(torad(30)) ) )";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F64(-59.99999999999999))]));
    }

    #[test]
    fn test_2() {
        let s = "-4.5*sqrt(2)/sqrt(1 - sin(to_radians(45)))";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F64(-11.75906668388739))]));
    }

    #[test]
    fn test_3() {
        let s = "-4.5 < 2.0";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));
    }

    #[test]
    fn test_4() {
        let s = "!(-4.5 < 2.0)";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(false))]));
    }


    #[test]
    fn test_5() {
        let s = "-4.5 < 2.0 && sqrt(2) < 2.0 + exp(-0.5*log10(10))";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));
    }

    #[test]
    fn test_6() {
        let s = "atan2(1.0<2?0.25:0.75, cos(0.25))";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F64(0.25251371634111225))]));
    }

    #[test]
    fn test_7() {
        let s = "5*-5";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::I64(-25))]));
    }

    #[test]
    fn test_8() {
        let s = "true && !false";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));
    }

    #[test]
    fn test_9() {
        let s = "cavg(1, 2, 3, 4)";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        // eprintln!("Tokens: {:?}", tokens);
        // eprintln!("Res: {:?}", shunting_yard(tokens));
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F32(2.5))]));

        let s = "cavg(1, 2, 3.0, 4)";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        // eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F64(2.5))]));

        let s = "cmin(1, 2, 3, 4)";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::U64(1))]));

        let s = "cmax(1, 2.0, 'c', \"toto\")";
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        // eprintln!("Tokens: {:?}", tokens);
        // eprintln!("Res: {:?}", shunting_yard(tokens));
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::String(String::from("toto")))]));
    }

    #[test]
    fn test_10() {
        let s = r#""Tato" LIKE '%to'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));

        let s = r#""Tato" LIKE 'Ta%'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));

        let s = r#""Tato" LIKE '%at%'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));

        let s = r#""Toto" LIKE 'T%o'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));

        let s = r#""Tuto" LIKE 'To%'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(false))]));

        let s = r#""Tuto" LIKE 'T_to'"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));
    }

    #[test]
    fn test_11() {
        let s = r#""Tato" IS NOT NULL"#;
        let tokens = Token::lex_parse::<VerboseError<_>>(s).unwrap().1;
        eprintln!("Tokens: {:?}", tokens);
        assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::Bool(true))]));
    }
    

    #[test]
    fn test_lexer() {
        // Column index
        // assert_eq!(parse_variable::<VerboseError<_>>("$0"), Ok(("", Variable::ColIndex(0))));

        let s = "1";
        let s = "2*(${Bmag}-${Vmag}) + 1 / sqrt(-asin(3.5 * $2 - 0.5 * sin(sqrt(2))))";


        let tokens = Token::lex_parse::<VerboseError<_>>(s); //.unwrap().1;
        // println!("Tokens: {:?}", &tokens);
        match tokens {
            Err(nom::Err::Error(e))
            | Err(nom::Err::Failure(e)) => {
                // Err(e) => {
                println!("Verbose errors:\n{}", convert_error(s, e));
            },
            Err(nom::Err::Incomplete(e)) => {
                println!("Error: {:?}", e);
            },
            Ok(res) => {
                println!("Token parse Success: {:?}", &res);
                let postfix = shunting_yard(res.1);
                println!("postifx: {:?}", &postfix);
            },
        }
    }
}
