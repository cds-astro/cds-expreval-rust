//! Module containing logical operators.

use nom::{
  branch::alt,
  bytes::complete::{tag, tag_no_case},
  character::complete::char,
  combinator::value,
  error::ParseError,
  IResult,
};

use super::{literal::Literal, Operator, Stack, Token};

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryLogicalOperator {
  Not, // ! or NOT
}

impl UnaryLogicalOperator {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, UnaryLogicalOperator, E>
  where
    E: ParseError<&'a str>,
  {
    alt((
      value(UnaryLogicalOperator::Not, char('!')),
      value(UnaryLogicalOperator::Not, tag_no_case("NOT ")),
    ))(input)
  }

  pub fn apply(&self, arg: bool) -> bool {
    !arg
  }

  pub fn literal_apply(&self, literal: &Literal) -> Result<Literal, String> {
    match literal {
      Literal::Bool(b) => Ok(Literal::Bool(!*b)),
      Literal::Opt(opt) => match opt {
        None => Ok(Literal::Opt(None)),
        Some(l) => self.literal_apply(l),
      },
      // If it is a literal, it must be of one of the above types!!
      _ => Err(format!("Expected: literal bool. Actual: {:?}", &literal)),
    }
  }
}

impl<'a> Operator<'a> for UnaryLogicalOperator {
  fn precedence(&self) -> u8 {
    2
  }

  // is_left_to_right associative
  fn is_left_associative(&self) -> bool {
    false
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    const ERR: &str = "Eval(). Expected: 1 literal. Actual: empty stack";
    let literal = stack.pop().ok_or_else(|| String::from(ERR))?;
    self.literal_apply(&literal).map(|l| stack.push(l))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let Some(token) = stack.top() {
      if let Token::Literal(literal) = &token {
        self.literal_apply(literal).map(|l| {
          stack.pop();
          stack.push(Token::Literal(l));
          true
        })
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 1 token. Actual: empty stack"))
    }
  }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LogicalOperator {
  And, // && or AND
  Or,  // || or OR
       // Xor, // ^^ or XOR (same as != )
       // Eq,  //    or EQ, equivalence, or boolean equality (same as ==)
       // Imp, // -> or IMP, material implication
}

impl LogicalOperator {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, LogicalOperator, E>
  where
    E: ParseError<&'a str>,
  {
    alt((
      value(LogicalOperator::And, tag("&&")),
      value(LogicalOperator::Or, tag("||")),
      value(LogicalOperator::And, tag_no_case("AND")),
      value(LogicalOperator::Or, tag_no_case("OR")),
    ))(input)
  }

  /*pub fn lex_token(buff: &[u8]) -> IResult<&[u8], LogicalOperator> {
    alt((
      map(tag("&&"), |_| LogicalOperator::And),
      map(tag("||"), |_| LogicalOperator::Or),
      map(tag_no_case("AND"), |_| LogicalOperator::And),
      map(tag_no_case("OR"), |_| LogicalOperator::Or),
    ))(buff)
  }*/

  pub fn apply(&self, left: bool, right: bool) -> bool {
    match *self {
      LogicalOperator::And => left && right,
      LogicalOperator::Or => left || right,
      // LogicalOperator::Xor => letf != right,
      // LogicalOperator::Eq => letf == right,
      // LogicalOperator::Imp => right || !left,
    }
  }

  pub fn literal_apply(&self, left: &Literal, right: &Literal) -> Result<Literal, String> {
    match (left, right) {
      (Literal::Bool(l), Literal::Bool(r)) => Ok(Literal::Bool(self.apply(*l, *r))),
      (Literal::Opt(opt_l), _) => match opt_l {
        None => Ok(Literal::Opt(None)),
        Some(l_l) => self.literal_apply(l_l, right),
      },
      (_, Literal::Opt(opt_r)) => match opt_r {
        None => Ok(Literal::Opt(None)),
        Some(l_r) => self.literal_apply(left, l_r),
      },
      _ => Err(format!(
        "Expected: 2x literal bool. Actual: {:?} and {:?}",
        &left, &right
      )),
    }
  }
}

impl<'a> Operator<'a> for LogicalOperator {
  fn precedence(&self) -> u8 {
    match *self {
      LogicalOperator::And => 11,
      LogicalOperator::Or => 12,
      // LogicalOperator::Xor => 7,
      // LogicalOperator::Eq => 7,
      // LogicalOperator::Imp => 9,
    }
  }

  // is_left_to_right associative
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
    if let (Literal::Bool(l), Literal::Bool(r)) = (&left, &right) {
      stack.push(Literal::Bool(self.apply(*l, *r)));
      Ok(())
    } else {
      Err(format!(
        "Expected: 2x literal bool. Actual: {:?} and {:?}",
        &left, &right
      ))
    }
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let (Some(l_token), Some(r_token)) = (stack.top1(), stack.top()) {
      if let (Token::Literal(l_literal), Token::Literal(r_literal)) = (l_token, r_token) {
        self.literal_apply(&l_literal, &r_literal).map(|l| {
          stack.pop();
          stack.pop();
          stack.push(Token::Literal(l));
          true
        })
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 2 tokens. Actual: too small stack."))
    }
  }
}
