use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::num::ParseIntError;

use super::literal::Literal;

// See https://doc.rust-lang.org/std/fmt/index.html

#[derive(Debug)]
pub enum ParseError {
  ParseFmtError(String),
  //ParseBoolInFmtError(String),
  //ParseIntInFmtError(ParseIntError),
  //ParseBoolError(String),
  ParseIntError(ParseIntError),
  //ParseFloatError(ParseFloatError),
  //Utf8Error(Utf8Error),
}

impl Error for ParseError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      //ParseError::ParseIntInFmtError(ref e) => Some(e),
      ParseError::ParseIntError(ref e) => Some(e),
      //ParseError::ParseFloatError(ref e) => Some(e),
      //ParseError::Utf8Error(ref e) => Some(e),
      _ => None,
    }
  }
}

impl Display for ParseError {
  fn fmt(&self, fmt: &mut Formatter<'_>) -> fmt::Result {
    match &self {
      ParseError::ParseFmtError(s) => write!(fmt, "Parse format error: {}", s),
      //ParseError::ParseBoolInFmtError(s) => write!(fmt, "Parse format error: {}", s),
      //ParseError::ParseIntInFmtError(e) => write!(fmt, "Parse int error: {}", e),
      //ParseError::ParseBoolError(s) => write!(fmt, "Parse format error: {}", s),
      ParseError::ParseIntError(e) => write!(fmt, "Parse Int error: {}", e),
      //ParseError::ParseFloatError(e) => write!(fmt, "Parse Float error: {}", e),
      //ParseError::Utf8Error(e) => write!(fmt, "Parse int error: {}", e),
    }
  }
}

pub(self) fn parse_width(s: &str) -> Result<Option<u8>, ParseError> {
  if s.is_empty() {
    Ok(None)
  } else {
    s.parse::<u8>()
      .map(|v| Some(v))
      .map_err(ParseError::ParseIntError)
  }
}

// '' / '.prec' / 'width.prec'
pub(self) fn parse_width_and_prec(s: &str) -> Result<(Option<u8>, Option<u8>), ParseError> {
  match s.split_once(".") {
    None if s.is_empty() => Ok((None, None)),
    // None => Err(ParseError::ParseFmtError(format!("No '.' found in {}", s))),
    None => Ok((parse_width(s)?, None)),
    Some((width, prec)) => Ok((parse_width(width)?, parse_width(prec)?)),
  }
}

pub(super) mod bool;
pub(super) mod float;
pub(super) mod int;
pub(super) mod string;

use float::FloatFormat;
use int::IntFormat;

pub enum Format {
  IntFormat(IntFormat),
  FloatFormat(FloatFormat),
}

impl Format {
  pub fn parse(format_str: &str) -> Result<Self, ParseError> {
    let bytes = format_str.as_bytes();
    match bytes {
      [b'%', .., b'd']
      | [b'%', .., b'b']
      | [b'%', .., b'o']
      | [b'%', .., b'x']
      | [b'%', .., b'X'] => IntFormat::parse(format_str).map(Format::IntFormat),
      [b'%', .., b'f']
      | [b'%', .., b'e']
      | [b'%', .., b'E']
      | [b'%', .., b'g']
      | [b'%', .., b'G'] => FloatFormat::parse(format_str).map(Format::FloatFormat),
      _ => Err(ParseError::ParseFmtError(format!(
        "Format '{}' must start with '%' and end with one of [dboxXfeEgG].",
        format_str
      ))),
    }
  }

  pub fn format(&self, literal: Literal) -> Result<String, String> {
    match &self {
      Format::IntFormat(int_fmt) => match literal {
        Literal::U8(v) => Ok(int_fmt.format(v)),
        Literal::U16(v) => Ok(int_fmt.format(v)),
        Literal::U32(v) => Ok(int_fmt.format(v)),
        Literal::U64(v) => Ok(int_fmt.format(v)),
        Literal::I8(v) => Ok(int_fmt.format(v)),
        Literal::I16(v) => Ok(int_fmt.format(v)),
        Literal::I32(v) => Ok(int_fmt.format(v)),
        Literal::I64(v) => Ok(int_fmt.format(v)),
        _ => Err(format!(
          "Expected literal of type integer instead of type {:?}",
          literal
        )),
      },
      Format::FloatFormat(float_fmt) => match literal {
        Literal::F32(v) => Ok(float_fmt.format(v)),
        Literal::F64(v) => Ok(float_fmt.format(v)),
        _ => Err(format!(
          "Expected literal of type float instead of type {:?}",
          literal
        )),
      },
    }
  }
}
