
// What about transforming into AST and implementing
// the Visitor pattern?
//


// stack: buf u8 with right types?
// => keep vec of constant in a single u8 buffer
// => keep vec of cumul nbytes of each constant
// =>

use std::iter::Rev;
use std::slice::{Iter, IterMut};
use std::ops::{Div, Add, Sub, Mul, Rem, Neg};

use super::Token;
use super::literal::Literal;
use super::table::{Table, Row};
use super::fieldtype::FieldType;
use super::arithmetic_op::{ArithmeticOperator, Pow};
use crate::arithmetic_op::UnaryArithmeticOperator;
use crate::var::Variable;
use crate::compiled::Node::{U32, U16};
use crate::logical_op::{UnaryLogicalOperator, LogicalOperator};
use crate::relational_op::{RelationalOperator, UnaryRelationalOperator};
use crate::func::Func;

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


// Eval:
//   |&Context| -> R

// https://doc.rust-lang.org/reference/types/function-pointer.html
// type Binop = fn(i32, i32) -> i32;

// https://doc.rust-lang.org/book/ch19-05-advanced-functions-and-closures.html
// * It’s best to write functions using a generic type and one of the closure traits so 
//   your functions can accept either functions or closures.

/*
fn compose<A, B, C, G, F>(f: F, g: G) -> impl Fn(A) -> C
  where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
  move |x| g(f(x))
}


fn unary_rel_opt<I, O, F>() -> impl Fn(I) -> O
  where
    I: &Row,
    F: Fn(I) -> O,
{

}

fn compose<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> impl Fn(&C) -> T
  where
    C: Row,
    L: Fn(&C) -> LT,
    R: Fn(&C) -> RT,
{
  
}
*/


fn get<T: Copy, R: Row, O: Fn(T) -> T>(input: T, f: O) -> impl Fn(&R) -> T {
  move |row| f(input)
}


// Could replace Box<dyn Fn(&C) -> f32>
// by enum<T> { with constant or Box<dyn ...> }
/*enum Node<C: Row> {
  F32(Box<dyn Fn(&C) -> f32>),
  NullableF32(Box<dyn Fn(&C) -> Option<f32>>),
}*/



/*
enum Node<T> { // T = the type returned by the Node
  Null,
  Const(T), // no eval
  Unary(Fn(Row) -> T), // eval 1, fonction composition
  Binary(), // eval 2
  Variadic(), // eval n but all args have the same type
}
*/

// C: &Row = constant
// Left type: ?
// Right type: ?


/*fn var<T>() -> impl Fn(Row) -> T {

}*/



/*
https://www.reddit.com/r/rust/comments/bac466/how_to_compose_functions_in_rust/
https://stackoverflow.com/questions/45786955/how-to-compose-functions-in-rust

https://medium.com/@vikram.fugro/dyn-impl-and-trait-objects-rust-fd7280521bea

fn compose<A, B, C, G, F>(f: F, g: G) -> impl Fn(A) -> C
where
    F: Fn(A) -> B,
    G: Fn(B) -> C,
{
    move |x| g(f(x))
}

 */

enum ConstOrFn<C, T>
  where 
    C: Row,
    T: Copy + From<Literal> {
  Const(T),
  Func(fn(&C) -> T)
}

/*impl<C, T> ConstOrFn<C, T>
  where
    C: Row,
    T: Copy + From<Literal> {
  fn func(row: &C) -> T {
    match 
  }  
}*/


// pub enum Node<C: 'static + Row> {
pub enum Node<C: Row> {
  EOFA, //  End Of variadic Function Arguments
  Bool(Box<dyn Fn(&C) -> bool>),
  Char(Box<dyn Fn(&C) -> char>),
  U8(Box<dyn Fn(&C) -> u8>),
  U16(Box<dyn Fn(&C) -> u16>),
  U32(Box<dyn Fn(&C) -> u32>),
  U64(Box<dyn Fn(&C) -> u64>),
  I8(Box<dyn Fn(&C) -> i8>),
  I16(Box<dyn Fn(&C) -> i16>),
  I32(Box<dyn Fn(&C) -> i32>),
  I64(Box<dyn Fn(&C) -> i64>),
  F32(Box<dyn Fn(&C) -> f32>),
  F64(Box<dyn Fn(&C) -> f64>),
  String(Box<dyn Fn(&C) -> String>),
  OptBool(Box<dyn Fn(&C) -> Option<bool>>),
  OptChar(Box<dyn Fn(&C) -> Option<char>>),
  OptU8(Box<dyn Fn(&C) -> Option<u8>>),
  OptU16(Box<dyn Fn(&C) -> Option<u16>>),
  OptU32(Box<dyn Fn(&C) -> Option<u32>>),
  OptU64(Box<dyn Fn(&C) -> Option<u64>>),
  OptI8(Box<dyn Fn(&C) -> Option<i8>>),
  OptI16(Box<dyn Fn(&C) -> Option<i16>>),
  OptI32(Box<dyn Fn(&C) -> Option<i32>>),
  OptI64(Box<dyn Fn(&C) -> Option<i64>>),
  OptF32(Box<dyn Fn(&C) -> Option<f32>>),
  OptF64(Box<dyn Fn(&C) -> Option<f64>>),
  OptString(Box<dyn Fn(&C) -> Option<String>>),
}

impl<C: 'static + Row> Node<C> {

  pub fn is_opt(&self) -> bool {
    match self {
      Node::OptBool(_) 
      | Node::OptChar(_)
      | Node::OptU8(_)
      | Node::OptU16(_)
      | Node::OptU32(_)
      | Node::OptU64(_)
      | Node::OptI8(_)
      | Node::OptI16(_)
      | Node::OptI32(_)
      | Node::OptI64(_)
      | Node::OptF32(_)
      | Node::OptF64(_)
      | Node::OptString(_) => true,
      _ => false,
    }
  }
  
  pub fn is_eovf(&self) -> bool {
    match self {
      Node::EOFA => true,
      _ => false
    }
  }
  
  pub fn get_type(&self) -> FieldType {
    match self {
      Node::EOFA => unreachable!(),
      // Node::Null => FieldType::Null,
      Node::Bool(_) => FieldType::Bool,
      Node::Char(_) => FieldType::Char,
      Node::U8(_) => FieldType::U8,
      Node::U16(_) => FieldType::U16,
      Node::U32(_) => FieldType::U32,
      Node::U64(_) => FieldType::U64,
      Node::I8(_) => FieldType::I8,
      Node::I16(_) => FieldType::I16,
      Node::I32(_) => FieldType::I32,
      Node::I64(_) => FieldType::I64,
      Node::F32(_) => FieldType::F32,
      Node::F64(_) => FieldType::F64,
      Node::String(_) => FieldType::String,
      Node::OptBool(_) => FieldType::Opt(Box::new(FieldType::Bool)),
      Node::OptChar(_) => FieldType::Opt(Box::new(FieldType::Char)),
      Node::OptU8(_) => FieldType::Opt(Box::new(FieldType::U8)),
      Node::OptU16(_) => FieldType::Opt(Box::new(FieldType::U16)),
      Node::OptU32(_) => FieldType::Opt(Box::new(FieldType::U32)),
      Node::OptU64(_) => FieldType::Opt(Box::new(FieldType::U64)),
      Node::OptI8(_) => FieldType::Opt(Box::new(FieldType::I8)),
      Node::OptI16(_) => FieldType::Opt(Box::new(FieldType::I16)),
      Node::OptI32(_) => FieldType::Opt(Box::new(FieldType::I32)),
      Node::OptI64(_) => FieldType::Opt(Box::new(FieldType::I64)),
      Node::OptF32(_) => FieldType::Opt(Box::new(FieldType::F32)),
      Node::OptF64(_) => FieldType::Opt(Box::new(FieldType::F64)),
      Node::OptString(_) => FieldType::Opt(Box::new(FieldType::String)),
    }
  }

  fn to_opt(self) -> Result<Node<C>, String> {
    match self {
      Node::EOFA => unreachable!(),
      // Node::Null => FieldType::Null,
      Node::Bool(f) => Ok(Node::OptBool(Box::new(move |row| Some(f(row))))),
      Node::Char(f) => Ok(Node::OptChar(Box::new(move |row| Some(f(row))))),
      Node::U8(f) => Ok(Node::OptU8(Box::new(move |row| Some(f(row))))),
      Node::U16(f) => Ok(Node::OptU16(Box::new(move |row| Some(f(row))))),
      Node::U32(f) => Ok(Node::OptU32(Box::new(move |row| Some(f(row))))),
      Node::U64(f) => Ok(Node::OptU64(Box::new(move |row| Some(f(row))))),
      Node::I8(f) => Ok(Node::OptI8(Box::new(move |row| Some(f(row))))),
      Node::I16(f) => Ok(Node::OptI16(Box::new(move |row| Some(f(row))))),
      Node::I32(f) => Ok(Node::OptI32(Box::new(move |row| Some(f(row))))),
      Node::I64(f) => Ok(Node::OptI64(Box::new(move |row| Some(f(row))))),
      Node::F32(f) => Ok(Node::OptF32(Box::new(move |row| Some(f(row))))),
      Node::F64(f) => Ok(Node::OptF64(Box::new(move |row| Some(f(row))))),
      Node::String(f) => Ok(Node::OptString(Box::new(move |row| Some(f(row))))),
      | Node::OptBool(_) // Ok(Node::F64(f)),
      | Node::OptChar(_)
      | Node::OptU8(_)
      | Node::OptU16(_) 
      | Node::OptU32(_)
      | Node::OptU64(_)
      | Node::OptI8(_)
      | Node::OptI16(_)
      | Node::OptI32(_)
      | Node::OptI64(_)
      | Node::OptF32(_)
      | Node::OptF64(_) 
      | Node::OptString(_)
      => Ok(self),
    }
  }
  
  fn to_f64(self) -> Result<Node<C>, String>{
    match self {
      Node::U8(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::U16(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::U32(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::U64(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::I8(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::I16(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::I32(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::I64(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::F32(f) => Ok(Node::F64(Box::new(move |row| f(row) as f64))),
      Node::F64(f) => Ok(Node::F64(f)),
      Node::OptU8(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptU16(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptU32(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptU64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptI8(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptI16(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptI32(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptI64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptF32(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r as f64)))),
      Node::OptF64(f) => Ok(Node::OptF64(f)),
    _ => Err(String::from("Unable to transform Node into Node of f64"))
    }
  }

  fn to_f32(self) -> Result<Node<C>, String>{
    match self {
      Node::U8(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::U16(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::U32(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::U64(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::I8(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::I16(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::I32(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::I64(f) => Ok(Node::F32(Box::new(move |row| f(row) as f32))),
      Node::F32(f) => Ok(Node::F32(f)),
      Node::OptU8(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptU16(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptU32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptU64(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptI8(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptI16(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptI32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptI64(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r as f32)))),
      Node::OptF32(f) => Ok(Node::OptF32(f)),
      _ => Err(String::from("Unable to transform Node into Node of f32"))
    }
  }

  fn to_i64(self) -> Result<Node<C>, String>{
    match self {
      Node::U8(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::U16(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::U32(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::U64(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::I8(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::I16(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::I32(f) => Ok(Node::I64(Box::new(move |row| f(row) as i64))),
      Node::I64(f) => Ok(Node::I64(f)),
      Node::OptU8(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptU16(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptU32(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptU64(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptI8(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptI16(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptI32(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r as i64)))),
      Node::OptI64(f) => Ok(Node::OptI64(f)),
      _ => Err(String::from("Unable to transform Node into Node of i64"))
    }
  }
  
  fn to_i32(self) -> Result<Node<C>, String> {
    match self {
      Node::U8(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::U16(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      // Can lose digit!!
      // Node::U32(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::I8(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::I16(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::I32(f) => Ok(Node::I32(f)),
      Node::OptU8(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptU16(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      // Can loose digit!!
      // Node::OptU32(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptI8(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptI16(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptI32(f) => Ok(Node::OptI32(f)),
      _ => Err(String::from("Unable to transform Node into Node of i32"))
    }
  }

  fn to_i16(self) -> Result<Node<C>, String> {
    match self {
      Node::U8(f) => Ok(Node::I16(Box::new(move |row| f(row) as i16))),
      // Can lose digit!!
      // Node::U16(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::I8(f) => Ok(Node::I16(Box::new(move |row| f(row) as i16))),
      Node::I16(f) => Ok(Node::I16(Box::new(move |row| f(row) as i16))),
      Node::OptU8(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r as i16)))),
      // Can lose digit!!
      // Node::OptU16(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptI8(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r as i16)))),
      Node::OptI16(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r as i16)))),
      _ => Err(String::from("Unable to transform Node into Node of i16"))
    }
  }
  
  fn to_u64(self) -> Result<Node<C>, String>{
    match self {
      Node::U8(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U16(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U32(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U64(f) => Ok(Node::U64(f)),
      Node::OptU8(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU16(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU32(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU64(f) => Ok(Node::OptU64(f)),
      _ => Err(String::from("Unable to transform Node into Node of u64"))
    }
  }
  
  fn to_u32(self) -> Result<Node<C>, String> {
    match self {
      Node::U8(f) => Ok(Node::U32(Box::new(move |row| f(row) as u32))),
      Node::U16(f) => Ok(Node::U32(Box::new(move |row| f(row) as u32))),
      Node::U32(f) => Ok(Node::U32(f)),
      Node::OptU8(f) => Ok(Node::OptU32(Box::new(move |row| f(row).map(|r| r as u32)))),
      Node::OptU16(f) => Ok(Node::OptU32(Box::new(move |row| f(row).map(|r| r as u32)))),
      Node::OptU32(f) => Ok(Node::OptU32(f)),
      _ => Err(String::from("Unable to transform Node into Node of u32"))
    }
  }

  fn to_u16(self) -> Result<Node<C>, String>{
    match self {
      Node::U8(f) => Ok(Node::U16(Box::new(move |row| f(row) as u16))),
      Node::U16(f) => Ok(Node::U16(f)),
      Node::OptU8(f) => Ok(Node::OptU16(Box::new(move |row| f(row).map(|r| r as u16)))),
      Node::OptU16(f) => Ok(Node::OptU16(f)),
      _ => Err(String::from("Unable to transform Node into Node of u16"))
    }
  }
}






fn get_cst_test<C: 'static + Row>(literal: Literal) -> Result<Node<C>, String> {
  match literal.clone() {
    Literal::F32(l) => {
      // let f: fn(&C) -> f32 = |row| l;
      let f = get_cst_v2::<C, f32>(literal);
      Ok(Node::<C>::F32(Box::new(f)))
    },
    // Literal::F64(l) => Ok(Node::F64(|_| -> l)),
    _ => Err(String::from("Boudiou!"))
  }
}

fn get_cst_test_2<C: 'static + Row>(left: Literal, right: Literal, op: ArithmeticOperator) -> Result<Node<C>, String> {
  let left= get_cst_test(left)?;
  let right= get_cst_test(right)?;
  // Test types, add cast if necessary ...
  match (left, right) {
    (Node::F32(l) , Node::F32(r) ) => {
      Ok(match op {
        ArithmeticOperator::Add => Node::<C>::F32(Box::new(move |row| l(row) + r(row))),
        ArithmeticOperator::Sub => Node::<C>::F32(Box::new(move |row| l(row) - r(row))),
        ArithmeticOperator::Mul => Node::<C>::F32(Box::new(move |row| l(row) * r(row))),
        ArithmeticOperator::Div => Node::<C>::F32(Box::new(move |row| l(row) / r(row))),
        ArithmeticOperator::Rem => Node::<C>::F32(Box::new(move |row| l(row) % r(row))),
      })
    },
    _ => todo!()
  }
}

fn get_cst_v2<C, T>(literal: Literal) -> impl Fn(&C) -> T
  where
    C: 'static + Row,
    T: Copy + From<Literal>
{
  let v = literal.into(); // donne only once!
  move |_| v
}


// CONSTANTS

fn get_cst<C, T>(literal: Literal) -> impl Fn(&C) -> T
  where
    C: Row,
    T: Copy + From<Literal>
{
  let v = literal.into(); // donne only once!
  move |_| v
}

fn get_cst_node<T: Table>(literal: &Literal) -> Result<Node<T::RowType>, String> {
  match literal.clone() {
    Literal::Bool(v) => Ok(Node::<T::RowType>::Bool(Box::new(move |_| v))),
    Literal::Char(v) => Ok(Node::<T::RowType>::Char(Box::new(move |_| v))),
    Literal::U8(v) => Ok(Node::<T::RowType>::U8(Box::new(move |_| v))),
    Literal::U16(v) => Ok(Node::<T::RowType>::U16(Box::new(move |_| v))),
    Literal::U32(v) => Ok(Node::<T::RowType>::U32(Box::new(move |_| v))),
    Literal::U64(v) => Ok(Node::<T::RowType>::U64(Box::new(move |_| v))),
    Literal::I8(v) => Ok(Node::<T::RowType>::I8(Box::new(move |_| v))),
    Literal::I16(v) => Ok(Node::<T::RowType>::I16(Box::new(move |_| v))),
    Literal::I32(v) => Ok(Node::<T::RowType>::I32(Box::new(move |_| v))),
    Literal::I64(v) => Ok(Node::<T::RowType>::I64(Box::new(move |_| v))),
    Literal::F32(v) => Ok(Node::<T::RowType>::F32(Box::new(move |_| v))),
    Literal::F64(v) => Ok(Node::<T::RowType>::F64(Box::new(move |_| v))),
    Literal::String(v) => Ok(Node::<T::RowType>::String(Box::new(move |_| v.clone()))),
    _ => Err(format!("Type {:?} not compatible with constant", literal.get_type())),
  }
}

// VARIABLE

fn get_var_node<T: Table>(var: &Variable, table: &T) -> Result<Node<T::RowType>, String>
  where
    T: Table,
{
  let field_index = match var {
    Variable::ColName(ref cname) => {
      let cindex = table.col_index(cname) as u16;
      cindex
    },
    Variable::ColIndex(ref cindex) => {
      *cindex
    }
  };
  let dt = table.datatype(field_index);
  match &dt {
    FieldType::Bool => Ok(Node::<T::RowType>::Bool(Box::new(move |row| row.field_bool(field_index)))),
    FieldType::Char => Ok(Node::<T::RowType>::Char(Box::new(move |row| row.field_char(field_index)))),
    FieldType::U8 => Ok(Node::<T::RowType>::U8(Box::new(move |row| row.field_u8(field_index)))),
    FieldType::U16 => Ok(Node::<T::RowType>::U16(Box::new(move |row| row.field_u16(field_index)))),
    FieldType::U32 => Ok(Node::<T::RowType>::U32(Box::new(move |row| row.field_u32(field_index)))),
    FieldType::U64 => Ok(Node::<T::RowType>::U64(Box::new(move |row| row.field_u64(field_index)))),
    FieldType::I8 => Ok(Node::<T::RowType>::I8(Box::new(move |row| row.field_i8(field_index)))),
    FieldType::I16 => Ok(Node::<T::RowType>::I16(Box::new(move |row| row.field_i16(field_index)))),
    FieldType::I32 => Ok(Node::<T::RowType>::I32(Box::new(move |row| row.field_i32(field_index)))),
    FieldType::I64 => Ok(Node::<T::RowType>::I64(Box::new(move |row| row.field_i64(field_index)))),
    FieldType::F32 => Ok(Node::<T::RowType>::F32(Box::new(move |row| row.field_f32(field_index)))),
    FieldType::F64 => Ok(Node::<T::RowType>::F64(Box::new(move |row| row.field_f64(field_index)))),
    FieldType::String => Ok(Node::<T::RowType>::String(Box::new(move |row| row.field_str(field_index)))),
    FieldType::Opt(ft) => 
      match ft.as_ref() {
        FieldType::Bool => Ok(Node::<T::RowType>::OptBool(Box::new(move |row| row.field_opt_bool(field_index)))),
        FieldType::Char => Ok(Node::<T::RowType>::OptChar(Box::new(move |row| row.field_opt_char(field_index)))),
        FieldType::U8 => Ok(Node::<T::RowType>::OptU8(Box::new(move |row| row.field_opt_u8(field_index)))),
        FieldType::U16 => Ok(Node::<T::RowType>::OptU16(Box::new(move |row| row.field_opt_u16(field_index)))),
        FieldType::U32 => Ok(Node::<T::RowType>::OptU32(Box::new(move |row| row.field_opt_u32(field_index)))),
        FieldType::U64 => Ok(Node::<T::RowType>::OptU64(Box::new(move |row| row.field_opt_u64(field_index)))),
        FieldType::I8 => Ok(Node::<T::RowType>::OptI8(Box::new(move |row| row.field_opt_i8(field_index)))),
        FieldType::I16 => Ok(Node::<T::RowType>::OptI16(Box::new(move |row| row.field_opt_i16(field_index)))),
        FieldType::I32 => Ok(Node::<T::RowType>::OptI32(Box::new(move |row| row.field_opt_i32(field_index)))),
        FieldType::I64 => Ok(Node::<T::RowType>::OptI64(Box::new(move |row| row.field_opt_i64(field_index)))),
        FieldType::F32 => Ok(Node::<T::RowType>::OptF32(Box::new(move |row| row.field_opt_f32(field_index)))),
        FieldType::F64 => Ok(Node::<T::RowType>::OptF64(Box::new(move |row| row.field_opt_f64(field_index)))),
        FieldType::String => Ok(Node::<T::RowType>::OptString(Box::new(move |row| row.field_opt_str(field_index)))),
        _ => Err(format!("Unsupported var type: {:?}", dt)),
      },
    _ => Err(format!("Unsupported var type: {:?}", dt)),
  }
}


// LOGICAL OP
// - Unary

fn get_boxed_unary_logical_op<C, F>(arg: F, op: UnaryLogicalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: 'static + Row,
    F: 'static + Fn(&C) -> bool,
{
  match op {
    UnaryLogicalOperator::Not => Box::new(move |row| !arg(row)),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}

fn get_boxed_unary_logical_op_opt<C, F>(arg: F, op: UnaryLogicalOperator) -> Box<dyn Fn(&C) -> Option<bool>>
  where
    C: 'static + Row,
    F: 'static + Fn(&C) -> Option<bool>,
{
  match op {
    UnaryLogicalOperator::Not => Box::new(move |row| arg(row).map(|r| !r)),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}

// - Binary

fn get_boxed_logical_op<C, L, R>(left: L, right: R, op: LogicalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: Row,
    L: 'static + Fn(&C) -> bool,
    R: 'static + Fn(&C) -> bool,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row) && right(row)),
    LogicalOperator::Or => Box::new(move |row| left(row) || right(row)),
  }
}

fn get_boxed_logical_op_opt_left<C, L, R>(left: L, right: R, op: LogicalOperator) -> Box<dyn Fn(&C) -> Option<bool>>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<bool>,
    R: 'static + Fn(&C) -> bool,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row).map(|l| l && right(row))),
    LogicalOperator::Or => Box::new(move |row| left(row).map(|l| l || right(row))),
  }
}

fn get_boxed_logical_op_opt_right<C, L, R>(left: L, right: R, op: LogicalOperator) -> Box<dyn Fn(&C) -> Option<bool>>
  where
    C: Row,
    L: 'static + Fn(&C) -> bool,
    R: 'static + Fn(&C) -> Option<bool>,
{
  match op {
    LogicalOperator::And => Box::new(move |row| right(row).map(|r| left(row) && r)),
    LogicalOperator::Or => Box::new(move |row| right(row).map(|r| left(row) || r)),
  }
}

fn get_boxed_logical_op_opt_both<C, L, R>(left: L, right: R, op: LogicalOperator) -> Box<dyn Fn(&C) -> Option<bool>>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<bool>,
    R: 'static + Fn(&C) -> Option<bool>,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  && r))),
    LogicalOperator::Or => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l || r))),
  }
}

// RELATIONAL OP
// - unary
/*fn get_boxed_unary_relational_op<C, F, T>(arg: F, op: UnaryRelationalOperator) -> Box<dyn Fn(&C) -> T>
  where
    C: 'static + Row,
    F: 'static + Fn(&C) -> T
{
  match op {
    UnaryArithmeticOperator::Minus => Box::new(move |row| arg(row).neg()),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}*/


// - binary

fn get_relational_op<C, L, R, LT, RT>(left: L, right: R, op: RelationalOperator) -> impl Fn(&C) -> bool
  where
    C: Row,
    L: Fn(&C) -> LT,
    R: Fn(&C) -> RT,
    LT: PartialOrd<RT>
{
  move |row| match op {
    RelationalOperator::Lt => left(row) < right(row),
    RelationalOperator::Le =>  left(row) <= right(row),
    RelationalOperator::Ge =>  left(row) >= right(row),
    RelationalOperator::Gt =>  left(row) > right(row),
    RelationalOperator::Eq =>  left(row) == right(row),
    RelationalOperator::Ne =>  left(row) != right(row),
  }
}

fn get_boxed_relational_op<C, L, R, LT, RT>(left: L, right: R, op: RelationalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: Row,
    L: 'static + Fn(&C) -> LT,
    R: 'static + Fn(&C) -> RT,
    LT: PartialOrd<RT>
{
  match op {
    RelationalOperator::Lt =>  Box::new(move |row| left(row) < right(row)),
    RelationalOperator::Le =>  Box::new(move |row| left(row) <= right(row)),
    RelationalOperator::Ge =>  Box::new(move |row| left(row) >= right(row)),
    RelationalOperator::Gt =>  Box::new(move |row| left(row) > right(row)),
    RelationalOperator::Eq =>  Box::new(move |row| left(row) == right(row)),
    RelationalOperator::Ne =>  Box::new(move |row| left(row) != right(row)),
  }
}

fn get_boxed_relational_op_opt_left<C, L, R, LT, RT>(left: L, right: R, op: RelationalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<LT>,
    R: 'static + Fn(&C) -> RT,
    LT: PartialOrd<RT>
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| left(row).map_or(false, |l| l < right(row))),
    RelationalOperator::Le => Box::new(move |row| left(row).map_or(false, |l| l <= right(row))),
    RelationalOperator::Ge => Box::new(move |row| left(row).map_or(false, |l| l >= right(row))),
    RelationalOperator::Gt => Box::new(move |row| left(row).map_or(false, |l| l > right(row))),
    RelationalOperator::Eq => Box::new(move |row| left(row).map_or(false, |l| l == right(row))),
    RelationalOperator::Ne =>  Box::new(move |row| left(row).map_or(false, |l| l != right(row))),
  }
}

fn get_boxed_relational_op_opt_right<C, L, R, LT, RT>(left: L, right: R, op: RelationalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: Row,
    L: 'static + Fn(&C) -> LT,
    R: 'static + Fn(&C) -> Option<RT>,
    LT: PartialOrd<RT>
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| right(row).map_or(false, |r| left(row) < r)),
    RelationalOperator::Le => Box::new(move |row| right(row).map_or(false, |r| left(row) <= r)),
    RelationalOperator::Ge => Box::new(move |row| right(row).map_or(false, |r| left(row) >= r)),
    RelationalOperator::Gt => Box::new(move |row| right(row).map_or(false, |r| left(row) > r)),
    RelationalOperator::Eq => Box::new(move |row| right(row).map_or(false, |r| left(row) == r)),
    RelationalOperator::Ne => Box::new(move |row| right(row).map_or(false, |r| left(row) != r)),
  }
}

fn get_boxed_relational_op_opt_both<C, L, R, LT, RT>(left: L, right: R, op: RelationalOperator) -> Box<dyn Fn(&C) -> bool>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<LT>,
    R: 'static + Fn(&C) -> Option<RT>,
    LT: PartialOrd<RT>
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  < r)).unwrap_or(false)),
    RelationalOperator::Le => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  <= r)).unwrap_or(false)),
    RelationalOperator::Ge => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  >= r)).unwrap_or(false)),
    RelationalOperator::Gt => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  > r)).unwrap_or(false)),
    RelationalOperator::Eq => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  == r)).unwrap_or(false)),
    RelationalOperator::Ne => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  != r)).unwrap_or(false)),
  }
}

// ARITHMETIC OP
// - unary

fn get_unary_arithm_op<C, F, T>(arg: F, op: UnaryArithmeticOperator) -> impl Fn(&C) -> T
  where
    C: Row,
    F: Fn(&C) -> T,
    T: Neg<Output=T>, 
{
  move |row| match op {
    UnaryArithmeticOperator::Minus => arg(row).neg(),
    _ => unreachable!() // Plus is not supposed to be used here
  } 
}

fn get_unary_arithm_op_opt<C, F, T>(arg: F, op: UnaryArithmeticOperator) -> impl Fn(&C) -> Option<T>
  where
    C: Row,
    F: Fn(&C) -> Option<T>,
    T: Neg<Output=T>,
{
  move |row| match op {
    UnaryArithmeticOperator::Minus => arg(row).map(|r| r.neg()),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}

fn get_boxed_unary_arithm_op<C, F, T>(arg: F, op: UnaryArithmeticOperator) -> Box<dyn Fn(&C) -> T>
  where
    C: 'static + Row,
    F: 'static + Fn(&C) -> T,
    T: Neg<Output=T>,
{
  match op {
    UnaryArithmeticOperator::Minus => Box::new(move |row| arg(row).neg()),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}

fn get_boxed_unary_arithm_op_opt<C, F, T>(arg: F, op: UnaryArithmeticOperator) -> Box<dyn Fn(&C) -> Option<T>>
  where
    C: 'static + Row,
    F: 'static + Fn(&C) -> Option<T>,
    T: Neg<Output=T>,
{
  match op {
    UnaryArithmeticOperator::Minus => Box::new(move |row| arg(row).map(|r| r.neg())),
    _ => unreachable!() // Plus is not supposed to be used here
  }
}

// - binary

fn get_arithm_op<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> impl Fn(&C) -> T
  where
    C: Row,
    L: Fn(&C) -> LT,
    R: Fn(&C) -> RT,
    LT: Add<RT, Output=T>
      + Sub<RT, Output=T>
      + Mul<RT, Output=T>
      + Div<RT, Output=T>
      + Rem<RT, Output=T>
      + Pow<RT, Output=T>
{
  move |row| match op {
    ArithmeticOperator::Add => left(row) + right(row),
    ArithmeticOperator::Sub => left(row) - right(row),
    ArithmeticOperator::Mul => left(row) * right(row),
    ArithmeticOperator::Div => left(row) / right(row),
    ArithmeticOperator::Rem => left(row) % right(row),
  }
}

fn get_boxed_arithm_op<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> Box<dyn Fn(&C) -> T>
  where
    C: Row,
    L: 'static + Fn(&C) -> LT,
    R: 'static + Fn(&C) -> RT,
    LT: Add<RT, Output=T>
    + Sub<RT, Output=T>
    + Mul<RT, Output=T>
    + Div<RT, Output=T>
    + Rem<RT, Output=T>
    + Pow<RT, Output=T>
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| left(row) + right(row)),
    ArithmeticOperator::Sub => Box::new(move |row| left(row) - right(row)),
    ArithmeticOperator::Mul => Box::new(move |row| left(row) * right(row)),
    ArithmeticOperator::Div => Box::new(move |row| left(row) / right(row)),
    ArithmeticOperator::Rem => Box::new(move |row| left(row) % right(row)),
  }
}

fn get_boxed_arithm_op_opt_left<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> Box<dyn Fn(&C) -> Option<T>>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<LT>,
    R: 'static + Fn(&C) -> RT,
    LT: Add<RT, Output=T>
    + Sub<RT, Output=T>
    + Mul<RT, Output=T>
    + Div<RT, Output=T>
    + Rem<RT, Output=T>
    + Pow<RT, Output=T>
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| left(row).map(|l| l + right(row))),
    ArithmeticOperator::Sub => Box::new(move |row| left(row).map(|l| l  - right(row))),
    ArithmeticOperator::Mul => Box::new(move |row| left(row).map(|l| l  * right(row))),
    ArithmeticOperator::Div => Box::new(move |row| left(row).map(|l| l  / right(row))),
    ArithmeticOperator::Rem => Box::new(move |row| left(row).map(|l| l  % right(row))),
  }
}

fn get_boxed_arithm_op_opt_right<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> Box<dyn Fn(&C) -> Option<T>>
  where
    C: Row,
    L: 'static + Fn(&C) -> LT,
    R: 'static + Fn(&C) -> Option<RT>,
    LT: Add<RT, Output=T>
    + Sub<RT, Output=T>
    + Mul<RT, Output=T>
    + Div<RT, Output=T>
    + Rem<RT, Output=T>
    + Pow<RT, Output=T>
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| right(row).map(|r| left(row) + r)),
    ArithmeticOperator::Sub => Box::new(move |row| right(row).map(|r| left(row)  - r)),
    ArithmeticOperator::Mul => Box::new(move |row| right(row).map(|r| left(row)  * r)),
    ArithmeticOperator::Div => Box::new(move |row| right(row).map(|r| left(row)  / r)),
    ArithmeticOperator::Rem => Box::new(move |row| right(row).map(|r| left(row)  % r)),
  }
}

fn get_boxed_arithm_op_opt_both<C, L, R, LT, RT, T>(left: L, right: R, op: ArithmeticOperator) -> Box<dyn Fn(&C) -> Option<T>>
  where
    C: Row,
    L: 'static + Fn(&C) -> Option<LT>,
    R: 'static + Fn(&C) -> Option<RT>,
    LT: Add<RT, Output=T>
    + Sub<RT, Output=T>
    + Mul<RT, Output=T>
    + Div<RT, Output=T>
    + Rem<RT, Output=T>
    + Pow<RT, Output=T>
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l + r))),
    ArithmeticOperator::Sub => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  - r))),
    ArithmeticOperator::Mul => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  * r))),
    ArithmeticOperator::Div => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  / r))),
    ArithmeticOperator::Rem => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  % r))),
  }
}

// ok
fn get_arithm_op_both_const<C, T>(left: Literal, right: Literal, op: ArithmeticOperator) -> impl Fn(&C) -> T
  where C: Row,
        T: Copy + From<Literal>
          + Add<T, Output=T>
          + Sub<T, Output=T>
          + Mul<T, Output=T>
          + Div<T, Output=T>
          + Rem<T, Output=T>
          + Pow<T, Output=T> {
  get_arithm_op(get_cst::<C, T>(left), get_cst::<C, T>(right), op)
}

fn get_arithm_op_left_const<C, R, T>(left: Literal, right: R, op: ArithmeticOperator) -> impl Fn(&C) -> T
  where C: Row,
        R: Fn(&C) -> T,
        T: Copy + From<Literal>
        + Add<T, Output=T>
        + Sub<T, Output=T>
        + Mul<T, Output=T>
        + Div<T, Output=T>
        + Rem<T, Output=T>
        + Pow<T, Output=T> {
  get_arithm_op(get_cst::<C, T>(left), right, op)
}

fn get_op_right_const<C, L, T>(left: L, right: Literal, op: ArithmeticOperator) -> impl Fn(&C) -> T
  where C: Row,
        L: Fn(&C) -> T,
        T: Copy + From<Literal>
        + Add<T, Output=T>
        + Sub<T, Output=T>
        + Mul<T, Output=T>
        + Div<T, Output=T>
        + Rem<T, Output=T>
        + Pow<T, Output=T> {
  get_arithm_op(left, get_cst::<C, T>(right), op)
}


// FUNC
// - univar

fn abs_func<T: Table>(it: &mut Rev<Iter<Token>>, table: &T) -> Result<Node<T::RowType>, String> {
  let elem = compile_recur(it, table)?;
  match elem {
    Node::I8(f) => Ok(Node::I8(Box::new(move |row| f(row).abs()))),
    Node::I16(f) => Ok(Node::I16(Box::new(move |row| f(row).abs()))),
    Node::I32(f) => Ok(Node::I32(Box::new(move |row| f(row).abs()))),
    Node::I64(f) => Ok(Node::I64(Box::new(move |row| f(row).abs()))),
    Node::F32(f) => Ok(Node::F32(Box::new(move |row| f(row).abs()))),
    Node::F64(f) => Ok(Node::F64(Box::new(move |row| f(row).abs()))),
    Node::OptI8(f) => Ok(Node::OptI8(Box::new(move |row| f(row).map(|r| r.abs())))),
    Node::OptI16(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r.abs())))),
    Node::OptI32(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r.abs())))),
    Node::OptI64(f) => Ok(Node::OptI64(Box::new(move |row| f(row).map(|r| r.abs())))),
    Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| r.abs())))),
    Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| r.abs())))),
    _ => Err(String::from("Incompatible arg for func")),
  }
}

fn single_real_arg_func<T: Table, F, D>(
  it: &mut Rev<Iter<Token>>, 
  table: &T,
  funcf: F,
  funcd: D
) -> Result<Node<T::RowType>, String>
  where
    F: 'static + Fn(f32) -> f32,
    D: 'static + Fn(f64) -> f64,
{
  let elem = compile_recur(it, table)?;
  match elem {
    Node::U8(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row) as f32)))),
    Node::U16(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row) as f32)))),
    Node::U32(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::U64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I8(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row) as f32)))),
    Node::I16(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row) as f32)))),
    Node::I32(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::F32(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row))))),
    Node::F64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row))))),
    Node::OptU8(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| funcf(r as f32))))),
    Node::OptU16(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| funcf(r as f32))))),
    Node::OptU32(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| funcd(r as f64))))),
    Node::OptU64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| funcd(r as f64))))),
    Node::OptI8(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| funcf(r as f32))))),
    Node::OptI16(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| funcf(r as f32))))),
    Node::OptI32(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| funcd(r as f64))))),
    Node::OptI64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| funcd(r as f64))))),
    Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|r| funcf(r))))),
    Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|r| funcd(r))))),
    _ => Err(String::from("Incompatible arg for func")),
  }
}

fn double_real_arg_func<T: Table, F, D>(
  it: &mut Rev<Iter<Token>>,
  table: &T,
  funcf: F,
  funcd: D
) -> Result<Node<T::RowType>, String>
  where
    F: 'static + Fn(f32, f32) -> f32,
    D: 'static + Fn(f64, f64) -> f64,
{
  let first = compile_recur(it, table)?;
  let second = compile_recur(it, table)?;
  match (first, second) {
    (Node::F32(f) , Node::F32(s)) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
    (Node::F32(f) , Node::OptF32(s)) => Ok(Node::OptF32(Box::new(move |row| s(row).map(|s| funcf(f(row), s))))),
    (Node::OptF32(f) , Node::F32(s)) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|f| funcf(f, s(row)))))),
    (Node::OptF32(f) , Node::OptF32(s)) => Ok(Node::OptF32(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcf(f, s)))))),
    (Node::F64(f) , Node::F64(s)) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
    (Node::F64(f) , Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| s(row).map(|s| funcd(f(row), s))))),
    (Node::OptF64(f) , Node::F64(s)) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|f| funcd(f, s(row)))))),
    (Node::OptF64(f) , Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcd(f, s)))))),
    // F64 or OptF64 is one is of this type
    (Node::F64(f) , second) => 
      match second.to_f64()? {
        Node::F64(s) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
        Node::OptF64(s) => Ok(Node::OptF64(Box::new(move |row| s(row).map(|s| funcd(f(row), s))))),
        _ => unreachable!(),
      },
    (Node::OptF64(f) , second) =>
      match second.to_f64()? {
        Node::F64(s) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|f| funcd(f, s(row)))))),
        Node::OptF64(s) => Ok(Node::OptF64(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcd(f, s)))))),
        _ => unreachable!(),
      },
    (first, Node::F64(s)) =>
      match first.to_f64()? {
        Node::F64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
        Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|f| funcd(f, s(row)))))),
        _ => unreachable!(),
      },
    (first, Node::OptF64(s)) =>
      match first.to_f64()? {
        Node::F64(f) => Ok(Node::OptF64(Box::new(move |row| s(row).map(|s| funcd(f(row), s))))),
        Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcd(f, s)))))),
        _ => unreachable!(),
      },
    // F32 or OptF32 is one is of this type (F64 already considered before)
    // WARNING: even if other type is i/u64 or i/u32, MAY BE CHANGED IN THE FUTURE!
    (Node::F32(f) , second) =>
      match second.to_f32()? {
        Node::F32(s) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
        Node::OptF32(s) => Ok(Node::OptF32(Box::new(move |row| s(row).map(|s| funcf(f(row), s))))),
        _ => unreachable!(),
      },
    (Node::OptF32(f) , second) =>
      match second.to_f32()? {
        Node::F32(s) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|f| funcf(f, s(row)))))),
        Node::OptF32(s) => Ok(Node::OptF32(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcf(f, s)))))),
        _ => unreachable!(),
      },
    (first, Node::F32(s)) =>
      match first.to_f32()? {
        Node::F32(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
        Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(|f| funcf(f, s(row)))))),
        _ => unreachable!(),
      },
    (first, Node::OptF32(s)) =>
      match first.to_f32()? {
        Node::F32(f) => Ok(Node::OptF32(Box::new(move |row| s(row).map(|s| funcf(f(row), s))))),
        Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcf(f, s)))))),
        _ => unreachable!(),
      },
    // Else (no F32, no F64) => use F32 for 1 or 2 bytes type and f64 for 4 and 8 byte types?
    // So far, simpler to use f64 everywhere...
    (first, second) =>
      match (first.to_f64()?, second.to_f64()?) {
        (Node::F64(f) , Node::F64(s)) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
        (Node::F64(f) , Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| s(row).map(|s| funcd(f(row), s))))),
        (Node::OptF64(f) , Node::F64(s)) => Ok(Node::OptF64(Box::new(move |row| f(row).map(|f| funcd(f, s(row)))))),
        (Node::OptF64(f) , Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| f(row).and_then(|f| s(row).map(|s| funcd(f, s)))))),
        _ => unreachable!(),
      },
    _ => Err(String::from("Incompatible arg for func")),
  }
}

pub fn compile<T: Table>(mut postfix_tokens: Vec<Token>, table: &T) -> Result<Node<T::RowType>, String> { //} -> impl Fn(&C) -> T { // + 'a ?
  // Imagine: U64(1) F32(var) F64(2.0) DIV ADD

  // my_ast(&row)
/*
  add(cst, cst); // computed before
  add(cst, func);
  add(func, cst);
*/
  /*
  let a = div::<f32>();
  let b = div::<f64>();
  let c = div_l::<f64, i8>();
  let d = div_r::<f32, f64>();
  let c = div_l::<u8, Literal>();

 // LITERAL IMPLEMENT FROM!!
  let r = a(0.23, 0.56);
*/
  compile_recur(&mut postfix_tokens.iter().rev(), table)
}

fn compile_recur<T: Table>(it: &mut Rev<Iter<Token>>, table: &T) -> Result<Node<T::RowType>, String> {
  match it.next() {
    None => Err(String::from("Tokens depleted!")),
    Some(token) => {
      match token {
        Token::Variable(v) => get_var_node(v, table),
        Token::Literal(v) => get_cst_node::<T>(v),
        Token::Function(f) => 
          match f {
            Func::Abs => abs_func(it, table),
            // Single f32 or f64 arg
            Func::Sqrt => single_real_arg_func(it, table, |f| f.sqrt(), |d| d.sqrt()),
            Func::Exp => single_real_arg_func(it, table, |f| f.exp(), |d| d.exp()),
            Func::Ln => single_real_arg_func(it, table, |f| f.ln(), |d| d.ln()),
            Func::Log10 => single_real_arg_func(it, table, |f| f.log10(), |d| d.log10()),
            Func::ToRadians => single_real_arg_func(it, table, |f| f.to_radians(), |d| d.to_radians()),
            Func::ToDegrees => single_real_arg_func(it, table, |f| f.to_degrees(), |d| d.to_degrees()),
            Func::Sin => single_real_arg_func(it, table, |f| f.sin(), |d| d.sin()),
            Func::Cos => single_real_arg_func(it, table, |f| f.cos(), |d| d.cos()),
            Func::Tan => single_real_arg_func(it, table, |f| f.tan(), |d| d.tan()),
            Func::Asin => single_real_arg_func(it, table, |f| f.asin(), |d| d.asin()),
            Func::Acos => single_real_arg_func(it, table, |f| f.acos(), |d| d.acos()),
            Func::Atan => single_real_arg_func(it, table, |f| f.atan(), |d| d.atan()),
            // 2x f32 or f64 args
            Func::Pow => double_real_arg_func(it, table, |f, s| f.powf(s), |f, s| f.powf(s)),
            Func::Atan2 => double_real_arg_func(it, table, |f, s| f.atan2(s), |f, s| f.atan2(s)),
          },
        Token::VarFunc(v) => {
          let mut v: Vec<Node<T::RowType>> = Default::default();
          let mut node = compile_recur(it, table)?;
          while !node.is_eovf() {
            v.push(node);
            node = compile_recur(it, table)?;
          }
          // IGNORE THIS SO FAR, SIMPLER TO ASK USER TO EXPLICITLY CAST
          // Check for Option? (if one option, all options)
          // let contains_opt = v.iter().fold(false,|b, n| b || n.is_opt());
          // Check for Stronger type
          // Set everyone to the same type
          
          // Chek types
          let arg_type = v.first().unwrap().get_type();
          for i in (1..v.len()) {
            if !v[i].get_type().eq(&arg_type) {
              return Err(String::from("Different argument types in same variadic function. Add explicit casts."));
            }
          }
          
          todo!()
        },
        Token::EOFA => Ok(Node::EOFA), // End Of variadic Function Args
        Token::UnaryLogicalOperator(op) => {
          let elem = compile_recur(it, table)?;
          match elem {
            Node::Bool(f) => Ok(Node::Bool(get_boxed_unary_logical_op(f, op.clone()))),
            Node::OptBool(f) => Ok(Node::OptBool(get_boxed_unary_logical_op_opt(f, op.clone()))),
            _ => Err(String::from("Incompatible arg type. Expected: Bool or OptBool")),
          }
        },
        Token::LogicalOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          match (left, right) {
            (Node::Bool(l), Node::Bool(r)) => Ok(Node::Bool(get_boxed_logical_op(l, r, op.clone()))),
            (Node::OptBool(l), Node::Bool(r)) => Ok(Node::OptBool(get_boxed_logical_op_opt_left(l, r, op.clone()))),
            (Node::Bool(l), Node::OptBool(r)) => Ok(Node::OptBool(get_boxed_logical_op_opt_right(l, r, op.clone()))),
            (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::OptBool(get_boxed_logical_op_opt_both(l, r, op.clone()))),
            _ => Err(String::from("Incompatible arg types. Expected: 2x Bool or OptBool.")),
          }
        },
        Token::UnaryRelationalOperator(op) => {
          let elem = compile_recur(it, table)?;
          match op.clone() {
            UnaryRelationalOperator::IsNull => {
              match elem {
                Node::OptBool(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptChar(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptU8(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptU16(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptU32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptU64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptI8(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptI16(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptI32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptI64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptF32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptF64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                Node::OptString(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_none()))),
                _ => Err(format!("Incompatible arg types. Expected: Option. Actual: {:?}", elem.get_type())),
              }
            },
            UnaryRelationalOperator::IsNotNull => {
              match elem {
                Node::OptBool(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptChar(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptU8(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptU16(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptU32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptU64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptI8(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptI16(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptI32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptI64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptF32(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptF64(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                Node::OptString(f) => Ok(Node::Bool(Box::new(move |row| f(row).is_some()))),
                _ => Err(format!("Incompatible arg types. Expected: Option. Actual: {:?}", elem.get_type())),
              }
            },
            UnaryRelationalOperator::Like(lop) => {
              match elem {
                Node::String(f) => Ok(Node::Bool(Box::new(move |row| lop.apply(&f(row))))),
                Node::OptString(f) => Ok(Node::Bool(Box::new(move |row| f(row).map_or(false, |s| lop.apply(&s))))),
                _ => Err(format!("Incompatible arg type. Expected: Bool or OptBool. Actual: {:?}", elem.get_type())),
              }
            },
          }
        },
        Token::RelationalOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          // TODO: make a more complex switch case instead of using "to_compatible_type"
          let (left, right) = to_compatible_type(left, right)?;
          // - save types to print in case of error
          let (left_type, right_type) = (left.get_type(), right.get_type());
          match (left, right) {
            (Node::Bool(l), Node::Bool(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::Char(l), Node::Char(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::U8(l), Node::U8(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::U16(l), Node::U16(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::U32(l), Node::U32(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::U64(l), Node::U64(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::I8(l), Node::I8(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::I16(l), Node::I16(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::I32(l), Node::I32(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::I64(l), Node::I64(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::F32(l), Node::F32(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::F64(l), Node::F64(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::String(l), Node::String(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::Bool(l), Node::OptBool(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::Char(l), Node::OptChar(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::U8(l), Node::OptU8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::U16(l), Node::OptU16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::U32(l), Node::OptU32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::U64(l), Node::OptU64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::I8(l), Node::OptI8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::I16(l), Node::OptI16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::I32(l), Node::OptI32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::I64(l), Node::OptI64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::F32(l), Node::OptF32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::F64(l), Node::OptF64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::String(l), Node::OptString(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(l, r, op.clone()))),
            (Node::OptBool(l), Node::Bool(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptChar(l), Node::Char(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptU8(l), Node::U8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptU16(l), Node::U16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptU32(l), Node::U32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptU64(l), Node::U64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptI8(l), Node::I8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptI16(l), Node::I16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptI32(l), Node::I32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptI64(l), Node::I64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptF32(l), Node::F32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptF64(l), Node::F64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptString(l), Node::String(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(l, r, op.clone()))),
            (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptChar(l), Node::OptChar(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptU8(l), Node::OptU8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptU16(l), Node::OptU16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptU32(l), Node::OptU32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptU64(l), Node::OptU64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptI8(l), Node::OptI8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptI16(l), Node::OptI16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptI32(l), Node::OptI32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptI64(l), Node::OptI64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptF32(l), Node::OptF32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptF64(l), Node::OptF64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            (Node::OptString(l), Node::OptString(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(l, r, op.clone()))),
            _ => Err(format!("Incompatible arg type: {:?} and {:?}", left_type, right_type)),
          }
        },
        Token::UnaryArithmeticOperator(op) => {
          let elem = compile_recur(it, table)?;
          match elem {
            Node::U8(f) => Ok(Node::I16(get_boxed_unary_arithm_op(move |row| f(row) as i16, op.clone()))),
            Node::U16(f) => Ok(Node::I32(get_boxed_unary_arithm_op(move |row| f(row) as i32, op.clone()))),
            Node::U32(f) => Ok(Node::I64(get_boxed_unary_arithm_op(move |row| f(row) as i64, op.clone()))),
            Node::U64(f) => Ok(Node::I64(get_boxed_unary_arithm_op(move |row| f(row) as i64, op.clone()))),
            Node::I8(f) => Ok(Node::I8(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I16(f) => Ok(Node::I16(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I32(f) => Ok(Node::I32(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I64(f) => Ok(Node::I64(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::F32(f) => Ok(Node::F32(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::F64(f) => Ok(Node::F64(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::OptU8(f) => Ok(Node::OptI16(get_boxed_unary_arithm_op_opt(move |row| f(row).map(|r| r as i16), op.clone()))),
            Node::OptU16(f) => Ok(Node::OptI32(get_boxed_unary_arithm_op_opt(move |row| f(row).map(|r| r as i32), op.clone()))),
            Node::OptU32(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(move |row| f(row).map(|r| r as i64), op.clone()))),
            Node::OptU64(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(move |row| f(row).map(|r| r as i64), op.clone()))),
            Node::OptI8(f) => Ok(Node::OptI8(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI16(f) => Ok(Node::OptI16(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI32(f) => Ok(Node::OptI32(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI64(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptF32(f) => Ok(Node::OptF32(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptF64(f) => Ok(Node::OptF64(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            _ => Err(format!("No unary arithmetic operator for type {:?}", elem.get_type())),
          }
        },
        Token::ArithmeticOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          let (left, right) = to_compatible_type(left, right)?;
          let (left_type, right_type) = (left.get_type(), right.get_type());
          match (left, right) {
            (Node::U8(l), Node::U8(r)) => Ok(Node::U8(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::U16(l), Node::U16(r)) => Ok(Node::U16(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::U32(l), Node::U32(r)) => Ok(Node::U32(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::U64(l), Node::U64(r)) => Ok(Node::U64(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::I8(l), Node::I8(r)) => Ok(Node::I8(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::I16(l), Node::I16(r)) => Ok(Node::I16(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::I32(l), Node::I32(r)) => Ok(Node::I32(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::I64(l), Node::I64(r)) => Ok(Node::I64(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::F32(l), Node::F32(r)) => Ok(Node::F32(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::F64(l), Node::F64(r)) => Ok(Node::F64(get_boxed_arithm_op(l, r, op.clone()))),
            (Node::U8(l), Node::OptU8(r)) => Ok(Node::OptU8(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::U16(l), Node::OptU16(r)) => Ok(Node::OptU16(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::U32(l), Node::OptU32(r)) => Ok(Node::OptU32(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::U64(l), Node::OptU64(r)) => Ok(Node::OptU64(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::I8(l), Node::OptI8(r)) => Ok(Node::OptI8(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::I16(l), Node::OptI16(r)) => Ok(Node::OptI16(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::I32(l), Node::OptI32(r)) => Ok(Node::OptI32(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::I64(l), Node::OptI64(r)) => Ok(Node::OptI64(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::F32(l), Node::OptF32(r)) => Ok(Node::OptF32(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::F64(l), Node::OptF64(r)) => Ok(Node::OptF64(get_boxed_arithm_op_opt_right(l, r, op.clone()))),
            (Node::OptU8(l), Node::U8(r)) => Ok(Node::OptU8(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptU16(l), Node::U16(r)) => Ok(Node::OptU16(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptU32(l), Node::U32(r)) => Ok(Node::OptU32(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptU64(l), Node::U64(r)) => Ok(Node::OptU64(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptI8(l), Node::I8(r)) => Ok(Node::OptI8(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptI16(l), Node::I16(r)) => Ok(Node::OptI16(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptI32(l), Node::I32(r)) => Ok(Node::OptI32(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptI64(l), Node::I64(r)) => Ok(Node::OptI64(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptF32(l), Node::F32(r)) => Ok(Node::OptF32(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptF64(l), Node::F64(r)) => Ok(Node::OptF64(get_boxed_arithm_op_opt_left(l, r, op.clone()))),
            (Node::OptU8(l), Node::OptU8(r)) => Ok(Node::OptU8(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptU16(l), Node::OptU16(r)) => Ok(Node::OptU16(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptU32(l), Node::OptU32(r)) => Ok(Node::OptU32(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptU64(l), Node::OptU64(r)) => Ok(Node::OptU64(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptI8(l), Node::OptI8(r)) => Ok(Node::OptI8(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptI16(l), Node::OptI16(r)) => Ok(Node::OptI16(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptI32(l), Node::OptI32(r)) => Ok(Node::OptI32(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptI64(l), Node::OptI64(r)) => Ok(Node::OptI64(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptF32(l), Node::OptF32(r)) => Ok(Node::OptF32(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            (Node::OptF64(l), Node::OptF64(r)) => Ok(Node::OptF64(get_boxed_arithm_op_opt_both(l, r, op.clone()))),
            _ => Err(format!("Incompatible arg type: {:?} and {:?}", left_type, right_type)),
          }
        },
        Token::Branch(b)  => {
          // Compile both branches
          let btrue = compile(b.btrue.clone(), table)?;
          let bfals = compile(b.bfals.clone(), table)?;
          // Ensures that both branches have compatible types
          let (mut btrue, mut bfals) = to_compatible_type(btrue, bfals)?;
          // If one is optional, ensure that the other is also optional
          if btrue.is_opt() {
            bfals = bfals.to_opt()?;
          } else if bfals.is_opt() {
            btrue = btrue.to_opt()?;
          }
          // Get the condition test
          let elem = compile_recur(it, table)?;
          // - save elem type if needed to print the error
          let elem_type = elem.get_type();
          // - save branches types to print the error (for debug purpose)
          let (left_type, right_type) = (btrue.get_type(), bfals.get_type());
          match elem {
            Node::Bool(f) =>
              match (btrue, bfals) {
                (Node::Bool(l), Node::Bool(r)) => Ok(Node::Bool(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::Char(l), Node::Char(r)) => Ok(Node::Char(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::U8(l), Node::U8(r)) => Ok(Node::U8(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::U16(l), Node::U16(r)) => Ok(Node::U16(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::U32(l), Node::U32(r)) => Ok(Node::U32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::U64(l), Node::U64(r)) => Ok(Node::U64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::I8(l), Node::I8(r)) => Ok(Node::I8(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::I16(l), Node::I16(r)) => Ok(Node::I16(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::I32(l), Node::I32(r)) => Ok(Node::I32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::I64(l), Node::I64(r)) => Ok(Node::I64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::F32(l), Node::F32(r)) => Ok(Node::F32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::F64(l), Node::F64(r)) => Ok(Node::F64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::String(l), Node::String(r)) => Ok(Node::String(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::OptBool(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptChar(l), Node::OptChar(r)) => Ok(Node::OptChar(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptU8(l), Node::OptU8(r)) => Ok(Node::OptU8(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptU16(l), Node::OptU16(r)) => Ok(Node::OptU16(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptU32(l), Node::OptU32(r)) => Ok(Node::OptU32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptU64(l), Node::OptU64(r)) => Ok(Node::OptU64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptI8(l), Node::OptI8(r)) => Ok(Node::OptI8(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptI16(l), Node::OptI16(r)) => Ok(Node::OptI16(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptI32(l), Node::OptI32(r)) => Ok(Node::OptI32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptI64(l), Node::OptI64(r)) => Ok(Node::OptI64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptF32(l), Node::OptF32(r)) => Ok(Node::OptF32(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptF64(l), Node::OptF64(r)) => Ok(Node::OptF64(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                (Node::OptString(l), Node::OptString(r)) => Ok(Node::OptString(Box::new(move |row| if f(row) { l(row) } else { r(row) }))),
                // compatibility already tested before, but we let this in case we forget a case
                _ => Err(format!("Incompatible arg type: {:?} and {:?}", left_type, right_type)),
              },
            _ => Err(format!("Incompatible arg type. Expected: bool. Actual: {:?}.", elem_type)),
          }
        },
        _ => Err(String::from("Unsupported tokens!")),
      }
    }
  }
}

/// Basically sets the two input node to the same node type (except that one may be
/// of type Option while the other is not).
fn to_compatible_type<C: 'static + Row>(left: Node<C>, right: Node<C>) -> Result<(Node<C>, Node<C>), String> {
  match (&left, &right) {
    // Stronger types
    (Node::F64(_), _) => Ok((left, right.to_f64()?)),
    (Node::OptF64(_), _) => Ok((left, right.to_f64()?)),
    (_, Node::F64(_)) => Ok((left.to_f64()?, right)),
    (_, Node::OptF64(_)) => Ok((left.to_f64()?, right)),
    (Node::F32(_), _) => Ok((left, right.to_f32()?)),
    (Node::OptF32(_), _) => Ok((left, right.to_f32()?)),
    (_, Node::F32(_)) => Ok((left.to_f32()?, right)),
    (_, Node::OptF32(_)) => Ok((left.to_f32()?, right)),
    (Node::I64(_), _) => Ok((left, right.to_i64()?)),
    (Node::OptI64(_), _) => Ok((left, right.to_i64()?)),
    (_, Node::I64(_)) => Ok((left.to_i64()?, right)),
    (_, Node::OptI64(_)) => Ok((left.to_i64()?, right)),
    // Unsigned integers
    //- u64
    (Node::U64(_), Node::U64(_)) => Ok((left, right)),
    (Node::U64(_), Node::U32(_)) => Ok((left, right.to_u64()?)),
    (Node::U64(_), Node::U16(_)) => Ok((left, right.to_u64()?)),
    (Node::U64(_), Node::U8(_)) => Ok((left, right.to_u64()?)),
    (Node::U64(_), Node::OptU64(_)) => Ok((left, right)),
    (Node::U64(_), Node::OptU32(_)) => Ok((left, right.to_u64()?)),
    (Node::U64(_), Node::OptU16(_)) => Ok((left, right.to_u64()?)),
    (Node::U64(_), Node::OptU8(_)) => Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::U64(_)) => Ok((left, right)),
    (Node::OptU64(_), Node::U32(_)) => Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::U16(_)) => Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::U8(_)) => Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::OptU64(_)) => Ok((left, right)),
    (Node::OptU64(_), Node::OptU32(_))=> Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::OptU16(_)) => Ok((left, right.to_u64()?)),
    (Node::OptU64(_), Node::OptU8(_)) => Ok((left, right.to_u64()?)),
    // - u32
    (Node::U32(_), Node::U32(_)) => Ok((left, right)),
    (Node::U32(_), Node::U16(_)) => Ok((left, right.to_u32()?)),
    (Node::U32(_), Node::U8(_)) => Ok((left, right.to_u32()?)),
    (Node::U32(_), Node::OptU32(_)) => Ok((left, right)),
    (Node::U32(_), Node::OptU16(_)) => Ok((left, right.to_u32()?)),
    (Node::U32(_), Node::OptU8(_)) => Ok((left, right.to_u32()?)),
    (Node::OptU32(_), Node::U32(_)) => Ok((left, right.to_u32()?)),
    (Node::OptU32(_), Node::U16(_)) => Ok((left, right.to_u32()?)),
    (Node::OptU32(_), Node::U8(_)) => Ok((left, right.to_u32()?)),
    (Node::OptU32(_), Node::OptU32(_))=> Ok((left, right)),
    (Node::OptU32(_), Node::OptU16(_)) => Ok((left, right.to_u32()?)),
    (Node::OptU32(_), Node::OptU8(_)) => Ok((left, right.to_u32()?)),
    // - u16
    (Node::U16(_), Node::U16(_)) => Ok((left, right)),
    (Node::U16(_), Node::U8(_)) => Ok((left, right.to_u16()?)),
    (Node::U16(_), Node::OptU16(_)) => Ok((left, right)),
    (Node::U16(_), Node::OptU8(_)) => Ok((left, right.to_u16()?)),
    (Node::OptU16(_), Node::U16(_)) => Ok((left, right)),
    (Node::OptU16(_), Node::U8(_)) => Ok((left, right.to_u16()?)),
    (Node::OptU16(_), Node::OptU16(_)) => Ok((left, right)),
    (Node::OptU16(_), Node::OptU8(_)) => Ok((left, right.to_u16()?)),
    // - u8
    (Node::U8(_), Node::U8(_)) => Ok((left, right)),
    (Node::U8(_), Node::OptU8(_)) => Ok((left, right)),
    (Node::OptU8(_), Node::U8(_)) => Ok((left, right)),
    (Node::OptU8(_), Node::OptU8(_)) => Ok((left, right)),
    // Else unsigned vs signed
    // - u64
    (Node::U64(_), _) => Ok((left.to_i64()?, right.to_i64()?)),
    (Node::OptU64(_), _) => Ok((left.to_i64()?, right.to_i64()?)),
    (_, Node::U64(_)) => Ok((left.to_i64()?, right.to_i64()?)),
    (_, Node::OptU64(_)) => Ok((left.to_i64()?, right.to_i64()?)),
    // - u32
    (Node::U32(_), _) => Ok((left.to_i64()?, right.to_i64()?)),
    (Node::OptU32(_), _) => Ok((left.to_i64()?, right.to_i64()?)),
    (_, Node::U32(_)) => Ok((left.to_i64()?, right.to_i64()?)),
    (_, Node::OptU32(_)) => Ok((left.to_i64()?, right.to_i64()?)),
    // -u16
    (Node::U16(_), _) => Ok((left.to_i32()?, right.to_i32()?)),
    (Node::OptU16(_), _) => Ok((left.to_i32()?, right.to_i32()?)),
    (_, Node::U16(_)) => Ok((left.to_i32()?, right.to_i32()?)),
    (_, Node::OptU16(_)) => Ok((left.to_i32()?, right.to_i32()?)),
    // Signed integers (i64 already done)
    // - i32
    (Node::I32(l), _) => Ok((left, right.to_i32()?)),
    (Node::OptI32(l), _) => Ok((left, right.to_i32()?)),
    (_, Node::I32(l)) => Ok((left.to_i32()?, right)),
    (_, Node::OptI32(l)) => Ok((left.to_i32()?, right)),
    // - i16
    (Node::I16(l), _) => Ok((left, right.to_i16()?)),
    (Node::OptI16(l), _) => Ok((left, right.to_i16()?)),
    (_, Node::I16(l)) => Ok((left.to_i16()?, right)),
    (_, Node::OptI16(l)) => Ok((left.to_i16()?, right)),
    // -u8
    (Node::U8(_), _) => Ok((left.to_i16()?, right.to_i16()?)),
    (Node::OptU8(_), _) => Ok((left.to_i16()?, right.to_i16()?)),
    (_, Node::U8(_)) => Ok((left.to_i16()?, right.to_i16()?)),
    (_, Node::OptU8(_)) => Ok((left.to_i16()?, right.to_i16()?)),
    // -i8
    (Node::I8(_), Node::I8(_)) => Ok((left, right)),
    (Node::I8(_), Node::OptI8(_)) => Ok((left, right)),
    (Node::OptI8(_), Node::I8(_)) => Ok((left, right)),
    (Node::OptI8(_), Node::OptI8(_)) => Ok((left, right)),
    // Other types
    (Node::Bool(_), Node::Bool(_)) => Ok((left, right)),
    (Node::Bool(_), Node::OptBool(_)) => Ok((left, right)),
    (Node::OptBool(_), Node::Bool(_)) => Ok((left, right)),
    (Node::OptBool(_), Node::OptBool(_)) => Ok((left, right)),
    (Node::Char(_), Node::Char(_)) => Ok((left, right)),
    (Node::Char(_), Node::OptChar(_)) => Ok((left, right)),
    (Node::OptChar(_), Node::Char(_)) => Ok((left, right)),
    (Node::OptChar(_), Node::OptChar(_)) => Ok((left, right)),
    (Node::String(_), Node::String(_)) => Ok((left, right)),
    (Node::String(_), Node::OptString(_)) => Ok((left, right)),
    (Node::OptString(_), Node::String(_)) => Ok((left, right)),
    (Node::OptString(_), Node::OptString(_)) => Ok((left, right)),
    _ => Err(format!("Incompatible types. Left: {:?}. Right: {:?}", left.get_type(), right.get_type()))
  }
}
