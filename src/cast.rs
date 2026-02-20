//! Module containing CAST operations.
//! The syntax are:
//! * in SQL: `CAST(var as type)`
//! * in Rust: `var as type`
//! * in Java: `(type) var`
//! * i,n PSQL: `var::type`
//!
//! We **do not** support the Java style cast.
//! We simply ignore the `CAST` function name since its content is the same as in Rust.
//! So we basically detect th `as type` or `::type`.
//!

use nom::{
  branch::alt,
  bytes::complete::{tag, tag_no_case},
  character::complete::space1,
  combinator::value,
  error::{context, ParseError},
  sequence::{pair, preceded},
  IResult,
};

use crate::{
  literal::Literal,
  {Operator, Stack, Token},
};

#[derive(Clone, Debug, PartialEq)]
pub enum Cast {
  Bool,
  Char,
  U8,
  U16,
  U32,
  U64,
  I8,
  I16,
  I32,
  I64,
  F32,
  F64,
  String,
}

impl Cast {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, Cast, E>
  where
    E: ParseError<&'a str>,
  {
    parse_cast(input)
  }

  pub fn literal_apply(&self, literal: &Literal) -> Result<Literal, String> {
    match self {
      Cast::Bool => literal.as_bool(),
      Cast::Char => literal.as_char(),
      Cast::U8 => literal.as_u8(),
      Cast::U16 => literal.as_u16(),
      Cast::U32 => literal.as_u32(),
      Cast::U64 => literal.as_u64(),
      Cast::I8 => literal.as_i8(),
      Cast::I16 => literal.as_i16(),
      Cast::I32 => literal.as_i32(),
      Cast::I64 => literal.as_i64(),
      Cast::F32 => literal.as_f32(),
      Cast::F64 => literal.as_f64(),
      Cast::String => literal.as_string(),
    }
  }
}

fn parse_cast<'a, E>(input: &'a str) -> IResult<&'a str, Cast, E>
where
  E: ParseError<&'a str>,
{
  context(
    "Cast operation",
    alt((
      preceded(pair(tag_no_case("as"), space1), parse_cast_type),
      preceded(tag("::"), parse_cast_type),
    )),
  )(input)
}

fn parse_cast_type<'a, E>(input: &'a str) -> IResult<&'a str, Cast, E>
where
  E: ParseError<&'a str>,
{
  alt((
    value(
      Cast::Bool,
      alt((tag_no_case("boolean"), tag_no_case("bool"))),
    ),
    value(
      Cast::Char,
      alt((tag_no_case("char(1)"), tag_no_case("nchar(1)"))),
    ),
    value(Cast::U8, alt((tag_no_case("u8"), tag_no_case("tinyint")))),
    value(Cast::U16, tag_no_case("u16")),
    value(Cast::U32, tag_no_case("u32")),
    value(Cast::U64, tag_no_case("u64")),
    value(Cast::I8, alt((tag_no_case("i8"), tag_no_case("byte")))),
    value(
      Cast::I16,
      alt((
        tag_no_case("i16"),
        tag_no_case("smallint"),
        tag_no_case("short"),
      )),
    ),
    value(
      Cast::I32,
      alt((
        tag_no_case("i32"),
        tag_no_case("int"),
        tag_no_case("integer"),
      )),
    ),
    value(
      Cast::I64,
      alt((
        tag_no_case("i64"),
        tag_no_case("bigint"),
        tag_no_case("long"),
      )),
    ),
    value(Cast::F64, alt((tag_no_case("f32"), tag_no_case("real")))),
    value(
      Cast::F64,
      alt((tag_no_case("f64"), tag_no_case("double precision"))),
    ),
    value(
      Cast::String,
      alt((
        tag_no_case("String"),
        tag_no_case("varchar"),
        tag_no_case("char"),
      )),
    ),
  ))(input)
}
impl<'a> Operator<'a> for Cast {
  fn precedence(&self) -> u8 {
    1 // unreachable!()
  }

  // is_left_to_right associative
  fn is_left_associative(&self) -> bool {
    false
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    self
      .literal_apply(&stack.pop().unwrap())
      .map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let Some(token) = stack.top() {
      if let Token::Literal(literal) = &token {
        stack.pop();
        stack.push(Token::Literal(self.literal_apply(literal)?));
        Ok(true)
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 1 token. Actual: empty stack"))
    }
  }
}
