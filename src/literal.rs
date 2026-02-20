use std::{borrow::Cow, cmp::Ordering, convert::From, str};

use nom::{
  branch::alt,
  bytes::complete::{tag, tag_no_case, take},
  character::complete::{alpha1, char},
  combinator::{cut, map, map_res, not, opt, peek, recognize, value},
  error::{context, ErrorKind, ParseError},
  lib::std::ops::{RangeFrom, RangeTo},
  sequence::{pair, preceded, terminated, tuple},
  AsBytes, AsChar, Compare, IResult, InputIter, InputLength, InputTake, InputTakeAtPosition,
  Offset, Slice,
};

use super::{arithmetic_op::ArithmeticOperator, fieldtype::FieldType};

// C.f: https://github.com/ms705/nom-sql/blob/master/src/common.rs#L92

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Literal {
  Null,       // null
  Bool(bool), // true/false
  Char(char), // 'C'
  U8(u8),
  U16(u16),
  U32(u32),
  U64(u64),
  I8(i8),
  I16(i16),
  I32(i32),
  I64(i64),
  F32(f32),
  F64(f64),
  String(String), // "String"
  Opt(Option<Box<Literal>>),
  Array2xF64([f64; 2]),
  // Array() ??  // [,,,] ? So far only used in fonction output?
}

impl Eq for Literal {}

impl Ord for Literal {
  fn cmp(&self, other: &Self) -> Ordering {
    // WARNING: IT MEANS THAT WE MUST HAVE FILTERED NAN/+-INF BEFORE CALLING THIS!!
    // USING if_finite
    self.partial_cmp(other).unwrap()
  }
}

// Macro made to implement From type on Literal
macro_rules! impl_from {
  ($value:path, $t:ty) => {
    impl From<Literal> for $t {
      fn from(literal: Literal) -> Self {
        match literal {
          $value(v) => v,
          _ => panic!(
            "Called `From<Literal> for {}` on {}",
            std::any::type_name::<$t>(),
            std::any::type_name::<Self>()
          ),
        }
      }
    }
    impl From<&Literal> for $t {
      fn from(literal: &Literal) -> Self {
        match literal {
          $value(v) => v.clone(),
          _ => panic!(
            "Called `From<&Literal> for {}` on {}",
            std::any::type_name::<$t>(),
            std::any::type_name::<Self>()
          ),
        }
      }
    }
    impl From<$t> for Literal {
      fn from(v: $t) -> Self {
        $value(v)
      }
    }
  };
}

impl_from!(Literal::Bool, bool);
impl_from!(Literal::Char, char);
impl_from!(Literal::U8, u8);
impl_from!(Literal::U16, u16);
impl_from!(Literal::U32, u32);
impl_from!(Literal::U64, u64);
impl_from!(Literal::I8, i8);
impl_from!(Literal::I16, i16);
impl_from!(Literal::I32, i32);
impl_from!(Literal::I64, i64);
impl_from!(Literal::F32, f32);
impl_from!(Literal::F64, f64);
impl_from!(Literal::String, String);
// Option<Literal> ?

macro_rules! cast_fn {
  ($fname:ident, $t:ty, $sel:ident) => {
    pub fn $fname(&$sel) -> Result<Literal, String> {
      match $sel {
        Literal::Bool(v) => Ok((*v as u8 as $t).into()),
        Literal::Char(v) => Ok((*v as u32 as $t).into()),
        Literal::U8(v) => Ok((*v as $t).into()),
        Literal::U16(v) => Ok((*v as $t).into()),
        Literal::U32(v) => Ok((*v as $t).into()),
        Literal::U64(v) => Ok((*v as $t).into()),
        Literal::I8(v) => Ok((*v as $t).into()),
        Literal::I16(v) => Ok((*v as $t).into()),
        Literal::I32(v) => Ok((*v as $t).into()),
        Literal::I64(v) => Ok((*v as $t).into()),
        Literal::F32(v) => Ok((*v as $t).into()),
        Literal::F64(v) => Ok((*v as $t).into()),
        Literal::Opt(opt) =>
          Ok(Literal::Opt(
            opt.as_ref()
              .map(|l| l.$fname().map(Box::new))
              .transpose()?
          )),
        _ => Err(format!("Datatype {:?} can't be cast to {}!", &$sel, std::any::type_name::<$t>()))
      }
    }
  };
}

// Improve casts using the `cast` crate: https://crates.io/crates/cast ?
impl Literal {
  pub fn is_finite(&self) -> bool {
    match self {
      Literal::F32(f) => f.is_finite(),
      Literal::F64(d) => d.is_finite(),
      _ => true,
    }
  }

  pub fn is_null(&self) -> bool {
    match self {
      Literal::Opt(opt) => opt.is_none(),
      _ => false,
    }
  }

  /// If the literal is an `Option` containing `None`, the returned type is `Null`.
  pub fn get_type(&self) -> FieldType {
    match self {
      Literal::Null => FieldType::Null,
      Literal::Bool(_) => FieldType::Bool,
      Literal::Char(_) => FieldType::Char,
      Literal::U8(_) => FieldType::U8,
      Literal::U16(_) => FieldType::U16,
      Literal::U32(_) => FieldType::U32,
      Literal::U64(_) => FieldType::U64,
      Literal::I8(_) => FieldType::I8,
      Literal::I16(_) => FieldType::I16,
      Literal::I32(_) => FieldType::I32,
      Literal::I64(_) => FieldType::I64,
      Literal::F32(_) => FieldType::F32,
      Literal::F64(_) => FieldType::F64,
      Literal::String(_) => FieldType::String,
      Literal::Opt(opt) => FieldType::Opt(
        match opt {
          None => FieldType::Null,
          Some(l) => l.get_type(),
        }
        .into(),
      ),
      Literal::Array2xF64(_) => FieldType::Array {
        len: 2,
        atype: Box::new(FieldType::F64),
      },
    }
  }

  pub fn get_default(field_type: &FieldType) -> Literal {
    match field_type {
      FieldType::Null => Literal::Null,
      FieldType::Bool => Literal::Bool(Default::default()),
      FieldType::Char => Literal::Char(Default::default()),
      FieldType::U8 => Literal::U8(Default::default()),
      FieldType::U16 => Literal::U16(Default::default()),
      FieldType::U32 => Literal::U32(Default::default()),
      FieldType::U64 => Literal::U64(Default::default()),
      FieldType::I8 => Literal::I8(Default::default()),
      FieldType::I16 => Literal::I16(Default::default()),
      FieldType::I32 => Literal::I32(Default::default()),
      FieldType::I64 => Literal::I64(Default::default()),
      FieldType::F32 => Literal::F32(Default::default()),
      FieldType::F64 => Literal::F64(Default::default()),
      FieldType::String => Literal::String(Default::default()),
      FieldType::Opt(opt_type) => Literal::Opt(Some(Literal::get_default(opt_type).into())),
      FieldType::Array { len: 2, atype } => match atype.as_ref() {
        FieldType::F64 => Literal::Array2xF64(Default::default()),
        _ => todo!(),
      },
      FieldType::Array { len: _, atype: _ } => todo!(),
    }
  }

  pub fn replace(&mut self, value: Literal) -> Literal {
    std::mem::replace(self, value)
  }

  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, Literal, E>
  where
    E: ParseError<&'a str>,
  {
    parse_literal(input)
  }

  pub fn add(&self, other: &Literal) -> Result<Literal, String> {
    ArithmeticOperator::Add.literal_apply(self, other)
  }

  pub fn div(&self, other: &Literal) -> Result<Literal, String> {
    ArithmeticOperator::Div.literal_apply(self, other)
  }

  /*pub fn to_none(&self) -> Result<Literal, String> {
    match self {
      Literal::Null => Ok(Literal::Null),
      Literal::Opt(l) =>
      match l {
        FieldType::Bool => Literal::Bool(Default::default()),
        FieldType::Char => Literal::Char(Default::default()),
        FieldType::U8 => Literal::U8(Default::default()),
        FieldType::U16 => Literal::U16(Default::default()),
        FieldType::U32 => Literal::U32(Default::default()),
        FieldType::U64 => Literal::U64(Default::default()),
        FieldType::I8 => Literal::I8(Default::default()),
        FieldType::I16 => Literal::I16(Default::default()),
        FieldType::I32 => Literal::I32(Default::default()),
        FieldType::I64 => Literal::I64(Default::default()),
        FieldType::F32 => Literal::F32(Default::default()),
        FieldType::F64 => Literal::F64(Default::default()),
        FieldType::String => Literal::String(Default::default()),
      }
      _ => String::from("Non optional can't be tansformed in None!"),
    }
  }*/

  pub fn to_u16(&self) -> Result<u16, String> {
    match self {
      Literal::U8(v) => Ok((*v) as u16),
      Literal::U16(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_u32(&self) -> Result<u32, String> {
    match self {
      Literal::U8(v) => Ok((*v) as u32),
      Literal::U16(v) => Ok((*v) as u32),
      Literal::U32(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_u64(&self) -> Result<u64, String> {
    match self {
      Literal::U8(v) => Ok((*v) as u64),
      Literal::U16(v) => Ok((*v) as u64),
      Literal::U32(v) => Ok((*v) as u64),
      Literal::U64(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_i16(&self) -> Result<i16, String> {
    match self {
      Literal::U8(v) => Ok((*v) as i16),
      Literal::U16(v) => Ok((*v) as i16), // not necessarily safe
      Literal::I8(v) => Ok((*v) as i16),
      Literal::I16(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_i32(&self) -> Result<i32, String> {
    match self {
      Literal::U8(v) => Ok((*v) as i32),
      Literal::U16(v) => Ok((*v) as i32),
      Literal::U32(v) => Ok((*v) as i32), // not necessarily safe
      Literal::I8(v) => Ok((*v) as i32),
      Literal::I16(v) => Ok((*v) as i32),
      Literal::I32(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_i64(&self) -> Result<i64, String> {
    match self {
      Literal::U8(v) => Ok((*v) as i64),
      Literal::U16(v) => Ok((*v) as i64),
      Literal::U32(v) => Ok((*v) as i64),
      Literal::U64(v) => Ok((*v) as i64), // not necessarily safe
      Literal::I8(v) => Ok((*v) as i64),
      Literal::I16(v) => Ok((*v) as i64),
      Literal::I32(v) => Ok((*v) as i64),
      Literal::I64(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to i64!", &self)),
    }
  }

  pub fn to_f32(&self) -> Result<f32, String> {
    match self {
      Literal::U8(v) => Ok((*v) as f32),
      Literal::U16(v) => Ok((*v) as f32),
      Literal::U32(v) => Ok((*v) as f32),
      Literal::U64(v) => Ok((*v) as f32), // not necessarily safe
      Literal::I8(v) => Ok((*v) as f32),
      Literal::I16(v) => Ok((*v) as f32),
      Literal::I32(v) => Ok((*v) as f32),
      Literal::I64(v) => Ok((*v) as f32), // not necessarily safe
      Literal::F32(v) => Ok(*v),          // not necessarily safe
      _ => Err(format!("Datatype {:?} can't be cast to f32!", &self)),
    }
  }

  pub fn to_f64(&self) -> Result<f64, String> {
    match self {
      Literal::U8(v) => Ok((*v) as f64),
      Literal::U16(v) => Ok((*v) as f64),
      Literal::U32(v) => Ok((*v) as f64),
      Literal::U64(v) => Ok((*v) as f64),
      Literal::I8(v) => Ok((*v) as f64),
      Literal::I16(v) => Ok((*v) as f64),
      Literal::I32(v) => Ok((*v) as f64),
      Literal::I64(v) => Ok((*v) as f64),
      Literal::F32(v) => Ok((*v) as f64),
      Literal::F64(v) => Ok(*v),
      _ => Err(format!("Datatype {:?} can't be cast to f64!", &self)),
    }
  }

  pub fn as_bool(&self) -> Result<Literal, String> {
    match self {
      Literal::Bool(v) => Ok((*v).into()),
      Literal::Char(v) => Ok((*v != 'F').into()),
      Literal::U8(v) => Ok((*v != 0).into()),
      Literal::U16(v) => Ok((*v != 0).into()),
      Literal::U32(v) => Ok((*v != 0).into()),
      Literal::U64(v) => Ok((*v != 0).into()),
      Literal::I8(v) => Ok((*v != 0).into()),
      Literal::I16(v) => Ok((*v != 0).into()),
      Literal::I32(v) => Ok((*v != 0).into()),
      Literal::I64(v) => Ok((*v != 0).into()),
      Literal::Opt(opt) => Ok(Literal::Opt(
        opt
          .as_ref()
          .map(|l| l.as_bool().map(Box::new))
          .transpose()?,
      )),
      _ => Err(format!("Datatype {:?} can't be cast to Boolean!", &self)),
    }
  }
  pub fn as_char(&self) -> Result<Literal, String> {
    match self {
      Literal::Bool(v) => Ok((if *v { 'T' } else { 'F' }).into()),
      Literal::Char(v) => Ok((*v).into()),
      Literal::U8(v) => Ok(((*v) as char).into()),
      //Literal::U16(v) => Ok(((*v) as char).into()),
      //Literal::U32(v) => Ok(((*v) as char).into()), look at https://doc.rust-lang.org/std/char/fn.from_u32.html
      //Literal::U64(v) => Ok(((*v) as char).into()),
      Literal::Opt(opt) => Ok(Literal::Opt(
        opt
          .as_ref()
          .map(|l| l.as_char().map(Box::new))
          .transpose()?,
      )),
      _ => Err(format!("Datatype {:?} can't be cast to Character!", &self)),
    }
  }
  cast_fn!(as_u8, u8, self);
  cast_fn!(as_u16, u16, self);
  cast_fn!(as_u32, u32, self);
  cast_fn!(as_u64, u64, self);
  cast_fn!(as_i8, i8, self);
  cast_fn!(as_i16, i16, self);
  cast_fn!(as_i32, i32, self);
  cast_fn!(as_i64, i64, self);
  cast_fn!(as_f32, f32, self);
  cast_fn!(as_f64, f64, self);
  pub fn as_string(&self) -> Result<Literal, String> {
    match self {
      Literal::Bool(v) => Ok((*v).to_string().into()), // or format!("{}", v).into()
      Literal::Char(v) => Ok((*v).to_string().into()),
      Literal::U8(v) => Ok((*v).to_string().into()),
      Literal::U16(v) => Ok((*v).to_string().into()),
      Literal::U32(v) => Ok((*v).to_string().into()),
      Literal::U64(v) => Ok((*v).to_string().into()),
      Literal::I8(v) => Ok((*v).to_string().into()),
      Literal::I16(v) => Ok((*v).to_string().into()),
      Literal::I32(v) => Ok((*v).to_string().into()),
      Literal::I64(v) => Ok((*v).to_string().into()),
      Literal::F32(v) => Ok((*v).to_string().into()),
      Literal::F64(v) => Ok((*v).to_string().into()),
      Literal::String(v) => Ok(v.clone().into()),
      Literal::Opt(opt) => Ok(Literal::Opt(
        opt
          .as_ref()
          .map(|l| l.as_string().map(Box::new))
          .transpose()?,
      )),
      _ => Err(format!("Datatype {:?} can't be cast to String!", &self)),
    }
  }

  /*pub fn to_string(&self) -> String {
    match self {
      Literal::Null => String::from("NULL"),
      Literal::Bool(v) => (*v).to_string(),
      Literal::Char(v) => (*v).to_string(),
      Literal::U8(v) => (*v).to_string(),
      Literal::U16(v) => (*v).to_string(),
      Literal::U32(v) => (*v).to_string(),
      Literal::U64(v) => (*v).to_string(),
      Literal::I8(v) => (*v).to_string(),
      Literal::I16(v) => (*v).to_string(),
      Literal::I32(v) => (*v).to_string(),
      Literal::I64(v) => (*v).to_string(),
      Literal::F32(v) => (*v).to_string(),
      Literal::F64(v) => (*v).to_string(),
      Literal::String(v) => (*v).to_string(),
      Literal::Opt(opt) => opt.as_ref()
        .map(|l| l.to_string())
        .unwrap_or_else(|| String::from("NULL")),
    }
  }*/
}

impl std::fmt::Display for Literal {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    write!(
      f,
      "{}",
      match self {
        Literal::Null => String::from("NULL"),
        Literal::Bool(v) => (*v).to_string(),
        Literal::Char(v) => (*v).to_string(),
        Literal::U8(v) => (*v).to_string(),
        Literal::U16(v) => (*v).to_string(),
        Literal::U32(v) => (*v).to_string(),
        Literal::U64(v) => (*v).to_string(),
        Literal::I8(v) => (*v).to_string(),
        Literal::I16(v) => (*v).to_string(),
        Literal::I32(v) => (*v).to_string(),
        Literal::I64(v) => (*v).to_string(),
        Literal::F32(v) => (*v).to_string(),
        Literal::F64(v) => (*v).to_string(),
        Literal::String(v) => (*v).to_string(),
        Literal::Opt(opt) => opt
          .as_ref()
          .map(|l| l.to_string())
          .unwrap_or_else(|| String::from("NULL")),
        Literal::Array2xF64(v) => format!("[{}, {}]", v[0], v[1]),
      }
    )
  }
}

/// Parse a literal!
fn parse_literal<'a, E>(input: &'a str) -> IResult<&'a str, Literal, E>
where
  E: ParseError<&'a str>,
{
  // The order matters:
  // - float before uint before int
  alt((
    parse_null(),
    parse_bool(),
    parse_char(),
    parse_string,
    parse_string_single_quoted,
    parse_float(),
    value(
      Literal::F64(2.0 * std::f64::consts::PI /*std::f64::consts::TAU*/),
      tag_no_case("2pi"),
    ),
    // parse_u32(),
    parse_uint(),
    parse_int(),
    // tag_no_case("pi"),
    // value(Literal::F64(std::f64::consts::PI), tag_no_case("pi")),
    // value(Literal::F64(std::f64::consts::E), tag_no_case("e")),
    //     value(Literal::F64(2.0 * std::f64::consts::PI), tag_no_case("tau")),
    value(
      Literal::F64(std::f64::consts::PI),
      pair(tag_no_case("pi"), peek(not(alt((alpha1, tag("_")))))),
    ),
    value(
      Literal::F64(2.0 * std::f64::consts::PI),
      pair(tag_no_case("tau"), peek(not(alt((alpha1, tag("_")))))),
    ),
    value(
      Literal::F64(std::f64::consts::E),
      pair(tag_no_case("e"), peek(not(alt((alpha1, tag("_")))))),
    ),
    value(
      Literal::F64(std::f64::consts::SQRT_2),
      tag_no_case("sqrt(2)"),
    ),
    value(Literal::F64(std::f64::consts::LN_2), tag_no_case("ln(2)")),
    value(Literal::F64(std::f64::consts::LN_10), tag_no_case("ln(10)")),
    value(
      Literal::F64(std::f64::consts::FRAC_PI_2),
      tag_no_case("pi/2"),
    ),
    value(
      Literal::F64(std::f64::consts::FRAC_PI_3),
      tag_no_case("pi/3"),
    ),
    value(
      Literal::F64(std::f64::consts::FRAC_PI_4),
      tag_no_case("pi/4"),
    ),
    value(
      Literal::F64(std::f64::consts::FRAC_PI_6),
      tag_no_case("pi/6"),
    ),
    value(
      Literal::F64(std::f64::consts::FRAC_PI_8),
      tag_no_case("pi/8"),
    ),
  ))(input)
}

/// Parse the `null` tag (case insensitive)
fn parse_null<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone + InputTake + Compare<&'static str>,
  E: ParseError<I>,
{
  map(tag_no_case("null"), |_| Literal::Null)
}

/// Parse a boolean defined by `true` or `false` (case insensitive)
fn parse_bool<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone + InputTake + Compare<&'static str>,
  E: ParseError<I>,
{
  alt((
    map(tag_no_case("true"), |_| Literal::Bool(true)),
    map(tag_no_case("false"), |_| Literal::Bool(false)),
  ))
}

/// Parse a character written inside simple quote: `'c'`.
/// Special characters:
/// * `'`: `'\''`
/// * `\`; `'\\'`
/// * you can use: `'\n'`, `'\r'`, `'\t'`, `'\0'`, `'\a'`, `'\b'`, `'\v'`, `'\f'`, `'\r'`
/// * you can use non-ascii chars: `'💗'`
fn parse_char<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone + InputTake + InputIter + Slice<RangeTo<usize>> + Compare<&'static str>,
  <I as InputIter>::Item: AsChar,
  E: ParseError<I>,
{
  // Inspired from here:
  // https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L77-L96
  context(
    "Char literal",
    preceded(
      tag("'"),
      cut(
        // transforms `Err::Error(e)` in `Err::Failure(e)`: we found "'" so we are in the right branch!
        terminated(
          alt((
            value(Literal::Char('\''), tag("\\'")), // \' to be transformed in '
            value(Literal::Char('\0'), tag("\\0")), // \' to be transformed in '
            value(Literal::Char('\x07'), tag("\\a")), // \' to be transformed in '
            value(Literal::Char('\x08'), tag("\\b")), // \' to be transformed in '
            value(Literal::Char('\t'), tag("\\t")), // \' to be transformed in '
            value(Literal::Char('\n'), tag("\\n")), // \' to be transformed in '
            value(Literal::Char('\x11'), tag("\\v")), // \' to be transformed in '
            value(Literal::Char('\x12'), tag("\\f")), // \' to be transformed in '
            value(Literal::Char('\r'), tag("\\r")), // \' to be transformed in '
            value(Literal::Char('\\'), tag("\\\\")), // \\ to be transformed in \
            map(
              take(1_usize), // anychar() takes only one byte and do not work with &[u8]
              |s: I| Literal::Char(s.iter_elements().next().unwrap().as_char()),
            ),
          )),
          tag("'"),
        ),
      ),
    ),
  )
}

/// Parse a double-quoted String: "my string".
/// Double quotes must be escaped: "My \"double\" quoted string \\n".
fn parse_string<'a, E>(input: &'a str) -> IResult<&'a str, Literal, E>
where
  E: ParseError<&'a str>,
{
  // see https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L77-L96
  // that I modified
  map(parse_string_db_quote, |cow| Literal::String(cow.into()))(input)
}

pub(crate) fn parse_string_db_quote<'a, E>(input: &'a str) -> IResult<&'a str, Cow<'a, str>, E>
where
  E: ParseError<&'a str>,
{
  // see https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L77-L96
  // that I modified
  context(
    "String literal (double quoted)",
    preceded(
      char('"'),
      cut(terminated(
        // escaped(alphanumeric, '\\', one_of("\"n\\")),
        in_double_quotes,
        char('"'),
      )),
    ),
  )(input)
}

/// Parse a single-quoted String: 'my string'.
/// Single quotes must be escaped: 'My \'double\' quoted string \\n'.
pub fn parse_string_single_quoted<'a, E>(input: &'a str) -> IResult<&'a str, Literal, E>
where
  E: ParseError<&'a str>,
{
  map(parse_string_sp_quote, |cow| Literal::String(cow.into()))(input)
}

pub(crate) fn parse_string_sp_quote<'a, E>(input: &'a str) -> IResult<&'a str, Cow<'a, str>, E>
where
  E: ParseError<&'a str>,
{
  // see https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L77-L96
  // that I modified
  context(
    "String literal (double quoted)",
    preceded(
      char('\''),
      cut(terminated(
        // escaped(alphanumeric, '\\', one_of("\"n\\")),
        in_single_quotes,
        char('\''),
      )),
    ),
  )(input)
}

/*/// Parse till encounter an unescaped double-quote
pub fn unescaped_doublequote_0<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
  where
    T: InputTakeAtPosition,
    <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  let mut skip = false;
  input.split_at_position_complete(|item| {
     match item.as_char() {
       '"' if !skip => false,
       '\\' => {
         skip = true;
         true
       }
       _ => {
         skip = false;
         true
       },
     }
  })
}*/

/// Parse till we find a non-escaped double quote '"'.
/// The escaped char '\' before '"' or another escape char '\' is removed:
/// * `"` must be escaped `\"`
/// * `\` muyst be escaped `\\`
/// * you can also use: `\n`, `\r`, `\t`, `\a`, `\b`, `\v`, `\f`, `\r`
fn in_double_quotes<'a, E: ParseError<&'a str>>(buf: &'a str) -> IResult<&'a str, Cow<'a, str>, E> {
  let mut n_escape = 0;
  let mut skip = false;
  let mut to = 0;
  for (i, c) in buf.char_indices() {
    if skip {
      skip = false;
    } else if c == '\\' {
      n_escape += 1;
      skip = true;
    } else if c == '"' {
      to = i;
      break;
    }
  }
  if to == 0 {
    // Another solution given at the end of the post is t add my own error
    // https://users.rust-lang.org/t/nom-how-to-raise-an-error-convert-other-errors-to-nom-errors/24701/6
    if buf.as_bytes()[0] == b'"' {
      Ok((&buf[to..], (&buf[..to]).into()))
    } else {
      Err(nom::Err::Error(E::from_char(&buf[buf.len() - 1..], '"')))
    }
  } else if n_escape > 0 {
    let mut res = String::with_capacity(to - n_escape);
    // We do the loop twice, but we assume this branch is the exception, not the rule
    // else you can directly use this solution:
    // https://users.rust-lang.org/t/solved-nom5-parse-a-string-containing-escaped-quotes-and-delimited-by-quotes/32818
    // (I don't like useless false affectations so I changed it, at the cost of an additional branch)
    let mut charit = buf[..to].char_indices();
    while let Some((_, ch)) = charit.next() {
      if ch == '\\' {
        let nch = charit.next().unwrap().1;
        match nch {
          // probably useless since reinterpreted latter...
          '\\' => res.push('\\'),
          '"' => res.push('"'),
          'a' => res.push('\x07'),
          'b' => res.push('\x08'),
          't' => res.push('\t'),
          'n' => res.push('\n'),
          'v' => res.push('\x11'),
          'f' => res.push('\x12'),
          'r' => res.push('\r'),
          _ => res.push(nch),
        }
      } else {
        res.push(ch);
      }
    }
    Ok((&buf[to..], res.into()))
  } else {
    Ok((&buf[to..], (&buf[..to]).into()))
  }
}

/// Parse till we find a non-escaped single quote '\''.
/// The escaped char '\' before '\'' or another escape char '\' is removed:
/// * `'` must be escaped `\'`
/// * `\` muyst be escaped `\\`
/// * you can also use: `\n`, `\r`, `\t`, `\a`, `\b`, `\v`, `\f`, `\r`
fn in_single_quotes<'a, E: ParseError<&'a str>>(buf: &'a str) -> IResult<&'a str, Cow<'a, str>, E> {
  let mut n_escape = 0;
  let mut skip = false;
  let mut to = 0;
  for (i, c) in buf.char_indices() {
    if skip {
      skip = false;
    } else if c == '\\' {
      n_escape += 1;
      skip = true;
    } else if c == '\'' {
      to = i;
      break;
    }
  }
  if to == 0 {
    // Another solution given at the end of the post is t add my own error
    // https://users.rust-lang.org/t/nom-how-to-raise-an-error-convert-other-errors-to-nom-errors/24701/6
    if buf.as_bytes()[0] == b'\'' {
      Ok((&buf[to..], (&buf[..to]).into()))
    } else {
      Err(nom::Err::Error(E::from_char(&buf[buf.len() - 1..], '"')))
    }
  } else if n_escape > 0 {
    let mut res = String::with_capacity(to - n_escape);
    // We do the loop twice, but we assume this branch is the exception, not the rule
    // else you can directly use this solution:
    // https://users.rust-lang.org/t/solved-nom5-parse-a-string-containing-escaped-quotes-and-delimited-by-quotes/32818
    // (I don't like useless false affectations so I changed it, at the cost of an additional branch)
    let mut charit = buf[..to].char_indices();
    while let Some((_, ch)) = charit.next() {
      if ch == '\\' {
        let nch = charit.next().unwrap().1;
        match nch {
          // probably useless since reinterpreted latter...
          '\\' => res.push('\\'),
          '\'' => res.push('\''),
          'a' => res.push('\x07'),
          'b' => res.push('\x08'),
          't' => res.push('\t'),
          'n' => res.push('\n'),
          'v' => res.push('\x11'),
          'f' => res.push('\x12'),
          'r' => res.push('\r'),
          _ => res.push(nch),
        }
      } else {
        res.push(ch);
      }
    }
    Ok((&buf[to..], res.into()))
  } else {
    Ok((&buf[to..], (&buf[..to]).into()))
  }
}

/*
/// Parse an unsigned integer. Returns a I64.
/// The following notations are accepted:
/// * `0b0000_0101_0101_1111`
/// * `0o0_2_6_7_9_8`
/// * `0x000F_7A3B_DEF1`
/// * `4_658_125_121`
fn parse_uint<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
  where
    I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
    <I as InputIter>::Item: AsChar + Copy,
    <I as InputTakeAtPosition>::Item: AsChar + Copy,
    E: ParseError<I>,
{
  // map(tag_no_case("null"), |_| Literal::Null)
  /*map(
    alt((
      recognize(pair(tag_no_case("0b"), bin_digit1)),
      recognize(pair(tag_no_case("0x"), oct_digit_1)),
      recognize(pair(tag_no_case("0o"), hex_digit_1)),
      recognize(pair(single_digit_but_0(), dec_digit_1))
    )),
    |s: I| {
      println!("Input: {}", str::from_utf8(s.as_bytes()).unwrap());
      str::from_utf8(s.as_bytes()).unwrap()
        .parse::<u64>()
        .map(|v| Literal::U64(v))
    }
  )*/
  alt((
    preceded(
      tag_no_case("0b"),
      map_res(bin_digit1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u64::from_str_radix(&s, 2).map(Literal::U64)
      })
    ),
    preceded(
      tag_no_case("0o"),
      map_res(oct_digit_1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u64::from_str_radix(&s, 8).map(Literal::U64)
      })
    ),
    preceded(
      tag_no_case("0x"),
      map_res(hex_digit_1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u64::from_str_radix(&s, 16).map(Literal::U64)
      })
    ),
    map_res(recognize(pair(single_digit_but_0(), opt(dec_digit_1))), |s: I| {
      str::from_utf8(s.as_bytes()).unwrap()
        .replace("_", "")
        .parse::<u64>()
        .map(Literal::U64)
    }),
    value(Literal::U64(0), char('0'))
  ))
}*/

/// Parse an unsigned integer.Returns either a u32 or a u64.
/// The following notations are accepted:
/// * `0b0000_0101_0101_1111`
/// * `0o0_2_6_7_9_8`
/// * `0x000F_7A3B_DEF1`
/// * `4_658_125_121`
fn parse_uint<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
  <I as InputIter>::Item: AsChar + Copy,
  <I as InputTakeAtPosition>::Item: AsChar + Copy,
  E: ParseError<I>,
{
  // map(tag_no_case("null"), |_| Literal::Null)
  /*map(
    alt((
      recognize(pair(tag_no_case("0b"), bin_digit1)),
      recognize(pair(tag_no_case("0x"), oct_digit_1)),
      recognize(pair(tag_no_case("0o"), hex_digit_1)),
      recognize(pair(single_digit_but_0(), dec_digit_1))
    )),
    |s: I| {
      println!("Input: {}", str::from_utf8(s.as_bytes()).unwrap());
      str::from_utf8(s.as_bytes()).unwrap()
        .parse::<u64>()
        .map(|v| Literal::U64(v))
    }
  )*/
  alt((
    preceded(
      tag_no_case("0b"),
      map_res(bin_digit1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u32::from_str_radix(&s, 2)
          .map(Literal::U32)
          .or(u64::from_str_radix(&s, 2).map(Literal::U64))
      }),
    ),
    preceded(
      tag_no_case("0o"),
      map_res(oct_digit_1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u32::from_str_radix(&s, 8)
          .map(Literal::U32)
          .or(u64::from_str_radix(&s, 8).map(Literal::U64))
      }),
    ),
    preceded(
      tag_no_case("0x"),
      map_res(hex_digit_1, |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        u32::from_str_radix(&s, 16)
          .map(Literal::U32)
          .or(u64::from_str_radix(&s, 16).map(Literal::U64))
      }),
    ),
    map_res(
      recognize(pair(single_digit_but_0(), opt(dec_digit_1))),
      |s: I| {
        let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
        s.parse::<u32>()
          .map(Literal::U32)
          .or(s.parse::<u64>().map(Literal::U64))
      },
    ),
    value(Literal::U32(0), char('0')),
  ))
}

/// Parse a signed integer. Returns either a i32 or a i64.
/// The following notations are accepted:
/// * `0b0000_0101_0101_1111`
/// * `0o0_2_6_7_9_8`
/// * `0x000F_7A3B_DEF1`
/// * `4_658_125_121`
fn parse_int<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
  <I as InputIter>::Item: AsChar + Copy,
  <I as InputTakeAtPosition>::Item: AsChar + Copy,
  E: ParseError<I>,
{
  map(
    tuple((opt(tag("-")), parse_uint())),
    |(sign, uint)| match uint {
      Literal::U32(v) => Literal::I32(if sign.is_some() {
        -(v as i32)
      } else {
        v as i32
      }),
      Literal::U64(v) => Literal::I64(if sign.is_some() {
        -(v as i64)
      } else {
        v as i64
      }),
      _ => unreachable!(),
    },
  )
}

// We allow underscores
fn is_bin<E: AsChar>(chr: E) -> bool {
  let chr = chr.as_char();
  chr == '0' || chr == '1' || chr == '_'
}

// We allow underscores
fn is_oct<E: Copy + AsChar>(chr: E) -> bool {
  chr.is_oct_digit() || chr.as_char() == '_'
}

// We allow underscores
fn is_hex<E: Copy + AsChar>(chr: E) -> bool {
  chr.is_hex_digit() || chr.as_char() == '_'
}

// We allow underscores
fn is_dec<E: Copy + AsChar>(chr: E) -> bool {
  chr.is_dec_digit() || chr.as_char() == '_'
}

// We allow underscores
fn is_dec_but_0<E: Copy + AsChar>(chr: E) -> bool {
  chr.as_char() != '0' && chr.is_dec_digit()
}

/// Parse a single digit char in 1 (inclusive) and 9 (inclusive)
fn single_digit_but_0<I, Error: ParseError<I>>() -> impl Fn(I) -> IResult<I, char, Error>
where
  I: Slice<RangeFrom<usize>> + InputIter,
  <I as InputIter>::Item: AsChar + Copy,
{
  move |i: I| match (i).iter_elements().next().map(|t| {
    let b = is_dec_but_0(t);
    (t.as_char(), b)
  }) {
    Some((c, true)) => Ok((i.slice(c.len()..), c.as_char())),
    _ => Err(nom::Err::Error(Error::from_error_kind(i, ErrorKind::Digit))),
  }
}

/// Parse a single digit char in 0 (inclusive) and 9 (inclusive)
fn single_digit<I, Error: ParseError<I>>() -> impl Fn(I) -> IResult<I, char, Error>
where
  I: Slice<RangeFrom<usize>> + InputIter,
  <I as InputIter>::Item: AsChar + Copy,
{
  move |i: I| match (i).iter_elements().next().map(|t| {
    let b = t.is_dec_digit();
    (t.as_char(), b)
  }) {
    Some((c, true)) => Ok((i.slice(c.len()..), c.as_char())),
    _ => Err(nom::Err::Error(Error::from_error_kind(i, ErrorKind::Digit))),
  }
}

/// Recognise a sequence of alt least one character containing '0', '1' or '_'
fn bin_digit1<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  input.split_at_position1_complete(|item| !is_bin(item.as_char()), ErrorKind::OctDigit)
}

/// Copy of [oct_digit1](https://docs.rs/nom/6.0.0-alpha1/src/nom/character/complete.rs.html#504-530)
/// but allowing for underscores.
fn oct_digit_1<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  input.split_at_position1_complete(|item| !is_oct(item.as_char()), ErrorKind::OctDigit)
}

/// Copy of [hex_digit1](https://docs.rs/nom/6.0.0-alpha1/src/nom/character/complete.rs.html#448-474)
/// but allowing for underscores.
fn hex_digit_1<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  input.split_at_position1_complete(|item| !is_hex(item), ErrorKind::HexDigit)
}

/// Copy of [digit1](https://docs.rs/nom/6.0.0-alpha1/src/nom/character/complete.rs.html#394-420)
/// but allowing for underscores.
fn dec_digit_1<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  input.split_at_position1_complete(|item| !is_dec(item), ErrorKind::HexDigit)
}

/// Copy of [digit0](https://docs.rs/nom/6.0.0-alpha1/src/nom/character/complete.rs.html#365-392)
/// but allowing for underscores.
fn dec_digit_0<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar + Copy,
{
  input.split_at_position_complete(|item| !is_dec(item))
}

/// Parse a float using either the decimal notation (e.g. -10.25) or the scientific notation
///(e.g. -5.632e+0.3).
fn parse_float<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
  <I as InputIter>::Item: AsChar + Copy,
  <I as InputTakeAtPosition>::Item: AsChar + Copy,
  E: ParseError<I>,
{
  alt((parse_sci_float(), parse_dec_float()))
}

// dec_float: [+-]?[0-9]+.[0-9]*
fn parse_dec_float<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
  <I as InputIter>::Item: AsChar + Copy,
  <I as InputTakeAtPosition>::Item: AsChar + Copy,
  E: ParseError<I>,
{
  map_res(
    recognize(tuple((
      opt(alt((char('+'), char('-')))),
      alt((
        recognize(pair(single_digit_but_0(), dec_digit_0)),
        recognize(char('0')),
      )),
      char('.'),
      dec_digit_1,
    ))),
    |s: I| {
      str::from_utf8(s.as_bytes())
        .unwrap()
        .replace("_", "")
        .parse::<f64>()
        .map(Literal::F64)
    },
  )
}

/*fn parse_dec_float_v2<I, E>() -> impl Fn(I) -> IResult<I,  Literal, E>
  where
    I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
    <I as InputIter>::Item: AsChar + Copy,
    <I as InputTakeAtPosition>::Item: AsChar + Copy,
    E: ParseError<I>,
{
  map_res(
    recognize(
      tuple((
        opt(alt((char('+'), char('-')))),
        alt((
          recognize(pair(single_digit_but_0(), dec_digit_0)),
          recognize(char('0'))
        )),
        char('.'),
        dec_digit_1,
      ))
    ),
    |s: I| {
      let s = str::from_utf8(s.as_bytes()).unwrap().replace("_", "");
      let l64 = s.parse::<f64>().map(Literal::F64)?;
      let v64 = l64.to_f64().unwrap();
      let v32 = v64 as f32;
      // Large or small relative error?
      if dbg!(((v64 - (v32 as f64)) / v64).abs()) < 1e-12 { // f32 ~6-8 significant digit / f64 ~15-17 significant digit
        s.parse::<f32>().map(Literal::F32)
      } else {
        Ok(l64)
      }
      /*let l32 = s.parse::<f32>().map(Literal::F32)?;
      // TODO: find a better way to determine if we need a f64!
      // e.g. we should remove the final 0 (they are not printed by format!!
      // so if you let final 0, you will probably retrieve a f64 instead of a f32
      if format!("{}", l32.to_f32().unwrap()).len() >= s.len() {
        Ok(l32)
      } else {
        s.parse::<f64>().map(Literal::F64)
      }*/
    }
  )
}*/

// sci_float: [+-]?[0-9].[0-9]+[eE][+-]?[0-9]+
// To be tested first (not to be limited to dec_float)
fn parse_sci_float<I, E>() -> impl Fn(I) -> IResult<I, Literal, E>
where
  I: Clone
    + Offset
    + AsBytes
    + InputIter
    + InputLength
    + InputTake
    + InputTakeAtPosition
    + Slice<RangeFrom<usize>>
    + Slice<RangeTo<usize>>
    + Compare<&'static str>,
  <I as InputIter>::Item: AsChar + Copy,
  <I as InputTakeAtPosition>::Item: AsChar + Copy,
  E: ParseError<I>,
{
  map_res(
    recognize(tuple((
      opt(alt((char('+'), char('-')))),
      single_digit(), // use "opt" here to support .124e-45 notation (i.e. optional leading 0)
      char('.'),
      dec_digit_1,
      tag_no_case("e"),
      opt(alt((char('+'), char('-')))),
      // opt(one_of("+-")),
      dec_digit_1,
    ))),
    |s: I| {
      str::from_utf8(s.as_bytes())
        .unwrap()
        .replace("_", "")
        .parse::<f64>()
        .map(Literal::F64)
    },
  )
}

/*
/// Parse an unsigned integer larger than 0 and that cannot start with '0'.
pub fn parse_uint_noz<T>(buff: &[u8]) -> IResult<&[u8], Result<T, ParseIntError>>
  where T: FromStr<Err=ParseIntError> {
  map(
    recognize(pair(one_of("123456789"), digit0)),
    |bytes| str::from_utf8(bytes).unwrap().parse::<T>()
  )(buff)
}*/

/*
bool: true/false (usefull?)

Char: '',
int: -[1-9][0-9]* // Accept underscores, 0x, 0o and 0b notations!!
uint: [1-9][0-9]+ // Accept underscores, 0x, 0o and 0b notations!!
dec_float: [+-]?[0-9]+.[0-9]*
sci_float: [+-]?[0-9].[0-9]+[eE][+-]?[0-9]+
String: "...",
Array: [ , , , ]

Supports '::' + SQL Type
Supports '_' + rust type
Supports CAST(va AS type) with type a SQL type?
*/
#[cfg(test)]
mod tests {
  use super::*;
  use nom::error::VerboseError;

  /*#[test]
  fn test_parse_dec_float_v2() {
    let a = 3.256478_f32;
    let b = 3.256478_f64;
    print!("a: {}; b: {}; diff: {}", a, b, (b - a as f64) / b);
    assert_eq!(parse_dec_float_v2::<_, VerboseError<_>>()(r#"3.256478"#), Ok(("", Literal::F32(3.256478))));
    assert_eq!(parse_dec_float_v2::<_, VerboseError<_>>()(r#"3.2564782222"#), Ok(("", Literal::F64(3.2564782222))));
  }*/

  #[test]
  fn test_literals_1b1() {
    // Null
    assert_eq!(
      parse_null::<_, VerboseError<_>>()(r#"null"#),
      Ok(("", Literal::Null))
    );
    assert_eq!(
      parse_null::<_, VerboseError<_>>()(r#"NULL"#),
      Ok(("", Literal::Null))
    );
    assert!(parse_null::<_, VerboseError<_>>()(r#"NLUL"#).is_err());
    // Boolean
    assert_eq!(
      parse_bool::<_, VerboseError<_>>()(r#"true"#),
      Ok(("", Literal::Bool(true)))
    );
    assert_eq!(
      parse_bool::<_, VerboseError<_>>()(r#"TRUE"#),
      Ok(("", Literal::Bool(true)))
    );
    assert_eq!(
      parse_bool::<_, VerboseError<_>>()(r#"false"#),
      Ok(("", Literal::Bool(false)))
    );
    assert_eq!(
      parse_bool::<_, VerboseError<_>>()(r#"FALSE"#),
      Ok(("", Literal::Bool(false)))
    );
    assert!(parse_bool::<_, VerboseError<_>>()(r#"FLASE"#).is_err());
    // Char
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'a'"#),
      Ok(("", Literal::Char('a')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'A'"#),
      Ok(("", Literal::Char('A')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"' '"#),
      Ok(("", Literal::Char(' ')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'0'"#),
      Ok(("", Literal::Char('0')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\n'"#),
      Ok(("", Literal::Char('\n')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\r'"#),
      Ok(("", Literal::Char('\r')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\0'"#),
      Ok(("", Literal::Char('\0')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\\'"#),
      Ok(("", Literal::Char('\\')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\''"#),
      Ok(("", Literal::Char('\'')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\a'"#),
      Ok(("", Literal::Char('\x07')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\b'"#),
      Ok(("", Literal::Char('\x08')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\v'"#),
      Ok(("", Literal::Char('\x11')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'\f'"#),
      Ok(("", Literal::Char('\x12')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'é'"#),
      Ok(("", Literal::Char('é')))
    );
    assert_eq!(
      parse_char::<_, VerboseError<_>>()(r#"'💗'"#),
      Ok(("", Literal::Char('💗')))
    );
    // Uint
    // - 21
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"0b0011_1111"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"0o00_77"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"0x00_3F"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"63"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"0"#),
      Ok(("", Literal::U32(0)))
    );
    assert_eq!(
      parse_uint::<_, VerboseError<_>>()(r#"063"#),
      Ok(("63", Literal::U32(0)))
    );
    // - 64
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0xF_FFFF_FFFF"#),
      Ok(("", Literal::U64(0x0000_0000F_FFFF_FFFF)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"5_000_000_000"#),
      Ok(("", Literal::U64(5_000_000_000)))
    );
    // Int
    // - 32
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"0b0011_1111"#),
      Ok(("", Literal::I32(63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"0o00_77"#),
      Ok(("", Literal::I32(63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"0x00_3F"#),
      Ok(("", Literal::I32(63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"63"#),
      Ok(("", Literal::I32(63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"0"#),
      Ok(("", Literal::I32(0)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"063"#),
      Ok(("63", Literal::I32(0)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-0b0011_1111"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-0o00_77"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-0x00_3F"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-63"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-0"#),
      Ok(("", Literal::I32(0)))
    );
    assert_eq!(
      parse_int::<_, VerboseError<_>>()(r#"-063"#),
      Ok(("63", Literal::I32(0)))
    );
    // - 64
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0xF_FFFF_FFFF"#),
      Ok(("", Literal::I64(-0x0000_0000F_FFFF_FFFF)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-5_000_000_000"#),
      Ok(("", Literal::I64(-5_000_000_000)))
    );
    // Float
    // -scientific floats
    assert_eq!(
      parse_sci_float::<_, VerboseError<_>>()(r#"-0.123_45e+05"#),
      Ok(("", Literal::F64(-12345.0)))
    );
    assert_eq!(
      parse_sci_float::<_, VerboseError<_>>()(r#"+0._123_45E+1"#),
      Ok(("", Literal::F64(1.2345)))
    );
    // regular decimal floats
    assert_eq!(
      parse_dec_float::<_, VerboseError<_>>()(r#"-123.450"#),
      Ok(("", Literal::F64(-123.45)))
    );
    assert_eq!(
      parse_dec_float::<_, VerboseError<_>>()(r#"+0.123_450"#),
      Ok(("", Literal::F64(0.12345)))
    );
    // -general
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"-0.123_45e+05"#),
      Ok(("", Literal::F64(-12345.0)))
    );
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"+0._123_45E+1"#),
      Ok(("", Literal::F64(1.2345)))
    );
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"-123.450"#),
      Ok(("", Literal::F64(-123.45)))
    );
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"+0.123_450"#),
      Ok(("", Literal::F64(0.12345)))
    );
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"0.1"#),
      Ok(("", Literal::F64(0.1)))
    );
    assert_eq!(
      parse_float::<_, VerboseError<_>>()(r#"1.0"#),
      Ok(("", Literal::F64(1.0)))
    );
    // String
    // - regular string
    assert_eq!(
      parse_string::<VerboseError<_>>(r#""Toto""#),
      Ok(("", Literal::String("Toto".into())))
    );
    assert_eq!(
      parse_string::<VerboseError<_>>(r#""\"Toto\"""#),
      Ok(("", Literal::String("\"Toto\"".into())))
    );
    assert_eq!(
      parse_string::<VerboseError<_>>(r#""""#),
      Ok(("", Literal::String("".into())))
    );
  }

  #[test]
  fn test_literals() {
    // Null
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"null"#),
      Ok(("", Literal::Null))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"NULL"#),
      Ok(("", Literal::Null))
    );
    assert!(parse_literal::<VerboseError<_>>(r#"NLUL"#).is_err());
    // Boolean
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"true"#),
      Ok(("", Literal::Bool(true)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"TRUE"#),
      Ok(("", Literal::Bool(true)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"false"#),
      Ok(("", Literal::Bool(false)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"FALSE"#),
      Ok(("", Literal::Bool(false)))
    );
    assert!(parse_literal::<VerboseError<_>>(r#"FLASE"#).is_err());
    // Char
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'a'"#),
      Ok(("", Literal::Char('a')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'A'"#),
      Ok(("", Literal::Char('A')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"' '"#),
      Ok(("", Literal::Char(' ')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'0'"#),
      Ok(("", Literal::Char('0')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\n'"#),
      Ok(("", Literal::Char('\n')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\r'"#),
      Ok(("", Literal::Char('\r')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\0'"#),
      Ok(("", Literal::Char('\0')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\\'"#),
      Ok(("", Literal::Char('\\')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\''"#),
      Ok(("", Literal::Char('\'')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\a'"#),
      Ok(("", Literal::Char('\x07')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\b'"#),
      Ok(("", Literal::Char('\x08')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\v'"#),
      Ok(("", Literal::Char('\x11')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'\f'"#),
      Ok(("", Literal::Char('\x12')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'é'"#),
      Ok(("", Literal::Char('é')))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"'💗'"#),
      Ok(("", Literal::Char('💗')))
    );
    // Uint
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0b0011_1111"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0o00_77"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0x00_3F"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"63"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0"#),
      Ok(("", Literal::U32(0)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"063"#),
      Ok(("63", Literal::U32(0)))
    );
    // Int
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0b0011_1111"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0o00_77"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0x00_3F"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"63"#),
      Ok(("", Literal::U32(63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0"#),
      Ok(("", Literal::U32(0)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"063"#),
      Ok(("63", Literal::U32(0)))
    );

    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0xF_FFFF_FFFF"#),
      Ok(("", Literal::U64(0x0000_0000F_FFFF_FFFF)))
    );

    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0b0011_1111"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0o00_77"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0x00_3F"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-63"#),
      Ok(("", Literal::I32(-63)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0"#),
      Ok(("", Literal::I32(0)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-063"#),
      Ok(("63", Literal::I32(0)))
    );

    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0xF_FFFF_FFFF"#),
      Ok(("", Literal::I64(-0x0000_0000F_FFFF_FFFF)))
    );

    // Float
    // -scientific floats
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0.123_45e+05"#),
      Ok(("", Literal::F64(-12345.0)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"+0._123_45E+1"#),
      Ok(("", Literal::F64(1.2345)))
    );
    // regular decimal floats
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-123.450"#),
      Ok(("", Literal::F64(-123.45)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"+0.123_450"#),
      Ok(("", Literal::F64(0.12345)))
    );
    // -general
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-0.123_45e+05"#),
      Ok(("", Literal::F64(-12345.0)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"+0._123_45E+1"#),
      Ok(("", Literal::F64(1.2345)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"-123.450"#),
      Ok(("", Literal::F64(-123.45)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"+0.123_450"#),
      Ok(("", Literal::F64(0.12345)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"0.1"#),
      Ok(("", Literal::F64(0.1)))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#"1.0"#),
      Ok(("", Literal::F64(1.0)))
    );
    // String
    // - regular string
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#""Toto""#),
      Ok(("", Literal::String("Toto".into())))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#""\"Toto\"""#),
      Ok(("", Literal::String("\"Toto\"".into())))
    );
    assert_eq!(
      parse_literal::<VerboseError<_>>(r#""""#),
      Ok(("", Literal::String("".into())))
    );
  }
}
