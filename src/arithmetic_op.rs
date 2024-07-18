use std::{
  cell::Cell,
  ops::{Add, Div, Mul, Neg, Rem, Sub},
  rc::Rc,
};

use nom::{
  branch::alt,
  bytes::complete::tag,
  combinator::{map, value},
  error::ParseError,
  IResult,
};

use super::{
  literal::Literal,
  {Operator, Stack, Token},
};

pub trait One {
  fn one() -> Self;
}
macro_rules! one_impl_int {
  ($($t:ty)*) => ($(
    impl One for $t {
      fn one() -> Self { 1 }
    }
  )*)
}
macro_rules! one_impl_float {
  ($($t:ty)*) => ($(
    impl One for $t {
      fn one() -> Self { 1.0 }
    }
  )*)
}
one_impl_int! { usize u8 u16 u32 u64 u128 isize i8 i16 i32 i64 i128 }
one_impl_float! { f32 f64 }

pub trait Pow<Rhs = Self> {
  type Output;
  fn pow(self, rhs: Rhs) -> Self::Output;
}

macro_rules! pow_impl {
  ($t:ty, $t2:ty) => {
    impl Pow for $t {
      type Output = $t;
      #[inline]
      fn pow(self, rhs: $t) -> $t {
        self.pow(rhs as $t2)
      }
    }
  };
}
macro_rules! powf_impl {
  ($t:ty, $t2:ty) => {
    impl Pow for $t {
      type Output = $t;
      #[inline]
      fn pow(self, rhs: $t) -> $t {
        self.powf(rhs as $t2)
      }
    }
  };
}

pow_impl!(u8, u32);
pow_impl!(u16, u32);
pow_impl!(u32, u32);
pow_impl!(u64, u32);
pow_impl!(i8, u32);
pow_impl!(i16, u32);
pow_impl!(i32, u32);
pow_impl!(i64, u32);
powf_impl!(f32, f32);
powf_impl!(f64, f64);

/// * `unary`: true if the parser is at the position of a possible unary '-' or '+'.
pub fn parse_arithmetic_op<'a, E>(
  unary: Rc<Cell<bool>>,
) -> impl Fn(&'a str) -> IResult<&'a str, Token<'a>, E>
where
  E: ParseError<&'a str>,
{
  let uref1 = unary.clone();
  let uref2 = unary.clone();
  let uref3 = unary.clone();
  let uref4 = unary.clone();
  let uref5 = unary;
  alt((
    map(tag("+"), move |_| {
      if uref1.get() {
        Token::UnaryArithmeticOperator(UnaryArithmeticOperator::Plus)
      } else {
        uref1.set(true);
        Token::ArithmeticOperator(ArithmeticOperator::Add)
      }
    }),
    map(tag("-"), move |_| {
      if uref2.get() {
        Token::UnaryArithmeticOperator(UnaryArithmeticOperator::Minus)
      } else {
        uref2.set(true);
        Token::ArithmeticOperator(ArithmeticOperator::Sub)
      }
    }),
    // map(tag("**"), |_| ArithmeticOperator::Pow),
    map(tag("*"), move |_| {
      // assert!(!uref3.get()); but this error will shows up later in the shunting yard algo
      uref3.set(true);
      Token::ArithmeticOperator(ArithmeticOperator::Mul)
    }),
    map(tag("/"), move |_| {
      // assert!(!uref4.get()); but this error will shows up later in the shunting yard algo
      uref4.set(true);
      Token::ArithmeticOperator(ArithmeticOperator::Div)
    }),
    map(tag("%"), move |_| {
      // assert!(!uref5.get()); but this error will shows up later in the shunting yard algo
      uref5.set(true);
      Token::ArithmeticOperator(ArithmeticOperator::Rem)
    }),
  ))
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryArithmeticOperator {
  Plus,
  Minus,
  // Inv,
}

impl UnaryArithmeticOperator {
  pub fn lex_token(buff: &str) -> IResult<&str, UnaryArithmeticOperator> {
    alt((
      value(UnaryArithmeticOperator::Plus, tag("+")),
      value(UnaryArithmeticOperator::Minus, tag("-")),
    ))(buff)
  }

  pub fn apply<T>(&self, v: T) -> T
  where
    T: One + Neg<Output = T> + Div<Output = T>,
  {
    match *self {
      UnaryArithmeticOperator::Plus => v,
      UnaryArithmeticOperator::Minus => v.neg(),
      // UnaryArithmeticOperator::Inv => T::one().div(v),
    }
  }

  pub fn literal_apply(&self, literal: &Literal) -> Result<Literal, String> {
    match literal {
      Literal::U8(v) => Ok(Literal::I16(self.apply(*v as i16))),
      Literal::U16(v) => Ok(Literal::I32(self.apply(*v as i32))),
      Literal::U32(v) => Ok(Literal::I64(self.apply(*v as i64))),
      Literal::U64(v) => Ok(Literal::I64(self.apply(*v as i64))),
      Literal::I8(v) => Ok(Literal::I8(self.apply(*v))),
      Literal::I16(v) => Ok(Literal::I16(self.apply(*v))),
      Literal::I32(v) => Ok(Literal::I32(self.apply(*v))),
      Literal::I64(v) => Ok(Literal::I64(self.apply(*v))),
      Literal::F32(v) => Ok(Literal::F32(self.apply(*v))),
      Literal::F64(v) => Ok(Literal::F64(self.apply(*v))),
      Literal::Opt(opt) => match opt {
        None => Ok(Literal::Opt(None)),
        Some(l) => self.literal_apply(l),
      },
      // If it is a literal, it must be of one of the above types!!
      _ => Err(format!("Expected: literal bool. Actual: {:?}", &literal)),
    }
  }
}

impl<'a> Operator<'a> for UnaryArithmeticOperator {
  fn precedence(&self) -> u8 {
    2
  }

  // is_left_to_right associative
  fn is_left_associative(&self) -> bool {
    false
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    const ERR: &str = "Eval(). Expected: 1 literal. Actual: empty stack";
    self
      .literal_apply(&stack.pop().ok_or_else(|| String::from(ERR))?)
      .map(|res| stack.push(res))
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let Some(token) = stack.top().clone() {
      if let Token::Literal(literal) = token {
        stack.pop();
        stack.push(Token::Literal(self.literal_apply(&literal)?));
        Ok(true)
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 1 token. Actual: empty stack"))
    }
  }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArithmeticOperator {
  Add, // +
  Sub, // -
  Mul, // *
  Div, // /
  //Pow, // ^ or ** (TODO: make a distinction between pow and powi ??)
  Rem, // %
}

impl ArithmeticOperator {
  pub fn lex_token(buff: &[u8]) -> IResult<&[u8], ArithmeticOperator> {
    alt((
      map(tag("+"), |_| ArithmeticOperator::Add),
      map(tag("-"), |_| ArithmeticOperator::Sub),
      // map(tag("**"), |_| ArithmeticOperator::Pow),
      map(tag("*"), |_| ArithmeticOperator::Mul),
      map(tag("/"), |_| ArithmeticOperator::Div),
      // map(tag("^"), |_| ArithmeticOperator::Pow),
      map(tag("%"), |_| ArithmeticOperator::Rem),
    ))(buff)
  }

  pub fn apply<L, R>(&self, left: L, right: R) -> L
  where
    L: Add<R, Output = L>
      + Sub<R, Output = L>
      + Mul<R, Output = L>
      + Div<R, Output = L>
      + Rem<R, Output = L>
      + Pow<R, Output = L>,
  {
    match *self {
      ArithmeticOperator::Add => left.add(right),
      ArithmeticOperator::Sub => left.sub(right),
      ArithmeticOperator::Mul => left.mul(right),
      ArithmeticOperator::Div => left.div(right),
      ArithmeticOperator::Rem => left.rem(right),
      // ArithmeticOperator::Pow => left.pow(right),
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
      (Literal::F32(l), Literal::F32(r)) => Ok(Literal::F32(self.apply(*l, *r))),
      (Literal::F64(l), Literal::F64(r)) => Ok(Literal::F64(self.apply(*l, *r))),
      (Literal::Opt(opt_l), _) => match opt_l {
        None => Ok(Literal::Opt(None)),
        Some(l_l) => self.literal_apply(l_l, right),
      },
      (_, Literal::Opt(opt_r)) => match opt_r {
        None => Ok(Literal::Opt(None)),
        Some(l_r) => self.literal_apply(left, l_r),
      },
      (Literal::F64(l), _) => Ok(Literal::F64(self.apply(*l, right.to_f64()?))),
      (_, Literal::F64(r)) => Ok(Literal::F64(self.apply(left.to_f64()?, *r))),
      (Literal::F32(l), _) => Ok(Literal::F32(self.apply(*l, right.to_f32()?))),
      (_, Literal::F32(r)) => Ok(Literal::F32(self.apply(left.to_f32()?, *r))),
      (Literal::I64(l), _) => Ok(Literal::I64(self.apply(*l, right.to_i64()?))),
      (_, Literal::I64(r)) => Ok(Literal::I64(self.apply(left.to_i64()?, *r))),
      (Literal::I32(l), _) => Ok(Literal::I32(self.apply(*l, right.to_i32()?))),
      (_, Literal::I32(r)) => Ok(Literal::I32(self.apply(left.to_i32()?, *r))),
      _ => Err(format!(
        "Expected: compatible literals. Actual: {:?} and {:?}",
        &left, &right
      )),
    }
  }
}

impl<'a> Operator<'a> for ArithmeticOperator {
  fn precedence(&self) -> u8 {
    match *self {
      ArithmeticOperator::Add | ArithmeticOperator::Sub => 4,
      ArithmeticOperator::Mul | ArithmeticOperator::Div | ArithmeticOperator::Rem => 3,
      // ArithmeticOperator::Pow => 2,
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

/*
fn div<T>() -> impl Fn(T, T) -> T
  where
    T: Div<T, Output=T>
{
  |l, r| l / r
}

fn div_l<L, R>() -> impl Fn(L, R) -> L
  where
    L: Div<L, Output=L>,
    R: Into<L>,
{
  |l, r| l / r.into()
}

fn div_r<L, R>() -> impl Fn(L, R) -> R
  where R: Div<R, Output=R>,
        L: Into<R>,
{
  |l, r| l.into() / r
}

fn div_lvar<L>(r: L) -> impl Fn(L) -> L
  where  L: Copy + Div<L, Output=L>,
{
  move |l| l / r
}

fn div_rvar<R>(l: R) -> impl Fn(R) -> R
  where R: Copy + Div<R, Output=R>,
{
  move |r| l / r
}
*/
