//! Variadic functions (i.e. function with a variable number of parameters

use nom::{
  branch::alt,
  bytes::complete::tag_no_case,
  character::complete::{char, space0},
  combinator::{peek, value},
  error::ParseError,
  sequence::{pair, terminated},
  IResult,
};

use super::{literal::Literal, Operator, Stack, Token};

#[derive(Clone, Debug, PartialEq)]
pub enum VarFunc {
  CMin,   // Min of columns (min in SQL is reserved for aggregation)
  CMax,   // Max of columns (max in SQL is reserved for aggregation)
  CAvg,   // Avg of columns (avg in SQL is reserved for aggregation)
  Concat, // String concatenation
}

impl VarFunc {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, VarFunc, E>
  where
    E: ParseError<&'a str>,
  {
    parse_fn(input)
  }

  pub fn with_n_args(&self, n_args: u16) -> VarFuncImpl {
    VarFuncImpl {
      vfunc: self.clone(),
      n_args,
    }
  }
}

fn parse_fn<'a, E>(input: &'a str) -> IResult<&'a str, VarFunc, E>
where
  E: ParseError<&'a str>,
{
  terminated(
    alt((
      value(VarFunc::CMin, tag_no_case("cmin")),
      value(VarFunc::CMax, tag_no_case("cmax")),
      value(VarFunc::CAvg, tag_no_case("cavg")),
      value(VarFunc::Concat, tag_no_case("concat")),
      // value(Func::Exp, tag_no_case("concat")),
    )),
    pair(space0, peek(char('('))), // do not consume the '('
  )(input)
}

#[derive(Clone, Debug, PartialEq)]
pub struct VarFuncImpl {
  pub vfunc: VarFunc,
  pub n_args: u16,
}

impl<'a> Operator<'a> for VarFuncImpl {
  fn precedence(&self) -> u8 {
    1
  }

  fn is_left_associative(&self) -> bool {
    unreachable!()
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    // &stack.pop().unwrap()
    match &self.vfunc {
      VarFunc::CMin => Ok(
        (0..self.n_args)
          .map(|_| stack.pop().unwrap())
          .filter(|l| l.is_finite() && !l.is_null())
          .min()
          .unwrap_or(Literal::Null),
      ),
      VarFunc::CMax => Ok(
        (0..self.n_args)
          .map(|_| stack.pop().unwrap())
          .filter(|l| l.is_finite() && !l.is_null())
          .max()
          .unwrap_or(Literal::Null),
      ),
      VarFunc::CAvg => {
        let (acc, n) = (0..self.n_args).map(|_| stack.pop().unwrap()).fold(
          (Literal::F32(0.0), 0_u16),
          |(acc, n), x| {
            if x.is_null() {
              (acc, n)
            } else {
              (acc.add(&x).unwrap(), n + 1)
            }
          },
        );
        Ok(acc.div(&Literal::U16(n)).unwrap())
      }
      VarFunc::Concat => Ok(Literal::String(
        (0..self.n_args)
          .map(|_| stack.pop().unwrap())
          .fold(String::new(), |mut acc, l| {
            acc.push_str(&l.to_string());
            acc
          }),
      )),
    }
    .map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    let mut vec: Vec<Token> = (0..self.n_args)
      .filter_map(|i| stack.topn(i as usize))
      .collect();
    if vec.len() != self.n_args as usize {
      return Err(format!(
        "Expected: {} tokens. Actual: stack too short.",
        self.n_args
      ));
    }
    let mut vec: Vec<Literal> = vec
      .drain(..)
      .filter_map(|t| {
        if let Token::Literal(l) = t {
          Some(l)
        } else {
          None
        }
      })
      .collect();
    if vec.len() != self.n_args as usize {
      Ok(false)
    } else {
      // Compute
      self.eval(&mut vec)?;
      assert_eq!(vec.len(), 1);
      // Remove Literals from stack
      for _ in 0..self.n_args {
        stack.pop();
      }
      // Add result to stack
      stack.push(Token::Literal(vec.pop().unwrap()));
      Ok(true)
    }
  }
}
