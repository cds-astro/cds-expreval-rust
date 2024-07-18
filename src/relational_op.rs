use std::borrow::Cow;

use nom::{
  branch::alt,
  bytes::complete::{tag, tag_no_case},
  character::complete::{space0, space1},
  combinator::{map_res, value},
  error::{ErrorKind, ParseError},
  sequence::tuple,
  IResult,
};
use regex::Regex;

use super::{
  literal::{parse_string_db_quote, parse_string_sp_quote, Literal},
  Operator, Stack, Token,
};

#[derive(Clone, Debug)]
pub struct Regexp {
  pattern: String,
  matcher: Regex,
}

impl PartialEq for Regexp {
  fn eq(&self, other: &Self) -> bool {
    self.pattern.eq(&other.pattern)
  }
}

// We recall that in SQL
// * '%' <=> '.*'
// * '_' <=> '.'
#[derive(Clone, Debug, PartialEq)]
pub enum LikeType {
  Equals(String),             // 'abc'
  StartsWith(String),         // 'abc%'
  EndsWith(String),           // '%abc'
  Contains(String),           // '%abc%'
  StartsEnds(String, String), // 'abc%def'
  Regexp(Regexp),             // replace occurences of '_' by '.' and '%' by '.*'
}

impl LikeType {
  pub fn apply(&self, arg: &str) -> bool {
    match self {
      LikeType::Equals(s) => arg.eq(s),
      LikeType::StartsWith(s) => arg.starts_with(s),
      LikeType::EndsWith(s) => arg.ends_with(s),
      LikeType::Contains(s) => arg.contains(s),
      LikeType::StartsEnds(prefix, suffix) => arg.starts_with(prefix) && arg.ends_with(suffix),
      LikeType::Regexp(m) => m.matcher.is_match(arg),
    }
  }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryRelationalOperator {
  IsNull,    // is null
  IsNotNull, // is not null
  Like(LikeType), // like
             // IsIn ?
}

impl UnaryRelationalOperator {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, UnaryRelationalOperator, E>
  where
    E: ParseError<&'a str>,
  {
    alt((
      // value(UnaryRelationalOperator::IsNull, tag_no_case("IS NULL")),
      // value(UnaryRelationalOperator::IsNotNull, tag_no_case("IS NOT NULL")),
      value(
        UnaryRelationalOperator::IsNull,
        tuple((tag_no_case("IS"), space1, tag_no_case("NULL"))),
      ),
      value(
        UnaryRelationalOperator::IsNotNull,
        tuple((
          tag_no_case("IS"),
          space1,
          tag_no_case("NOT"),
          space1,
          tag_no_case("NULL"),
        )),
      ),
      value(
        UnaryRelationalOperator::IsNull,
        tuple((tag("=="), space0, tag_no_case("NULL"))),
      ),
      value(
        UnaryRelationalOperator::IsNotNull,
        tuple((tag_no_case("!="), space0, tag_no_case("NULL"))),
      ),
      map_res(
        tuple((
          tag_no_case("LIKE"),
          space1,
          alt((parse_string_db_quote, parse_string_sp_quote)),
        )),
        |(_, _, mut cow)| {
          to_like_type(&mut cow)
            .map(UnaryRelationalOperator::Like)
            .map_err(|_| nom::Err::Error(E::from_error_kind(input, ErrorKind::RegexpMatch)))
        },
      ),
    ))(input)
  }

  pub fn literal_apply(&self, arg: &Literal) -> bool {
    match self {
      UnaryRelationalOperator::IsNull => arg.is_null(),
      UnaryRelationalOperator::IsNotNull => !arg.is_null(),
      UnaryRelationalOperator::Like(lt) => match arg {
        Literal::String(s) => lt.apply(s),
        _ => false,
      },
    }
  }
}

impl<'a> Operator<'a> for UnaryRelationalOperator {
  fn precedence(&self) -> u8 {
    7 // same as the "==" precedence
  }

  // is_left_to_right associative
  fn is_left_associative(&self) -> bool {
    true
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    const ERR: &str = "Eval(). Expected: 1 literal. Actual: empty stack";
    let literal = stack.pop().ok_or_else(|| String::from(ERR))?;
    let b = self.literal_apply(&literal);
    stack.push(Literal::Bool(b));
    Ok(())
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let Some(token) = stack.top() {
      if let Token::Literal(literal) = &token {
        let res = self.literal_apply(literal);
        stack.pop();
        stack.push(Token::Literal(Literal::Bool(res)));
        Ok(true)
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 1 token. Actual: empty stack"))
    }
  }
}

fn to_like_type(sql_pattern: &mut Cow<'_, str>) -> Result<LikeType, regex::Error> {
  Ok(match sql_pattern.find('_') {
    None => match sql_pattern.rfind('%') {
      None => LikeType::Equals(String::from(&sql_pattern[..])),
      Some(i) => {
        if i == 0 {
          // '%xxx'
          LikeType::EndsWith(String::from(&sql_pattern[1..]))
        } else {
          let j = sql_pattern.find('%').unwrap(); // % already found so we are sure it exists
          if j == sql_pattern.len() - 1 {
            // 'xxx%'
            LikeType::StartsWith(String::from(&sql_pattern[..sql_pattern.len() - 1]))
          } else if i == j {
            // 'xxx%xxx'
            LikeType::StartsEnds(
              String::from(&sql_pattern[..i]),
              String::from(&sql_pattern[i + 1..]),
            )
          } else if j == 0
            && i == sql_pattern.len() - 1
            && sql_pattern[1..sql_pattern.len() - 1].find('%').is_none()
          {
            // '%xxx%'
            LikeType::Contains(String::from(&sql_pattern[1..sql_pattern.len() - 1]))
          } else {
            LikeType::Regexp(like_to_regexp(sql_pattern)?)
          }
        }
      }
    },
    Some(_) => LikeType::Regexp(like_to_regexp(sql_pattern)?),
  })
}

fn like_to_regexp(sql_pattern: &str) -> Result<Regexp, regex::Error> {
  // See https://docs.rs/regex/1.3.9/regex/ to why '^' and '$' are added here.
  // TODO: Add other chars to be escaped (this is simplistic)!!
  let mut pattern = String::from("^");
  pattern.push_str(
    &sql_pattern
      .replace('.', r#"\."#)
      .replace('%', ".*")
      .replace("_", "."),
  );
  pattern.push('$');
  let matcher = Regex::new(&pattern)?;
  Ok(Regexp { pattern, matcher })
}

#[derive(Clone, Debug, PartialEq)]
pub enum RelationalOperator {
  Lt, // <
  Le, // <=
  Ge, // >=
  Gt, // >
  Eq, // == or =   (not affectation in expressions!)
  Ne, // != or <>  (=
}

impl RelationalOperator {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, RelationalOperator, E>
  where
    E: ParseError<&'a str>,
  {
    alt((
      value(RelationalOperator::Eq, tag("==")),
      value(RelationalOperator::Eq, tag("=")),
      value(RelationalOperator::Ne, tag("<>")),
      value(RelationalOperator::Ne, tag("!=")),
      value(RelationalOperator::Le, tag("<=")),
      value(RelationalOperator::Lt, tag("<")),
      value(RelationalOperator::Ge, tag(">=")),
      value(RelationalOperator::Gt, tag(">")),
      value(RelationalOperator::Eq, tag_no_case("eq")),
      value(RelationalOperator::Ne, tag_no_case("ne")),
      value(RelationalOperator::Le, tag_no_case("le")),
      value(RelationalOperator::Lt, tag_no_case("lt")),
      value(RelationalOperator::Ge, tag_no_case("ge")),
      value(RelationalOperator::Gt, tag_no_case("gt")),
    ))(input)
  }

  pub fn apply<L, R>(&self, left: L, right: R) -> bool
  where
    L: PartialOrd<R>,
  {
    match *self {
      RelationalOperator::Lt => left.lt(&right),
      RelationalOperator::Le => left.le(&right),
      RelationalOperator::Ge => left.ge(&right),
      RelationalOperator::Gt => left.gt(&right),
      RelationalOperator::Eq => left.eq(&right),
      RelationalOperator::Ne => left.ne(&right),
    }
  }

  // TODO: add all other cases?? (Or add casts)
  pub fn literal_apply(&self, left: &Literal, right: &Literal) -> Result<bool, String> {
    match (left, right) {
      // Regular cases
      (Literal::Char(l), Literal::Char(r)) => Ok(self.apply(l, r)),
      (Literal::U8(l), Literal::U8(r)) => Ok(self.apply(l, r)),
      (Literal::U16(l), Literal::U16(r)) => Ok(self.apply(l, r)),
      (Literal::U32(l), Literal::U32(r)) => Ok(self.apply(l, r)),
      (Literal::U64(l), Literal::U64(r)) => Ok(self.apply(l, r)),
      (Literal::I8(l), Literal::I8(r)) => Ok(self.apply(l, r)),
      (Literal::I16(l), Literal::I16(r)) => Ok(self.apply(l, r)),
      (Literal::I32(l), Literal::I32(r)) => Ok(self.apply(l, r)),
      (Literal::I64(l), Literal::I64(r)) => Ok(self.apply(l, r)),
      (Literal::F32(l), Literal::F32(r)) => Ok(self.apply(l, r)),
      (Literal::F64(l), Literal::F64(r)) => Ok(self.apply(l, r)),
      (Literal::String(l), Literal::String(r)) => Ok(self.apply(l, r)),
      // Cases with opt
      (Literal::Opt(opt_l), _) => match opt_l {
        None => Ok(false),
        Some(l_l) => self.literal_apply(l_l, right),
      },
      (_, Literal::Opt(opt_r)) => match opt_r {
        None => Ok(false),
        Some(l_r) => self.literal_apply(left, l_r),
      },
      // Diff cases
      (Literal::F64(l), _) => Ok(self.apply(l, &right.to_f64()?)),
      (_, Literal::F64(r)) => Ok(self.apply(&left.to_f64()?, r)),
      (Literal::F32(l), _) => Ok(self.apply(l, &right.to_f32()?)),
      (_, Literal::F32(r)) => Ok(self.apply(&left.to_f32()?, r)),
      (Literal::I64(l), _) => Ok(self.apply(l, &right.to_i64()?)),
      (_, Literal::I64(r)) => Ok(self.apply(&left.to_i64()?, r)),
      (_, _) => Ok(self.apply(&left.to_i64()?, &right.to_i64()?)),
      // _ => Err(format!("Expected: compatible literals. Actual: {:?} and {:?}", &left, &right))
    }
  }
}

impl<'a> Operator<'a> for RelationalOperator {
  fn precedence(&self) -> u8 {
    match *self {
      RelationalOperator::Lt => 6,
      RelationalOperator::Le => 6,
      RelationalOperator::Ge => 6,
      RelationalOperator::Gt => 6,
      RelationalOperator::Eq => 7,
      RelationalOperator::Ne => 7,
    }
  }

  fn is_left_associative(&self) -> bool {
    true
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    if stack.len() < 2 {
      // Ensure it is tested before and remove ?
      return Err(format!(
        "Eval(). Expected: 2 tokens. Actual stack size: {}.",
        stack.len()
      ));
    }
    let right = stack.pop().unwrap();
    let left = stack.pop().unwrap();
    self
      .literal_apply(&left, &right)
      .map(|r| stack.push(Literal::Bool(r)))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let (Some(l_token), Some(r_token)) = (stack.top1(), stack.top()) {
      if let (Token::Literal(l_literal), Token::Literal(r_literal)) = (l_token, r_token) {
        stack.pop();
        stack.pop();
        stack.push(Token::Literal(Literal::Bool(
          self.literal_apply(&l_literal, &r_literal)?,
        )));
        Ok(true)
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 2 tokens. Actual: stack too short."))
    }
  }
}
