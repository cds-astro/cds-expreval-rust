
// Generic type func, who now ho many args to take?
// Pass the stack to the apply method??
// - stack of Field or pick Field

use nom::IResult;
use nom::error::ParseError;
use nom::sequence::{terminated, pair};
use nom::branch::alt;
use nom::combinator::{value, peek};
use nom::bytes::complete::tag_no_case;
use nom::character::complete::{char, space0};

use super::{Token, Operator, Stack};
use super::literal::Literal;
use std::str::FromStr;
use std::convert::From;

#[derive(Clone, Debug, PartialEq)]
pub enum Func {
  // Basic
  Abs,
  Pow,
  Sqrt,
  Exp,
  Ln,
  Log10,
  ToRadians,
  ToDegrees,
  //Parse (return default value if parsing fails)
  ParseBool,
  ParseU8,
  ParseU16,
  ParseU32,
  ParseU64,
  ParseI8,
  ParseI16,
  ParseI32,
  ParseI64,
  ParseF32,
  ParseF64,
  // ParseOpt (return None if None, NULL, or if parsing fails)
  ParseOptBool,
  ParseOptU8,
  ParseOptU16,
  ParseOptU32,
  ParseOptU64,
  ParseOptI8,
  ParseOptI16,
  ParseOptI32,
  ParseOptI64,
  ParseOptF32,
  ParseOptF64,
  // from_bits ?
  // to_bits ?
  // Trigo
  Sin,
  Cos,
  Tan,
  Asin,
  Acos,
  Atan,
  Atan2,
  // Astro dedicated?
  // - haversine
  // - vincency
  // - pm_propagate

  // ToString / format (on by type?)wasm-pa
}

impl Func {

  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, Func, E>
    where E: ParseError<&'a str> {
    parse_fn(input)
  }

  pub fn n_params(&self) -> u8 {
    match self {
      Func::Abs | Func::Sqrt | Func::Exp | Func::Ln | Func::Log10
      | Func::ToRadians | Func::ToDegrees
      | Func::Sin | Func::Cos | Func::Tan | Func::Asin | Func::Acos | Func::Atan
      | Func::ParseBool
      |  Func::ParseU8 |  Func::ParseU16 |  Func::ParseU32 |  Func::ParseU64
      |  Func::ParseI8 |  Func::ParseI16 |  Func::ParseI32 |  Func::ParseI64
      |  Func::ParseF32 |  Func::ParseF64
      | Func::ParseOptBool
      |  Func::ParseOptU8 |  Func::ParseOptU16 |  Func::ParseOptU32 |  Func::ParseOptU64
      |  Func::ParseOptI8 |  Func::ParseOptI16 |  Func::ParseOptI32 |  Func::ParseOptI64
      |  Func::ParseOptF32 |  Func::ParseOptF64 => 1,
      Func::Pow | Func::Atan2 => 2,
    }
  }

}

fn parse_fn<'a, E>(input: &'a str) -> IResult<&'a str, Func, E>
  where E: ParseError<&'a str>,
{
  terminated(
    // We have to make group since alt is limited to tuple of ~20 entries
    alt((
      alt((
        value(Func::Abs, tag_no_case("abs")),
        value(Func::Pow, tag_no_case("pow")),
        value(Func::Sqrt, tag_no_case("sqrt")),
        value(Func::Exp, tag_no_case("exp")),
        value(Func::Ln, tag_no_case("ln")),
        value(Func::Log10, tag_no_case("log10")), // must be before 'log'
        value(Func::Ln, tag_no_case("log")),
      )),
      alt((
        value(Func::ToRadians, tag_no_case("to_radians")),
        value(Func::ToDegrees, tag_no_case("to_degrees")),
        value(Func::ToRadians, tag_no_case("to_rad")),
        value(Func::ToDegrees, tag_no_case("to_deg")),
        value(Func::ToRadians, tag_no_case("toradians")),
        value(Func::ToDegrees, tag_no_case("todegrees")),
        value(Func::ToRadians, tag_no_case("torad")),
        value(Func::ToDegrees, tag_no_case("todeg")),
      )),
      alt((
        value(Func::ParseBool, tag_no_case("parseBool")),
        value(Func::ParseU8, tag_no_case("parseU8")),
        value(Func::ParseU16, tag_no_case("parseU16")),
        value(Func::ParseU32, tag_no_case("parseU32")),
        value(Func::ParseU64, tag_no_case("parseU64")),
        value(Func::ParseI8, tag_no_case("parseI8")),
        value(Func::ParseI16, tag_no_case("parseI16")),
        value(Func::ParseI32, tag_no_case("parseI32")),
        value(Func::ParseI64, tag_no_case("parseI64")),
        value(Func::ParseF32, tag_no_case("parseF32")),
        value(Func::ParseF64, tag_no_case("parseF64")),
      )),
      alt((
        value(Func::ParseBool, tag_no_case("parse_bool")),
        value(Func::ParseU8, tag_no_case("parse_u8")),
        value(Func::ParseU16, tag_no_case("parse_u16")),
        value(Func::ParseU32, tag_no_case("parse_u32")),
        value(Func::ParseU64, tag_no_case("parse_u64")),
        value(Func::ParseI8, tag_no_case("parse_i8")),
        value(Func::ParseI16, tag_no_case("parse_i16")),
        value(Func::ParseI32, tag_no_case("parse_i32")),
        value(Func::ParseI64, tag_no_case("parse_i64")),
        value(Func::ParseF32, tag_no_case("parse_f32")),
        value(Func::ParseF64, tag_no_case("parse_f64")),
      )),
      alt((
        value(Func::ParseOptBool, tag_no_case("parseOptBool")),
        value(Func::ParseOptU8, tag_no_case("parseOptU8")),
        value(Func::ParseOptU16, tag_no_case("parseOptU16")),
        value(Func::ParseOptU32, tag_no_case("parseOptU32")),
        value(Func::ParseOptU64, tag_no_case("parseOptU64")),
        value(Func::ParseOptI8, tag_no_case("parseOptI8")),
        value(Func::ParseOptI16, tag_no_case("parseOptI16")),
        value(Func::ParseOptI32, tag_no_case("parseOptI32")),
        value(Func::ParseOptI64, tag_no_case("parseOptI64")),
        value(Func::ParseOptF32, tag_no_case("parseOptF32")),
        value(Func::ParseOptF64, tag_no_case("parseOptF64")),
      )),
      alt((
        value(Func::ParseOptBool, tag_no_case("parse_opt_bool")),
        value(Func::ParseOptU8, tag_no_case("parse_opt_u8")),
        value(Func::ParseOptU16, tag_no_case("parse_opt_u16")),
        value(Func::ParseOptU32, tag_no_case("parse_opt_u32")),
        value(Func::ParseOptU64, tag_no_case("parse_opt_u64")),
        value(Func::ParseOptI8, tag_no_case("parse_opt_i8")),
        value(Func::ParseOptI16, tag_no_case("parse_opt_i16")),
        value(Func::ParseOptI32, tag_no_case("parse_opt_i32")),
        value(Func::ParseOptI64, tag_no_case("parse_opt_i64")),
        value(Func::ParseOptF32, tag_no_case("parse_opt_f32")),
        value(Func::ParseOptF64, tag_no_case("parse_opt_f64")),
      )),
      alt((
        value(Func::Sin, tag_no_case("sin")),
        value(Func::Cos, tag_no_case("cos")),
        value(Func::Tan, tag_no_case("tan")),
        value(Func::Asin, tag_no_case("asin")),
        value(Func::Acos, tag_no_case("acos")),
        value(Func::Atan2, tag_no_case("atan2")), // must be before 'atan' !!
        value(Func::Atan, tag_no_case("atan")),
        value(Func::Asin, tag_no_case("arcsin")),
        value(Func::Acos, tag_no_case("arccos")),
        value(Func::Atan2, tag_no_case("arctan2")),
        value(Func::Atan, tag_no_case("arctan")),
      ))
    )),
    pair(space0, peek(char('('))) // do not consume the '('
  )(input)
}

fn abs_eval(literal: &Literal) -> Result<Literal, String> {
  match literal {
    Literal::I8(v) => Ok(Literal::I8((*v).abs())),
    Literal::I16(v) => Ok(Literal::I16((*v).abs())),
    Literal::I32(v) => Ok(Literal::I32((*v).abs())),
    Literal::I64(v) => Ok(Literal::I64((*v).abs())),
    Literal::F32(v) => Ok(Literal::F32((*v).abs())),
    Literal::F64(v) => Ok(Literal::F64((*v).abs())),
    Literal::Opt(opt) =>
      match opt {
        None => Ok(Literal::Opt(None)),
        Some(l) => abs_eval(l),
      }
    _ => Err(format!("No 'abs' function for type {:?}", &literal))
  }
}


impl<'a> Operator<'a> for Func {
  fn precedence(&self) -> u8 {
    1 // unreachable!()
  }

  fn is_left_associative(&self) -> bool {
    unreachable!()
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    match &self {
      Func::Abs => abs_eval(&stack.pop().unwrap()),
      Func::Sqrt => exec_float_arg(&stack.pop().unwrap(), |f| f.sqrt(), |d| d.sqrt()),
      Func::Exp => exec_float_arg(&stack.pop().unwrap(), |f| f.exp(), |d| d.exp()),
      Func::Ln => exec_float_arg(&stack.pop().unwrap(), |f| f.ln(), |d| d.ln()),
      Func::Log10 => exec_float_arg(&stack.pop().unwrap(), |f| f.log10(), |d| d.log10()),
      Func::ToRadians => exec_float_arg(&stack.pop().unwrap(), |f| f.to_radians(), |d| d.to_radians()),
      Func::ToDegrees => exec_float_arg(&stack.pop().unwrap(), |f| f.to_degrees(), |d| d.to_degrees()),
      Func::Sin => exec_float_arg(&stack.pop().unwrap(), |f| f.sin(), |d| d.sin()),
      Func::Cos => exec_float_arg(&stack.pop().unwrap(), |f| f.cos(), |d| d.cos()),
      Func::Tan => exec_float_arg(&stack.pop().unwrap(), |f| f.tan(), |d| d.tan()),
      Func::Asin => exec_float_arg(&stack.pop().unwrap(), |f| f.asin(), |d| d.asin()),
      Func::Acos => exec_float_arg(&stack.pop().unwrap(), |f| f.acos(), |d| d.acos()),
      Func::Atan => exec_float_arg(&stack.pop().unwrap(), |f| f.atan(), |d| d.atan()),
      Func::ParseBool => exec_parse_arg::<bool>(&stack.pop().unwrap()),
      Func::ParseU8 => exec_parse_arg::<u8>(&stack.pop().unwrap()),
      Func::ParseU16 => exec_parse_arg::<u16>(&stack.pop().unwrap()),
      Func::ParseU32 => exec_parse_arg::<u32>(&stack.pop().unwrap()),
      Func::ParseU64 => exec_parse_arg::<u64>(&stack.pop().unwrap()),
      Func::ParseI8 => exec_parse_arg::<i8>(&stack.pop().unwrap()),
      Func::ParseI16 => exec_parse_arg::<i16>(&stack.pop().unwrap()),
      Func::ParseI32 => exec_parse_arg::<i32>(&stack.pop().unwrap()),
      Func::ParseI64 => exec_parse_arg::<i64>(&stack.pop().unwrap()),
      Func::ParseF32 => exec_parse_arg::<f32>(&stack.pop().unwrap()),
      Func::ParseF64 => exec_parse_arg::<f64>(&stack.pop().unwrap()),
      Func::ParseOptBool => exec_parse_opt_arg::<bool>(&stack.pop().unwrap()),
      Func::ParseOptU8 => exec_parse_opt_arg::<u8>(&stack.pop().unwrap()),
      Func::ParseOptU16 => exec_parse_opt_arg::<u16>(&stack.pop().unwrap()),
      Func::ParseOptU32 => exec_parse_opt_arg::<u32>(&stack.pop().unwrap()),
      Func::ParseOptU64 => exec_parse_opt_arg::<u64>(&stack.pop().unwrap()),
      Func::ParseOptI8 => exec_parse_opt_arg::<i8>(&stack.pop().unwrap()),
      Func::ParseOptI16 => exec_parse_opt_arg::<i16>(&stack.pop().unwrap()),
      Func::ParseOptI32 => exec_parse_opt_arg::<i32>(&stack.pop().unwrap()),
      Func::ParseOptI64 => exec_parse_opt_arg::<i64>(&stack.pop().unwrap()),
      Func::ParseOptF32 => exec_parse_opt_arg::<f32>(&stack.pop().unwrap()),
      Func::ParseOptF64 => exec_parse_opt_arg::<f64>(&stack.pop().unwrap()),
      Func::Pow => {
        let right = stack.pop().unwrap();
        exec_float_args(&stack.pop().unwrap(), &right, |f1, f2| f1.powf(f2), |d1, d2| d1.powf(d2))
      },
      Func::Atan2 => {
        let right = stack.pop().unwrap();
        exec_float_args(&stack.pop().unwrap(), &right, |f1, f2| f1.atan2(f2), |d1, d2| d1.atan2(d2))
      },
    }.map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    let np = self.n_params();
    if np == 1 {
      if let Some(token) = stack.top() {
        if let Token::Literal(literal) = &token {
          let res_literal = match &self {
            // Should have a look here: https://crates.io/crates/conv
            Func::Abs =>
              match literal {
                Literal::I8(v) => Ok(Literal::I8((*v).abs())),
                Literal::I16(v) => Ok(Literal::I16((*v).abs())),
                Literal::I32(v) => Ok(Literal::I32((*v).abs())),
                Literal::I64(v) => Ok(Literal::I64((*v).abs())),
                Literal::F32(v) => Ok(Literal::F32((*v).abs())),
                Literal::F64(v) => Ok(Literal::F64((*v).abs())),
                _ => Err(format!("No 'abs' function for type {:?}", literal))
              },
            Func::Sqrt => exec_float_arg(literal, |f| f.sqrt(), |d| d.sqrt()),
            Func::Exp => exec_float_arg(literal, |f| f.exp(), |d| d.exp()),
            Func::Ln => exec_float_arg(literal, |f| f.ln(), |d| d.ln()),
            Func::Log10 => exec_float_arg(literal, |f| f.log10(), |d| d.log10()),
            Func::ToRadians => exec_float_arg(literal, |f| f.to_radians(), |d| d.to_radians()),
            Func::ToDegrees => exec_float_arg(literal, |f| f.to_degrees(), |d| d.to_degrees()),
            Func::Sin => exec_float_arg(literal, |f| f.sin(), |d| d.sin()),
            Func::Cos => exec_float_arg(literal, |f| f.cos(), |d| d.cos()),
            Func::Tan => exec_float_arg(literal, |f| f.tan(), |d| d.tan()),
            Func::Asin => exec_float_arg(literal, |f| f.asin(), |d| d.asin()),
            Func::Acos => exec_float_arg(literal, |f| f.acos(), |d| d.acos()),
            Func::Atan => exec_float_arg(literal, |f| f.atan(), |d| d.atan()),
            Func::ParseBool => exec_parse_arg::<bool>(literal),
            Func::ParseU8 => exec_parse_arg::<u8>(literal),
            Func::ParseU16 => exec_parse_arg::<u16>(literal),
            Func::ParseU32 => exec_parse_arg::<u32>(literal),
            Func::ParseU64 => exec_parse_arg::<u64>(literal),
            Func::ParseI8 => exec_parse_arg::<i8>(literal),
            Func::ParseI16 => exec_parse_arg::<i16>(literal),
            Func::ParseI32 => exec_parse_arg::<i32>(literal),
            Func::ParseI64 => exec_parse_arg::<i64>(literal),
            Func::ParseF32 => exec_parse_arg::<f32>(literal),
            Func::ParseF64 => exec_parse_arg::<f64>(literal),
            Func::ParseOptBool => exec_parse_opt_arg::<bool>(literal),
            Func::ParseOptU8 => exec_parse_opt_arg::<u8>(literal),
            Func::ParseOptU16 => exec_parse_opt_arg::<u16>(literal),
            Func::ParseOptU32 => exec_parse_opt_arg::<u32>(literal),
            Func::ParseOptU64 => exec_parse_opt_arg::<u64>(literal),
            Func::ParseOptI8 => exec_parse_opt_arg::<i8>(literal),
            Func::ParseOptI16 => exec_parse_opt_arg::<i16>(literal),
            Func::ParseOptI32 => exec_parse_opt_arg::<i32>(literal),
            Func::ParseOptI64 => exec_parse_opt_arg::<i64>(literal),
            Func::ParseOptF32 => exec_parse_opt_arg::<f32>(literal),
            Func::ParseOptF64 => exec_parse_opt_arg::<f64>(literal),
            _ => unreachable!()
          }?;
          stack.pop();
          stack.push(Token::Literal(res_literal));
          Ok(true)
        } else {
          Ok(false)
        }
      } else {
        Err(String::from("Expected: 1 token. Actual: empty stack"))
      }
    } else if np == 2 {
      if let (Some(l_token), Some(r_token)) = (stack.top1().clone(), stack.top().clone()) {
        if let (Token::Literal(l_literal), Token::Literal(r_literal)) = (l_token, r_token) {
          let res_literal = match &self {
            Func::Pow => exec_float_args(&l_literal, &r_literal, |f1, f2| f1.powf(f2), |d1, d2| d1.powf(d2)),
            Func::Atan2 => exec_float_args(&l_literal, &r_literal, |f1, f2| f1.atan2(f2), |d1, d2| d1.atan2(d2)),
            _ => unreachable!()
          }?;
          stack.pop();
          stack.pop();
          stack.push(Token::Literal(res_literal));
          Ok(true)
        } else {
          Ok(false)
        }
      } else {
        Err(String::from("Expected: 2 tokens. Actual: stack too short."))
      }
    } else {
      unreachable!()
    }
  }
}

fn exec_parse_arg<T>(arg: &Literal) -> Result<Literal, String>
  where
    T: FromStr + Into<Literal> + Default
{
  match arg {
    Literal::String(v) => Ok(
      T::from_str(v.as_str()).unwrap_or_default().into()
    ),
    Literal::Opt(opt) =>
      match opt {
        None => Ok(T::default().into()),
        Some(l) => exec_parse_arg::<T>(l),
      }
    _ => Err(format!("Parse. Expected: String or OptString. Actual: {:?}", arg)),
  }
}

fn exec_parse_opt_arg<T>(arg: &Literal) -> Result<Literal, String>
  where
    T: FromStr + Into<Literal> //+ Default
{
  match arg {
    Literal::String(v) => Ok(Literal::Opt(T::from_str(v.as_str()).ok().map(|p| p.into().into()))),
    Literal::Opt(opt) =>
      match opt {
        None => Ok(Literal::Opt(None)),
        Some(l) => exec_parse_opt_arg::<T>(l),
      }
    _ => Err(format!("Parse. Expected: String or OptString. Actual: {:?}", arg)),
  }
}

fn exec_float_arg<F, D>(arg: &Literal, f:  F, d: D) -> Result<Literal, String>
  where
    F: Fn(f32) -> f32,
    D: Fn(f64) -> f64,
{
  match arg {
    Literal::F32(v) => Ok(Literal::F32(f(*v))),
    Literal::F64(v) => Ok(Literal::F64(d(*v))),
    Literal::Opt(opt) =>
      match opt {
        None => Ok(Literal::Opt(None)),
        Some(l) => exec_float_arg(l, f, d),
      }
    _ => Ok(Literal::F64(d(to_f64(arg)?))),
  }
}

fn exec_float_args<F, D>(left: &Literal, right: &Literal, f:  F, d: D) -> Result<Literal, String>
  where
    F: Fn(f32, f32) -> f32,
    D: Fn(f64, f64) -> f64,
{
  match (left, right) {
    (Literal::F32(l), Literal::F32(r)) => Ok(Literal::F32(f(*l, *r))),
    (Literal::F64(l), Literal::F64(r)) => Ok(Literal::F64(d(*l, *r))),
    (Literal::Opt(opt_l), _) =>
      match opt_l {
        None => Ok(Literal::Opt(None)),
        Some(l_l) => exec_float_args(l_l, right, f, d),
      },
    (_, Literal::Opt(opt_r)) =>
      match opt_r {
        None => Ok(Literal::Opt(None)),
        Some(l_r) => exec_float_args(left, l_r, f, d),
      },
    (Literal::F64(l), _) => Ok(Literal::F64(d(*l, to_f64(right)?))),
    (_, Literal::F64(r)) => Ok(Literal::F64(d(to_f64(left)?, *r))),
    (Literal::F32(l), _) => Ok(Literal::F32(f(*l, to_f32(right)?))),
    (_, Literal::F32(r)) => Ok(Literal::F32(f(to_f32(left)?, *r))),
    (_, _) => Ok(Literal::F64(d(to_f64(left)?, to_f64(right)?))),
  }
}

fn to_f32(arg: &Literal) -> Result<f32, String> {
  match arg {
    Literal::U8(v) => Ok((*v) as f32),
    Literal::U16(v) => Ok((*v) as f32),
    Literal::U32(v) => Ok((*v) as f32),
    Literal::U64(v) => Ok((*v) as f32),
    Literal::I8(v) => Ok((*v) as f32),
    Literal::I16(v) => Ok((*v) as f32),
    Literal::I32(v) => Ok((*v) as f32),
    Literal::I64(v) => Ok((*v) as f32),
    _ => Err(format!("Datatype {:?} can't be cast to f32!", arg))
  }
}

fn to_f64(arg: &Literal) -> Result<f64, String> {
  match arg {
    Literal::U8(v) => Ok((*v) as f64),
    Literal::U16(v) => Ok((*v) as f64),
    Literal::U32(v) => Ok((*v) as f64),
    Literal::U64(v) => Ok((*v) as f64),
    Literal::I8(v) => Ok((*v) as f64),
    Literal::I16(v) => Ok((*v) as f64),
    Literal::I32(v) => Ok((*v) as f64),
    Literal::I64(v) => Ok((*v) as f64),
    _ => Err(format!("Datatype {:?} can't be cast to f64!", arg))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use nom::error::VerboseError;

  #[test]
  fn test_func() {
    assert_eq!(Func::parse::<VerboseError<_>>("pow("), Ok(("(", Func::Pow)));
    assert_eq!(Func::parse::<VerboseError<_>>("pow ("), Ok(("(", Func::Pow)));
    assert_eq!(Func::parse::<VerboseError<_>>("pow  ("), Ok(("(", Func::Pow)));
    assert_eq!(Func::parse::<VerboseError<_>>("toRadians ("), Ok(("(", Func::ToRadians)));
  }
}
