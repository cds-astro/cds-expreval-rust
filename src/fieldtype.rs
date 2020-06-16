use nom::IResult;
use nom::error::ParseError;
use nom::branch::alt;

use super::literal::Literal;

// Used e.g. in Cast operation
#[derive(Debug, PartialEq)]
pub enum FieldType {
  Null,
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
  Opt(Box<FieldType>),
  Array(Box<FieldType>),
}

/*
fn parse_type<'a, E>(input: &'a str) -> IResult<&'a str, Literal, E>
  where E: ParseError<&'a str>,
{
  // The order matters:
  // - float before uint before int
  alt((
    parse_null(),
    parse_bool(),
    parse_char(),
    parse_string,
    parse_float(),
    value(Literal::F64(2.0 * std::f64::consts::PI/*std::f64::consts::TAU*/), tag_no_case("2pi")),
    parse_uint(),
    parse_int(),
    value(Literal::F64(std::f64::consts::PI), tag_no_case("pi")),
    value(Literal::F64(2.0 * std::f64::consts::PI/*std::f64::consts::TAU*/), tag_no_case("tau")),
    value(Literal::F64(std::f64::consts::E), tag_no_case("e")),
    value(Literal::F64(std::f64::consts::SQRT_2), tag_no_case("sqrt(2)")),
    value(Literal::F64(std::f64::consts::LN_2), tag_no_case("ln(2)")),
    value(Literal::F64(std::f64::consts::LN_10), tag_no_case("ln(10)")),
    value(Literal::F64(std::f64::consts::FRAC_PI_2), tag_no_case("pi/2")),
    value(Literal::F64(std::f64::consts::FRAC_PI_3), tag_no_case("pi/3")),
    value(Literal::F64(std::f64::consts::FRAC_PI_4), tag_no_case("pi/4")),
    value(Literal::F64(std::f64::consts::FRAC_PI_6), tag_no_case("pi/6")),
    value(Literal::F64(std::f64::consts::FRAC_PI_8), tag_no_case("pi/8")),
  ))(input)
}

*/
