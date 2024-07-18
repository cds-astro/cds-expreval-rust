use std::ops::{BitAnd, BitOr, BitXor, Shl, Shr};

use nom::{branch::alt, bytes::complete::tag, combinator::map, error::ParseError, IResult};

use super::{literal::Literal, Operator, Stack, Token};

/*pub enum UnaryBitwiseOperator {
  Not, // ~ is unary!!
}*/

#[derive(Clone, Debug, PartialEq)]
pub enum BitOperator {
  // for UInt only?
  And, // &
  Or,  // |
  Xor, // ^
  Shl, // <<
  Shr, // >>
       // Shl(u8), // <<
       // Shr(u8), // >>
}

impl BitOperator {
  pub fn parse<'a, E>(input: &'a str) -> IResult<&'a str, BitOperator, E>
  where
    E: ParseError<&'a str>,
  {
    alt((
      map(tag("&"), |_| BitOperator::And),
      map(tag("|"), |_| BitOperator::Or),
      map(tag("^"), |_| BitOperator::Xor),
      map(tag("<<"), |_| BitOperator::Shl),
      map(tag(">>"), |_| BitOperator::Shr),
    ))(input)
  }

  pub fn apply<L, R>(&self, left: L, right: R) -> L
  where
    L: BitAnd<R, Output = L>
      + BitOr<R, Output = L>
      + BitXor<R, Output = L>
      + Shl<R, Output = L>
      + Shr<R, Output = L>,
  {
    match *self {
      BitOperator::And => left.bitand(right),
      BitOperator::Or => left.bitor(right),
      BitOperator::Xor => left.bitxor(right),
      BitOperator::Shl => left.shl(right),
      BitOperator::Shr => left.shr(right),
    }
  }

  pub fn literal_apply(&self, left: &Literal, right: &Literal) -> Result<Literal, String> {
    match (left, right) {
      (Literal::U8(l), Literal::U8(r)) => Ok(Literal::U8(self.apply(*l, *r))),
      (Literal::U16(l), Literal::U16(r)) => Ok(Literal::U16(self.apply(*l, *r))),
      (Literal::U32(l), Literal::U32(r)) => Ok(Literal::U32(self.apply(*l, *r))),
      (Literal::U64(l), Literal::U64(r)) => Ok(Literal::U64(self.apply(*l, *r))),
      (Literal::I8(l), Literal::I8(r)) => Ok(Literal::I8(self.apply(*l, *r))),
      (Literal::I16(l), Literal::I16(r)) => Ok(Literal::I16(self.apply(*l, *r))),
      (Literal::I32(l), Literal::I32(r)) => Ok(Literal::I32(self.apply(*l, *r))),
      (Literal::I64(l), Literal::I64(r)) => Ok(Literal::I64(self.apply(*l, *r))),
      (Literal::Opt(opt_l), _) => match opt_l {
        None => Ok(Literal::Opt(None)),
        Some(l_l) => self.literal_apply(l_l, right),
      },
      (_, Literal::Opt(opt_r)) => match opt_r {
        None => Ok(Literal::Opt(None)),
        Some(l_r) => self.literal_apply(left, l_r),
      },
      (Literal::I64(l), _) => Ok(Literal::I64(self.apply(*l, right.to_i64()?))),
      (_, Literal::I64(r)) => Ok(Literal::I64(self.apply(left.to_i64()?, *r))),
      (_, Literal::I32(r)) => Ok(Literal::I32(self.apply(left.to_i32()?, *r))),
      (Literal::U64(l), _) => Ok(Literal::U64(self.apply(*l, right.to_u64()?))),
      (_, Literal::U64(r)) => Ok(Literal::U64(self.apply(left.to_u64()?, *r))),
      (Literal::U32(l), _) => Ok(Literal::U32(self.apply(*l, right.to_u32()?))),
      (_, Literal::U32(r)) => Ok(Literal::U32(self.apply(left.to_u32()?, *r))),
      _ => Err(format!(
        "Expected: compatible literals. Actual: {:?} and {:?}",
        &left, &right
      )),
    }
  }
}

impl<'a> Operator<'a> for BitOperator {
  fn precedence(&self) -> u8 {
    match *self {
      BitOperator::Shl | BitOperator::Shr => 5,
      BitOperator::And => 8,
      BitOperator::Or => 10,
      BitOperator::Xor => 9,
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
    self.literal_apply(&left, &right).map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let (Some(l_token), Some(r_token)) = (stack.top1().clone(), stack.top().clone()) {
      if let (Token::Literal(l_literal), Token::Literal(r_literal)) = (l_token, r_token) {
        stack.pop();
        stack.pop();
        stack.push(Token::Literal(self.literal_apply(&l_literal, &r_literal)?));
        Ok(true)
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 2 tokens. Actual: stack too short."))
    }
  }
}
