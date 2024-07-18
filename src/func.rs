// Generic type func, who now ho many args to take?
// Pass the stack to the apply method??
// - stack of Field or pick Field

use std::{convert::From, str::FromStr};

use nom::{
  branch::alt,
  bytes::complete::tag_no_case,
  character::complete::{char, space0},
  combinator::{peek, value},
  error::ParseError,
  sequence::{pair, terminated},
  IResult,
};

use astrometry::{
  chepoch,
  jname::JNameFmt,
  qty::{coo::Coo, epoch::EpochDiff, pm::PM},
  time::{jd2mjd, julian_epoch2mjd, mjd2jd, mjd2julian_epoch},
};
use cdshealpix::nested::hash;

use super::{fmt::Format, literal::Literal, Operator, Stack, Token};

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
  // Format
  Format,    // fmt('%fmt', arg)
  FormatOpt, // fmtOpt('%fmt', 'null', arg)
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
  JName, // ("format", ra, dec): 1st argument must be a constant (for compiled version)
  //   Hms2deg,
  //   Dms2deg,
  //  Deg2hms,
  //  Deg2dms,
  // - time related
  // mjd2gregorian_year
  // gregorian_year2mjd
  // GregorianCalendar2Mjd
  Mjd2JulianEpoch,
  JulianEpoch2Mjd,
  Jd2Mjd,
  Mjd2Jd,
  // - astrometry
  // Vincency, ?
  Haversine,   // (ra1, dec1, ra2, dec2)
  PmPropagate, // (ra,dec,pmRA,pmDec,epochDiff)
  // PmPropageWithErr,
  // -healpix
  Hpx,
}

impl Func {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, Func, E>
  where
    E: ParseError<&'a str>,
  {
    parse_fn(input)
  }

  pub fn n_params(&self) -> u8 {
    match self {
      Func::Abs
      | Func::Sqrt
      | Func::Exp
      | Func::Ln
      | Func::Log10
      | Func::ToRadians
      | Func::ToDegrees
      | Func::Sin
      | Func::Cos
      | Func::Tan
      | Func::Asin
      | Func::Acos
      | Func::Atan
      | Func::ParseBool
      | Func::ParseU8
      | Func::ParseU16
      | Func::ParseU32
      | Func::ParseU64
      | Func::ParseI8
      | Func::ParseI16
      | Func::ParseI32
      | Func::ParseI64
      | Func::ParseF32
      | Func::ParseF64
      | Func::ParseOptBool
      | Func::ParseOptU8
      | Func::ParseOptU16
      | Func::ParseOptU32
      | Func::ParseOptU64
      | Func::ParseOptI8
      | Func::ParseOptI16
      | Func::ParseOptI32
      | Func::ParseOptI64
      | Func::ParseOptF32
      | Func::ParseOptF64
      | Func::Mjd2JulianEpoch
      | Func::JulianEpoch2Mjd
      | Func::Jd2Mjd
      | Func::Mjd2Jd => 1,
      Func::Pow | Func::Atan2 | Func::Format => 2,
      Func::JName | Func::FormatOpt | Func::Hpx => 3,
      Func::Haversine => 4,   // ra1,dec1,ra2,dec2
      Func::PmPropagate => 5, // ra,dec,pmRA,pmDec,epochDiff
    }
  }
}

fn parse_fn<'a, E>(input: &'a str) -> IResult<&'a str, Func, E>
where
  E: ParseError<&'a str>,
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
        value(Func::FormatOpt, tag_no_case("fmtOpt")),
        value(Func::FormatOpt, tag_no_case("fmt_opt")),
        value(Func::Format, tag_no_case("fmt")), // %0w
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
      )),
      alt((
        value(Func::JName, tag_no_case("jname")),
        value(Func::Hpx, tag_no_case("hpx")),
        value(Func::Haversine, tag_no_case("hav")),
        value(Func::Haversine, tag_no_case("haversine")),
        value(Func::PmPropagate, tag_no_case("pmpropagate")),
        value(Func::PmPropagate, tag_no_case("pm_propagate")),
        // motion_propagate_with_rigorous_pos_err
      )),
      alt((
        value(Func::Jd2Mjd, tag_no_case("jd2mjd")),
        value(Func::Mjd2Jd, tag_no_case("mjd2jd")),
        value(Func::Mjd2JulianEpoch, tag_no_case("mjd2julian_epoch")),
        value(Func::Mjd2JulianEpoch, tag_no_case("mjd2julianepoch")),
        value(Func::Mjd2JulianEpoch, tag_no_case("julian_epoch2mjd")),
        value(Func::Mjd2JulianEpoch, tag_no_case("julianepoch2mjd")),
      )),
    )),
    pair(space0, peek(char('('))), // do not consume the '('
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
    Literal::Opt(opt) => match opt {
      None => Ok(Literal::Opt(None)),
      Some(l) => abs_eval(l),
    },
    _ => Err(format!("No 'abs' function for type {:?}", &literal)),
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
      Func::ToRadians => exec_float_arg(
        &stack.pop().unwrap(),
        |f| f.to_radians(),
        |d| d.to_radians(),
      ),
      Func::ToDegrees => exec_float_arg(
        &stack.pop().unwrap(),
        |f| f.to_degrees(),
        |d| d.to_degrees(),
      ),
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
        // TODO: check if both args are integers to implement power of integers!
        exec_float_args(
          &stack.pop().unwrap(),
          &right,
          |f1, f2| f1.powf(f2),
          |d1, d2| d1.powf(d2),
        )
      }
      Func::Atan2 => {
        let right = stack.pop().unwrap();
        exec_float_args(
          &stack.pop().unwrap(),
          &right,
          |f1, f2| f1.atan2(f2),
          |d1, d2| d1.atan2(d2),
        )
      }
      Func::Format => {
        let val_literal = stack.pop().unwrap();
        let format_str_literal = stack.pop().unwrap();
        let formatter = match format_str_literal {
          Literal::String(format_str) => Format::parse(&format_str).map_err(|e| e.to_string()),
          _ => Err(String::from(
            "Expected String literal at first 'Format(arg1, arg2)' argument.",
          )),
        }?;
        formatter.format(val_literal).map(Literal::String)
      }
      Func::FormatOpt => {
        let val_literal = stack.pop().unwrap();
        let null_literal = stack.pop().unwrap();
        let format_str_literal = stack.pop().unwrap();
        match val_literal {
          Literal::Opt(opt) => match opt {
            None => Ok(null_literal), // We should check that this is a String...
            Some(val_literal) => {
              let formatter = match format_str_literal {
                Literal::String(format_str) => {
                  Format::parse(&format_str).map_err(|e| e.to_string())
                }
                _ => Err(String::from(
                  "Expected String literal at first 'FormatOpt(arg1, arg2, arg3)' argument.",
                )),
              }?;
              formatter.format(*val_literal).map(Literal::String)
            }
          },
          Literal::Null => Ok(null_literal), // For debug purpose only (since when evaluating we know if null or not...
          _ => {
            // For debug purpose only (since when evaluating we know if null or not...
            let formatter = match format_str_literal {
              Literal::String(format_str) => Format::parse(&format_str).map_err(|e| e.to_string()),
              _ => Err(String::from(
                "Expected String literal at first 'FormatOpt(arg1, arg2, arg3)' argument.",
              )),
            }?;
            formatter.format(val_literal).map(Literal::String)
          } // _ => Err(String::from("Optional String literal expected as last 'FormatOpt(arg1, arg2, arg3)' argument.")),
        }
      }
      Func::JName => {
        let dec_deg = stack.pop().unwrap();
        let ra_deg = stack.pop().unwrap();
        let fmt = stack.pop().unwrap();
        jname(&fmt, &ra_deg, &dec_deg)
      }
      Func::Hpx => {
        let dec_deg = stack.pop().unwrap();
        let ra_deg = stack.pop().unwrap();
        let depth = stack.pop().unwrap();
        hpx(&depth, &ra_deg, &dec_deg)
      }
      Func::Jd2Mjd => exec_1arg_f64(&stack.pop().unwrap(), jd2mjd),
      Func::Mjd2Jd => exec_1arg_f64(&stack.pop().unwrap(), mjd2jd),
      Func::Mjd2JulianEpoch => exec_1arg_f64(&stack.pop().unwrap(), mjd2julian_epoch),
      Func::JulianEpoch2Mjd => exec_1arg_f64(&stack.pop().unwrap(), julian_epoch2mjd),
      Func::Haversine => {
        let dec2_rad = stack.pop().unwrap();
        let ra2_rad = stack.pop().unwrap();
        let dec1_rad = stack.pop().unwrap();
        let ra1_rad = stack.pop().unwrap();
        haversine(&ra1_rad, &dec1_rad, &ra2_rad, &dec2_rad)
      }
      Func::PmPropagate => {
        let epoch_diff_yr = stack.pop().unwrap();
        let pmde_mas_per_yr = stack.pop().unwrap();
        let pmra_mas_per_yr = stack.pop().unwrap();
        let de_deg = stack.pop().unwrap();
        let ra_deg = stack.pop().unwrap();
        pm_propagate(
          &ra_deg,
          &de_deg,
          &pmra_mas_per_yr,
          &pmde_mas_per_yr,
          &epoch_diff_yr,
        )
      }
    }
    .map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    let np = self.n_params();
    if np == 1 {
      if let Some(token) = stack.top() {
        if let Token::Literal(literal) = &token {
          let res_literal = match &self {
            // Should have a look here: https://crates.io/crates/conv
            Func::Abs => match literal {
              Literal::I8(v) => Ok(Literal::I8((*v).abs())),
              Literal::I16(v) => Ok(Literal::I16((*v).abs())),
              Literal::I32(v) => Ok(Literal::I32((*v).abs())),
              Literal::I64(v) => Ok(Literal::I64((*v).abs())),
              Literal::F32(v) => Ok(Literal::F32((*v).abs())),
              Literal::F64(v) => Ok(Literal::F64((*v).abs())),
              _ => Err(format!("No 'abs' function for type {:?}", literal)),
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
            Func::Jd2Mjd => exec_1arg_f64(literal, jd2mjd),
            Func::Mjd2Jd => exec_1arg_f64(literal, mjd2jd),
            Func::Mjd2JulianEpoch => exec_1arg_f64(literal, mjd2julian_epoch),
            Func::JulianEpoch2Mjd => exec_1arg_f64(literal, julian_epoch2mjd),
            _ => unreachable!(),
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
            Func::Pow => exec_float_args(
              &l_literal,
              &r_literal,
              |f1, f2| f1.powf(f2),
              |d1, d2| d1.powf(d2),
            ),
            Func::Atan2 => exec_float_args(
              &l_literal,
              &r_literal,
              |f1, f2| f1.atan2(f2),
              |d1, d2| d1.atan2(d2),
            ),
            Func::Format => {
              let formatter = match l_literal {
                Literal::String(format_str) => {
                  Format::parse(&format_str).map_err(|e| e.to_string())
                }
                _ => Err(String::from(
                  "Expected String literal at first 'Format(arg1, arg2)' argument.",
                )),
              }?;
              formatter.format(r_literal).map(Literal::String)
            }
            _ => unreachable!(),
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
    } else if np == 3 {
      if let (Some(t1), Some(t2), Some(t3)) = (
        stack.topn(2).clone(),
        stack.top1().clone(),
        stack.top().clone(),
      ) {
        if let (Token::Literal(l1), Token::Literal(l2), Token::Literal(l3)) = (t1, t2, t3) {
          let res_literal = match &self {
            Func::JName => jname(&l1, &l2, &l3),
            Func::FormatOpt => {
              let val_literal = l3;
              let null_literal = l2;
              let format_str_literal = l1;
              match val_literal {
                Literal::Null => Ok(null_literal),
                Literal::Opt(opt) => {
                  match opt {
                    None => Ok(null_literal), // We should check that this is a String...
                    Some(val_literal) => {
                      let formatter = match format_str_literal {
                        Literal::String(format_str) => Format::parse(&format_str).map_err(|e| e.to_string()),
                        _ => Err(String::from("Expected String literal at first 'FormatOpt(arg1, arg2, arg3)' argument.")),
                      }?;
                      formatter.format(*val_literal).map(Literal::String)
                    }
                  }
                }
                _ => {
                  let formatter = match format_str_literal {
                    Literal::String(format_str) => {
                      Format::parse(&format_str).map_err(|e| e.to_string())
                    }
                    _ => Err(String::from(
                      "Expected String literal at first 'FormatOpt(arg1, arg2, arg3)' argument.",
                    )),
                  }?;
                  formatter.format(val_literal).map(Literal::String)
                }
              }
            }
            _ => unreachable!(),
          }?;
          stack.popn(3);
          stack.push(Token::Literal(res_literal));
          Ok(true)
        } else {
          Ok(false)
        }
      } else {
        Err(String::from("Expected: 2 tokens. Actual: stack too short."))
      }
    } else if np == 4 {
      if let (Some(t1), Some(t2), Some(t3), Some(t4)) = (
        stack.topn(3).clone(),
        stack.topn(2).clone(),
        stack.top1().clone(),
        stack.top().clone(),
      ) {
        if let (Token::Literal(l1), Token::Literal(l2), Token::Literal(l3), Token::Literal(l4)) =
          (t1, t2, t3, t4)
        {
          let res_literal = match &self {
            Func::Haversine => haversine(&l1, &l2, &l3, &l4),
            _ => unreachable!(),
          }?;
          stack.popn(4);
          stack.push(Token::Literal(res_literal));
          Ok(true)
        } else {
          Ok(false)
        }
      } else {
        Err(String::from("Expected: 4 tokens. Actual: stack too short."))
      }
    } else if np == 5 {
      if let (Some(t1), Some(t2), Some(t3), Some(t4), Some(t5)) = (
        stack.topn(4).clone(),
        stack.topn(3).clone(),
        stack.topn(2).clone(),
        stack.top1().clone(),
        stack.top().clone(),
      ) {
        if let (
          Token::Literal(l1),
          Token::Literal(l2),
          Token::Literal(l3),
          Token::Literal(l4),
          Token::Literal(l5),
        ) = (t1, t2, t3, t4, t5)
        {
          let res_literal = match &self {
            Func::PmPropagate => pm_propagate(&l1, &l2, &l3, &l4, &l5),
            _ => unreachable!(),
          }?;
          stack.popn(5);
          stack.push(Token::Literal(res_literal));
          Ok(true)
        } else {
          Ok(false)
        }
      } else {
        Err(String::from("Expected: 5 tokens. Actual: stack too short."))
      }
    } else {
      // if reached, then check the self.n_params() method!
      unreachable!()
    }
  }
}

fn exec_parse_arg<T>(arg: &Literal) -> Result<Literal, String>
where
  T: FromStr + Into<Literal> + Default,
{
  match arg {
    Literal::String(v) => Ok(T::from_str(v.as_str()).unwrap_or_default().into()),
    Literal::Opt(opt) => match opt {
      None => Ok(T::default().into()),
      Some(l) => exec_parse_arg::<T>(l),
    },
    _ => Err(format!(
      "Parse. Expected: String or OptString. Actual: {:?}",
      arg
    )),
  }
}

fn exec_parse_opt_arg<T>(arg: &Literal) -> Result<Literal, String>
where
  T: FromStr + Into<Literal>, //+ Default
{
  match arg {
    Literal::String(v) => Ok(Literal::Opt(
      T::from_str(v.as_str()).ok().map(|p| p.into().into()),
    )),
    Literal::Opt(opt) => match opt {
      None => Ok(Literal::Opt(None)),
      Some(l) => exec_parse_opt_arg::<T>(l),
    },
    _ => Err(format!(
      "Parse. Expected: String or OptString. Actual: {:?}",
      arg
    )),
  }
}

fn exec_float_arg<F, D>(arg: &Literal, f: F, d: D) -> Result<Literal, String>
where
  F: Fn(f32) -> f32,
  D: Fn(f64) -> f64,
{
  match arg {
    Literal::F32(v) => Ok(Literal::F32(f(*v))),
    Literal::F64(v) => Ok(Literal::F64(d(*v))),
    Literal::Opt(opt) => match opt {
      None => Ok(Literal::Opt(None)),
      Some(l) => exec_float_arg(l, f, d),
    },
    _ => Ok(Literal::F64(d(to_f64(arg)?))),
  }
}

fn exec_float_args<F, D>(left: &Literal, right: &Literal, f: F, d: D) -> Result<Literal, String>
where
  F: Fn(f32, f32) -> f32,
  D: Fn(f64, f64) -> f64,
{
  match (left, right) {
    (Literal::F32(l), Literal::F32(r)) => Ok(Literal::F32(f(*l, *r))),
    (Literal::F64(l), Literal::F64(r)) => Ok(Literal::F64(d(*l, *r))),
    (Literal::Opt(opt_l), _) => match opt_l {
      None => Ok(Literal::Opt(None)),
      Some(l_l) => exec_float_args(l_l, right, f, d),
    },
    (_, Literal::Opt(opt_r)) => match opt_r {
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

fn exec_1arg_f64<D>(arg: &Literal, d: D) -> Result<Literal, String>
where
  D: Fn(f64) -> f64,
{
  match arg {
    Literal::F32(v) => Ok(Literal::F64(d(*v as f64))),
    Literal::F64(v) => Ok(Literal::F64(d(*v))),
    Literal::Opt(opt) => match opt {
      None => Ok(Literal::Opt(None)),
      Some(l) => exec_1arg_f64(l, d),
    },
    _ => Ok(Literal::F64(d(to_f64(arg)?))),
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
    _ => Err(format!("Datatype {:?} can't be cast to f32!", arg)),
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
    _ => Err(format!("Datatype {:?} can't be cast to f64!", arg)),
  }
}

fn get_opt_u8(arg: &Literal) -> Result<Option<u8>, String> {
  match arg {
    Literal::U8(v) => Ok(Some(*v)),
    Literal::U16(v) => Ok(Some((*v) as u8)),
    Literal::U32(v) => Ok(Some((*v) as u8)),
    Literal::U64(v) => Ok(Some((*v) as u8)),
    Literal::I8(v) => Ok(Some((*v) as u8)),
    Literal::I16(v) => Ok(Some((*v) as u8)),
    Literal::I32(v) => Ok(Some((*v) as u8)),
    Literal::I64(v) => Ok(Some((*v) as u8)),
    Literal::F32(v) => Ok(Some((*v) as u8)),
    Literal::F64(v) => Ok(Some((*v) as u8)),
    Literal::Opt(opt) => match opt {
      Some(l) => get_opt_u8(l),
      None => Ok(None),
    },
    _ => Err(format!("Datatype {:?} can't be cast to f64!", arg)),
  }
}

fn get_opt_f64(arg: &Literal) -> Result<Option<f64>, String> {
  match arg {
    Literal::U8(v) => Ok(Some((*v) as f64)),
    Literal::U16(v) => Ok(Some((*v) as f64)),
    Literal::U32(v) => Ok(Some((*v) as f64)),
    Literal::U64(v) => Ok(Some((*v) as f64)),
    Literal::I8(v) => Ok(Some((*v) as f64)),
    Literal::I16(v) => Ok(Some((*v) as f64)),
    Literal::I32(v) => Ok(Some((*v) as f64)),
    Literal::I64(v) => Ok(Some((*v) as f64)),
    Literal::F32(v) => Ok(Some((*v) as f64)),
    Literal::F64(v) => Ok(Some(*v)),
    Literal::Opt(opt) => match opt {
      Some(l) => get_opt_f64(l),
      None => Ok(None),
    },
    _ => Err(format!("Datatype {:?} can't be cast to f64!", arg)),
  }
}

// Astrometrical functions

/*pub fn mjd2jd(mjd: f64) -> f64 {
  mjd + 2400000.5
}

pub fn jd2mjd(jd: f64) -> f64 {
  jd - 2400000.5
}

/// Julian Year = 365.25 days of 86400 seconds.
pub fn j2000jd() -> f64 {
  2451545.0
}
=> 2000.0 in MJD = 51544.5
*/

/*
pub fn epoch2mjd(epoch_in_seconds_since_1970: f64) -> f64 {
  epoch_in_year / 86400.0 + 40587
}
*/

pub fn jname(fmt: &Literal, ra_deg: &Literal, dec_deg: &Literal) -> Result<Literal, String> {
  // fmt.to_string ok since Literal implements Display
  let jnfmt = JNameFmt::from_str(&fmt.to_string()).map_err(|e| e.to_string())?;
  match (get_opt_f64(ra_deg)?, get_opt_f64(dec_deg)?) {
    (Some(ra_deg), Some(dec_deg)) => Ok(Literal::String(jnfmt.to_str(ra_deg, dec_deg))),
    _ => Ok(Literal::Opt(None)),
  }
}

pub fn hpx(depth: &Literal, ra_deg: &Literal, dec_deg: &Literal) -> Result<Literal, String> {
  // fmt.to_string ok since Literal implements Display
  get_opt_u8(depth).and_then(|depth_opt| match depth_opt {
    Some(depth) => match (get_opt_f64(ra_deg)?, get_opt_f64(dec_deg)?) {
      (Some(ra_deg), Some(dec_deg)) => Ok(Literal::U64(hash(
        depth,
        ra_deg.to_radians(),
        dec_deg.to_radians(),
      ))),
      _ => Ok(Literal::Opt(None)),
    },
    None => Ok(Literal::Opt(None)),
  })
}

fn haversine(
  ra1_deg: &Literal,
  dec1_deg: &Literal,
  ra2_deg: &Literal,
  dec2_deg: &Literal,
) -> Result<Literal, String> {
  let ra1_deg = get_opt_f64(ra1_deg)?;
  let dec1_deg = get_opt_f64(dec1_deg)?;
  let ra2_deg = get_opt_f64(ra2_deg)?;
  let dec2_deg = get_opt_f64(dec2_deg)?;
  match (ra1_deg, dec1_deg, ra2_deg, dec2_deg) {
    (Some(ra1_deg), Some(dec1_deg), Some(ra2_deg), Some(dec2_deg)) => Ok(Literal::F64(
      haversine_dist_deg(ra1_deg, dec1_deg, ra2_deg, dec2_deg),
    )),
    _ => Ok(Literal::Opt(None)),
  }
}

pub fn haversine_dist_deg(
  p1_lon_deg: f64,
  p1_lat_deg: f64,
  p2_lon_deg: f64,
  p2_lat_deg: f64,
) -> f64 {
  haversine_dist(
    p1_lon_deg.to_radians(),
    p1_lat_deg.to_radians(),
    p2_lon_deg.to_radians(),
    p2_lat_deg.to_radians(),
  )
}

pub fn haversine_dist(p1_lon: f64, p1_lat: f64, p2_lon: f64, p2_lat: f64) -> f64 {
  let shs = squared_half_segment(p2_lon - p1_lon, p2_lat - p1_lat, p1_lat.cos(), p2_lat.cos());
  sphe_dist(shs)
}

/// Returns the angular distance corresponding to the given squared half great-circle arc segment
fn sphe_dist(squared_half_segment: f64) -> f64 {
  2.0 * squared_half_segment.sqrt().asin()
}
/// Returns `(s/2)^2` with `s` the segment (i.e. the Euclidean distance) between
/// the two given points  `P1` and `P2` on the unit-sphere.
/// We recall that `s = 2 sin(ad/2)` with `ad` the angular distance between the two points.
/// # Input
/// - `dlon` the longitude difference, i.e. (P2.lon - P1.lon), in radians
/// - `dlat` the latitude difference, i.e. (P2.lat - P1.lat), in radians
/// - `cos_lat1` cosine of the latitude of the first point
/// - `cos_lat2` cosine of the latitude of the second point
fn squared_half_segment(dlon: f64, dlat: f64, cos_lat1: f64, cos_lat2: f64) -> f64 {
  (0.5 * dlat).sin().powi(2) + cos_lat1 * cos_lat2 * (0.5 * dlon).sin().powi(2)
}

fn pm_propagate(
  ra_deg: &Literal,
  de_deg: &Literal,
  pmra_mas_per_yr: &Literal,
  pmdec_mas_per_yr: &Literal,
  delta_epoch_yr: &Literal,
) -> Result<Literal, String> {
  let ra_deg = get_opt_f64(ra_deg)?;
  let de_deg = get_opt_f64(de_deg)?;
  let pmra_mas_yr = get_opt_f64(pmra_mas_per_yr)?;
  let pmdec_mas_yr = get_opt_f64(pmdec_mas_per_yr)?;
  let delta_epoch_yr = get_opt_f64(delta_epoch_yr)?;
  match (ra_deg, de_deg, pmra_mas_yr, pmdec_mas_yr, delta_epoch_yr) {
    (Some(ra_deg), Some(de_deg), Some(pmra_mas_yr), Some(pmdec_mas_yr), Some(delta_epoch_yr)) => {
      Ok(Literal::Array2xF64(pm_propagate_usual_units(
        ra_deg,
        de_deg,
        pmra_mas_yr,
        pmdec_mas_yr,
        delta_epoch_yr,
      )))
    }
    _ => Ok(Literal::Opt(None)),
  }
}

pub fn pm_propagate_usual_units(
  ra_deg: f64,
  de_deg: f64,
  pmra_mas_per_yr: f64,
  pmdec_mas_per_yr: f64,
  delta_epoch_yr: f64,
) -> [f64; 2] {
  let coo = Coo::from_deg(ra_deg, de_deg);
  let pm = PM::from_mas_per_year(pmra_mas_per_yr, pmdec_mas_per_yr);
  let epoch_diff = EpochDiff(delta_epoch_yr);
  let new_coo = chepoch::pm_propagate(&coo, &pm, epoch_diff);
  [new_coo.lon.to_degrees(), new_coo.lat.to_degrees()]
}

#[cfg(test)]
mod tests {
  use super::*;
  use nom::error::VerboseError;

  #[test]
  fn test_func() {
    assert_eq!(Func::parse::<VerboseError<_>>("pow("), Ok(("(", Func::Pow)));
    assert_eq!(
      Func::parse::<VerboseError<_>>("pow ("),
      Ok(("(", Func::Pow))
    );
    assert_eq!(
      Func::parse::<VerboseError<_>>("pow  ("),
      Ok(("(", Func::Pow))
    );
    assert_eq!(
      Func::parse::<VerboseError<_>>("toRadians ("),
      Ok(("(", Func::ToRadians))
    );
  }
}
