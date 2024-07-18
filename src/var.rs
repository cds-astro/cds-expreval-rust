use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::char;
use nom::character::complete::digit1;
use nom::combinator::{cut, map, map_res};
use nom::error::{context, ErrorKind, ParseError};
use nom::sequence::{delimited, preceded};
use nom::{AsChar, IResult, InputTakeAtPosition};

use std::borrow::Cow;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq)]
pub enum Variable<'a> {
  ColIndex(u16),
  ColName(Cow<'a, str>),
}

impl Variable<'_> {
  /*pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, Variable<'a>, E>
    where E: ParseError<&'a str>,
  {
    parse_variable(input)
  }*/
  pub fn parse<'a, E>() -> impl Fn(&'a str) -> IResult<&'a str, Variable<'a>, E>
  where
    E: ParseError<&'a str>,
  {
    parse_variable::<'a, E>
  }

  /// Returns the previously stored value
  pub fn chg_to_colindex(&mut self, col_index: u16) -> Variable<'_> {
    std::mem::replace(self, Variable::ColIndex(col_index))
  }
}

/// Parse a literal!
fn parse_variable<'a, E>(input: &'a str) -> IResult<&'a str, Variable<'a>, E>
where
  E: ParseError<&'a str>,
{
  alt((
    map(parse_column_name, Variable::ColName),
    map(parse_column_index, Variable::ColIndex),
  ))(input)
}

fn is_word(chr: char) -> bool {
  chr.is_ascii_alphanumeric() || chr == '_'
}

#[allow(dead_code)]
fn word0<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar,
{
  input.split_at_position_complete(|item| !is_word(item.as_char()))
}

// Inspired from: https://docs.rs/nom/6.0.0-alpha1/src/nom/character/complete.rs.html#639-651
fn word1<T, E: ParseError<T>>(input: T) -> IResult<T, T, E>
where
  T: InputTakeAtPosition,
  <T as InputTakeAtPosition>::Item: AsChar,
{
  input.split_at_position1_complete(|item| !is_word(item.as_char()), ErrorKind::Space)
}

/// Parse a SQL colname identifer. Simple form:
/// - no double quotes
/// - no special characters ('@', '#', '$', but accepts '_')
/// - no table name in the prefix: `table.colname`
/// - no `as` alias: `colname as toto`
/// - accepts `[_a-zA-Z0-9]+`
pub fn parse_sql_colname<'a, E>(input: &'a str) -> IResult<&'a str, Variable<'a>, E>
where
  E: ParseError<&'a str>,
{
  map(word1, |s| Variable::ColName(Cow::from(s)))(input)
}

/// Parse a base 10 unsigned integer (can starts with 0).
fn parse_uint<'a, T, E>(input: &'a str) -> IResult<&'a str, T, E>
where
  E: ParseError<&'a str>,
  T: FromStr<Err = ParseIntError>,
{
  map_res(digit1, |s: &'a str| s.parse::<T>())(input)
}

/*
/// Parse an unsigned integer larger than 0 and that cannot start with '0'.
pub fn parse_uint_noz<T>(buff: &[u8]) -> IResult<&[u8], Result<T, ParseIntError>>
  where T: FromStr<Err=ParseIntError> {
  map_res(
    recognize(pair(one_of("123456789"), digit0)),
    |bytes| str::from_utf8(bytes).unwrap().parse::<T>()
  )(buff)
}*/

/*
/// Parse a column index.
/// Format: `$N` with `N` a `u16`
pub fn parse_column_index_v2(buff: &[u8]) -> IResult<&[u8], Result<u16, Error>> {
  map(
    tuple((tag("$"), parse_uint::<u16>)),
    |(_, r)| r.map_err(|e| ErrKind::Custom(format!("Wrong column index: {}", e)).into())
  )(buff)
}*/

fn parse_column_index<'a, E>(input: &'a str) -> IResult<&'a str, u16, E>
where
  E: ParseError<&'a str>,
{
  context("Column Index", preceded(tag("$"), parse_uint::<'a, u16, E>))(input)
}

/// Parse a column name.
/// Format: `${NAME}` with `NAME` is what you want, you just need to escape closing bracket '}'
/// and the escape character '\'.
// pub fn parse_column_name<'a>(buff: &'a [u8]) -> IResult<&[u8], Cow<'a, str>> {
// pub fn parse_column_name(buff: &str) -> IResult<&str, String> {
fn parse_column_name<'a, E>(input: &'a str) -> IResult<&str, Cow<'a, str>, E>
where
  E: ParseError<&'a str>,
{
  // see https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L89
  context(
    "Column Name Expression",
    delimited(tag("${"), cut(in_brackets), char('}')),
  )(input)
  /* This is exmplained in the JSON nom example
  // https://github.com/Geal/nom/blob/5405e1173f1052f7e006dcb0b9cfda2b06557b65/examples/json.rs#L209-L286
   context("Column Name Expression",
    preceded(
      tag("${"),
        cut(terminated(
          in_brackets,
          char('}')
  ))))(buff)*/
  // There is also a solution based on fold_many1 in nom-sql (but I prefer handling myself
  // to use a Cow and avoid useless copy most of the time
}

/// Parse till we find an unescaped '}'.
/// The escaped char '\' before '}' or another escape char '\' is removed:
/// * `a\}b` --> `a}b`
/// * `a\\\}b` --> `a\}b`
/// * `a\\"b\\\\\}c` --> `a\"b\\\}c`
fn in_brackets<'a, E: ParseError<&'a str>>(buf: &'a str) -> IResult<&str, Cow<'a, str>, E> {
  let mut n_escape = 0;
  let mut skip = false;
  let mut to = 0;
  for (i, c) in buf.char_indices() {
    if skip {
      skip = false;
    } else if c == '\\' {
      n_escape += 1;
      skip = true;
    } else if c == '}' {
      to = i;
      break;
    }
  }
  if to == 0 {
    // Another solution given at the end of the post is t add my own error
    // https://users.rust-lang.org/t/nom-how-to-raise-an-error-convert-other-errors-to-nom-errors/24701/6
    if buf.as_bytes()[0] == b'}' {
      Err(nom::Err::Error(E::from_error_kind(
        buf,
        ErrorKind::AlphaNumeric,
      )))
    } else {
      Err(nom::Err::Error(E::from_char(&buf[buf.len() - 1..], '}')))
    }
  } else if n_escape > 0 {
    let mut res = String::with_capacity(to - n_escape);
    // We do the loop twice, but we assume this branch is the exception, not the rule
    // else you can directly use this solution:
    // https://users.rust-lang.org/t/solved-nom5-parse-a-string-containing-escaped-quotes-and-delimited-by-quotes/32818
    // (I don't like useless false affectations so I changed it, at the cost of an additional branch)
    skip = false;
    for (_, ch) in buf[..to].char_indices() {
      if skip {
        res.push(ch);
        skip = false;
      } else if ch == '\\' {
        skip = true;
      } else {
        res.push(ch);
      }
    }
    Ok((&buf[to..], res.into()))
  } else {
    Ok((&buf[to..], (&buf[..to]).into()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use nom::error::{convert_error, VerboseError};

  #[test]
  fn test_parse_variable() {
    // Column index
    assert_eq!(
      parse_variable::<VerboseError<_>>("$0"),
      Ok(("", Variable::ColIndex(0)))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("$7"),
      Ok(("", Variable::ColIndex(7)))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("$12"),
      Ok(("", Variable::ColIndex(12)))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("$3596"),
      Ok(("", Variable::ColIndex(3596)))
    );
    // Column name
    assert_eq!(
      parse_variable::<VerboseError<_>>("${i}"),
      Ok(("", Variable::ColName("i".into())))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("${e_RAJ2000}"),
      Ok(("", Variable::ColName("e_RAJ2000".into())))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("${<Gmag>}"),
      Ok(("", Variable::ColName("<Gmag>".into())))
    );
    assert_eq!(
      parse_variable::<VerboseError<_>>("${Gmag{toto\\}}"),
      Ok(("", Variable::ColName("Gmag{toto}".into())))
    );
  }

  #[test]
  fn test_parse_uint() {
    // Success
    assert_eq!(parse_uint::<u8, VerboseError<_>>("1").unwrap().1, 1);
    assert_eq!(parse_uint::<usize, VerboseError<_>>("32").unwrap().1, 32);
    assert_eq!(
      parse_uint::<u64, VerboseError<_>>("305849").unwrap().1,
      305849
    );
    // Wrong type
    assert!(parse_uint::<u8, VerboseError<_>>("305849").is_err());
    // Parse error
    assert_eq!(parse_uint::<u32, VerboseError<_>>("0").unwrap().1, 0);
    assert_eq!(parse_uint::<u32, VerboseError<_>>("01").unwrap().1, 1);
    assert_eq!(
      parse_uint::<u32, VerboseError<_>>("068841").unwrap().1,
      68841
    );
  }

  /*#[test]
  fn test_parse_uint_noz() {
    // Success
    assert_eq!(parse_uint_noz::<u8>("1").1, 1);
    assert_eq!(parse_uint_noz::<usize>("32").1, 32);
    assert_eq!(parse_uint_noz::<u64>("305849").1, 305849);
    // Wrong type
    assert!(parse_uint_noz::<u8>("305849").unwrap().1.is_err());
    // Parse error
    assert!(parse_uint_noz::<u32>("0").is_err());
    assert!(parse_uint_noz::<u32>("01").is_err());
    assert!(parse_uint_noz::<u32>("068841").is_err());
  }*/

  #[test]
  fn test_parse_column_index() {
    println!("{:?}", &parse_column_index::<VerboseError<_>>("$2"));
    println!("{:?}", &parse_column_index::<VerboseError<_>>("$0"));
    println!(
      "{:?}",
      &parse_column_index::<VerboseError<_>>("$65981611645")
    );
  }

  fn parse_col_name_success(data: &str) -> bool {
    match parse_column_name::<VerboseError<&str>>(data) {
      Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
        // Err(e) => {
        println!("Verbose errors:\n{}", convert_error(data, e));
        false
      }
      Err(nom::Err::Incomplete(e)) => {
        println!("Error: {:?}", e);
        false
      }
      Ok(res) => {
        println!("Success: {:?}", &res);
        true
      }
    }
  }

  #[test]
  fn test_parse_column_name() {
    assert!(!parse_col_name_success("${}"));
    assert!(parse_col_name_success("${i}"));
    assert!(parse_col_name_success("${ra}"));
    assert!(parse_col_name_success(r#"${toto\\{\\\}aa}"#));
    assert!(parse_col_name_success(r#"${toto{\}aa}"#));
    assert!(!parse_col_name_success(r#"${toto"#));
    assert!(parse_col_name_success(r#"${u'mag}"#));
  }
}
