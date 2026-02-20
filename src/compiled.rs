use std::{
  iter::{Peekable, Rev},
  ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Rem, Shl, Shr, Sub},
  slice::Iter,
  str::FromStr,
};

use astrometry::{
  jname::JNameFmt,
  time::{jd2mjd, julian_epoch2mjd, mjd2jd, mjd2julian_epoch},
};
use cdshealpix::nested::hash;

use super::{
  Token,
  arithmetic_op::{ArithmeticOperator, Pow, UnaryArithmeticOperator},
  bitwise_op::BitOperator,
  cast::Cast,
  fieldtype::FieldType,
  fmt::Format,
  func::{Func, haversine_dist_deg, pm_propagate_usual_units},
  literal::Literal,
  logical_op::{LogicalOperator, UnaryLogicalOperator},
  relational_op::{RelationalOperator, UnaryRelationalOperator},
  table::{Row, Table},
  var::Variable,
  var_func::VarFunc,
};

/*
We could try to use this see if we spare time (actually not calling a function when constant)!!
enum ConstOrFn<C, T>
  where
    C: Row {
  Const(T),
  Func(Box<dyn Fn(&C) -> T>)
}
*/

pub enum Node<'a, C: Row> {
  Bool(Box<dyn Fn(&C) -> bool + Sync + Send + 'a>),
  Char(Box<dyn Fn(&C) -> char + Sync + Send + 'a>),
  U8(Box<dyn Fn(&C) -> u8 + Sync + Send + 'a>),
  U16(Box<dyn Fn(&C) -> u16 + Sync + Send + 'a>),
  U32(Box<dyn Fn(&C) -> u32 + Sync + Send + 'a>),
  U64(Box<dyn Fn(&C) -> u64 + Sync + Send + 'a>),
  I8(Box<dyn Fn(&C) -> i8 + Sync + Send + 'a>),
  I16(Box<dyn Fn(&C) -> i16 + Sync + Send + 'a>),
  I32(Box<dyn Fn(&C) -> i32 + Sync + Send + 'a>),
  I64(Box<dyn Fn(&C) -> i64 + Sync + Send + 'a>),
  F32(Box<dyn Fn(&C) -> f32 + Sync + Send + 'a>),
  F64(Box<dyn Fn(&C) -> f64 + Sync + Send + 'a>),
  Array2xF64(Box<dyn Fn(&C) -> [f64; 2] + Sync + Send + 'a>),
  String(Box<dyn Fn(&C) -> String + Sync + Send + 'a>),
  OptBool(Box<dyn Fn(&C) -> Option<bool> + Sync + Send + 'a>),
  OptChar(Box<dyn Fn(&C) -> Option<char> + Sync + Send + 'a>),
  OptU8(Box<dyn Fn(&C) -> Option<u8> + Sync + Send + 'a>),
  OptU16(Box<dyn Fn(&C) -> Option<u16> + Sync + Send + 'a>),
  OptU32(Box<dyn Fn(&C) -> Option<u32> + Sync + Send + 'a>),
  OptU64(Box<dyn Fn(&C) -> Option<u64> + Sync + Send + 'a>),
  OptI8(Box<dyn Fn(&C) -> Option<i8> + Sync + Send + 'a>),
  OptI16(Box<dyn Fn(&C) -> Option<i16> + Sync + Send + 'a>),
  OptI32(Box<dyn Fn(&C) -> Option<i32> + Sync + Send + 'a>),
  OptI64(Box<dyn Fn(&C) -> Option<i64> + Sync + Send + 'a>),
  OptF32(Box<dyn Fn(&C) -> Option<f32> + Sync + Send + 'a>),
  OptF64(Box<dyn Fn(&C) -> Option<f64> + Sync + Send + 'a>),
  OptString(Box<dyn Fn(&C) -> Option<String> + Sync + Send + 'a>),
  OptArray2xF64(Box<dyn Fn(&C) -> Option<[f64; 2]> + Sync + Send + 'a>),
}

macro_rules! cast_fn {
  ($fname:ident, $t:ty, $p:path, $op:path, $sel:ident) => {
    fn $fname($sel) -> Result<Node<'a, C>, String> {
      let dt = $sel.get_type();
      // No op if the type is already the good one
      if matches!($sel, $p(_)) || matches!($sel, $op(_)) {
        return Ok($sel);
      }
      // Else, cast!
      match $sel {
        Node::Bool(f) => Ok($p(Box::new(move |row| f(row) as u8 as $t))),
        Node::Char(f) => Ok($p(Box::new(move |row| f(row) as u32 as $t))),
        Node::U8(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::U16(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::U32(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::U64(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::I8(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::I16(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::I32(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::I64(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::F32(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::F64(f) => Ok($p(Box::new(move |row| f(row) as $t))),
        Node::OptBool(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as u8 as $t)))),
        Node::OptChar(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as u32 as $t)))),
        Node::OptU8(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptU16(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptU32(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptU64(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptI8(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptI16(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptI32(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptI64(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptF32(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        Node::OptF64(f) => Ok($op(Box::new(move |row| f(row).map(|r| r as $t)))),
        _ => Err(format!("Datatype {:?} can't be cast to {}!", dt, std::any::type_name::<$t>()))
      }
    }
  };
}

impl<'a, C: Row + 'a> Node<'a, C> {
  /// Returns `true` is this `Node` is of type `OptXXX`.
  pub fn is_opt(&self) -> bool {
    matches!(
      self,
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
        | Node::OptString(_)
    )
  }

  ///  Returns `true` is this `Node` is of type integer (u8, i8, u16, ..., i64)
  /// or optional of integer.
  pub fn is_int(&self) -> bool {
    matches!(
      self,
      Node::OptU8(_)
        | Node::OptU16(_)
        | Node::OptU32(_)
        | Node::OptU64(_)
        | Node::OptI8(_)
        | Node::OptI16(_)
        | Node::OptI32(_)
        | Node::OptI64(_)
        | Node::U8(_)
        | Node::U16(_)
        | Node::U32(_)
        | Node::U64(_)
        | Node::I8(_)
        | Node::I16(_)
        | Node::I32(_)
        | Node::I64(_)
    )
  }

  ///  Returns `true` is this `Node` is of type float (f32, f64) or optional of float.
  pub fn is_float(&self) -> bool {
    matches!(
      self,
      Node::OptF32(_) | Node::OptF64(_) | Node::F32(_) | Node::F64(_)
    )
  }

  pub fn get_type(&self) -> FieldType {
    match self {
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
      Node::Array2xF64(_) => FieldType::Array {
        len: 2,
        atype: Box::new(FieldType::F64),
      },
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
      Node::OptArray2xF64(_) => FieldType::Opt(Box::new(FieldType::Array {
        len: 2,
        atype: Box::new(FieldType::F64),
      })),
    }
  }

  fn into_opt(self) -> Result<Node<'a, C>, String> {
    match self {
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
      Node::Array2xF64(f) => Ok(Node::OptArray2xF64(Box::new(move |row| Some(f(row))))),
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
      | Node::OptString(_)
      | Node::OptArray2xF64(_) => Ok(self),
    }
  }

  fn into_f64(self) -> Result<Node<'a, C>, String> {
    // Could now be replace by cast_f64?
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
      _ => Err(String::from("Unable to transform Node into Node of f64")),
    }
  }

  fn into_f32(self) -> Result<Node<'a, C>, String> {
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
      _ => Err(String::from("Unable to transform Node into Node of f32")),
    }
  }

  fn into_i64(self) -> Result<Node<'a, C>, String> {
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
      _ => Err(String::from("Unable to transform Node into Node of i64")),
    }
  }

  fn into_i32(self) -> Result<Node<'a, C>, String> {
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
      _ => Err(String::from("Unable to transform Node into Node of i32")),
    }
  }

  fn into_i16(self) -> Result<Node<'a, C>, String> {
    match self {
      Node::U8(f) => Ok(Node::I16(Box::new(move |row| f(row) as i16))),
      // Can lose digit!!
      // Node::U16(f) => Ok(Node::I32(Box::new(move |row| f(row) as i32))),
      Node::I8(f) => Ok(Node::I16(Box::new(move |row| f(row) as i16))),
      Node::I16(f) => Ok(Node::I16(Box::new(move |row| f(row)))),
      Node::OptU8(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r as i16)))),
      // Can lose digit!!
      // Node::OptU16(f) => Ok(Node::OptI32(Box::new(move |row| f(row).map(|r| r as i32)))),
      Node::OptI8(f) => Ok(Node::OptI16(Box::new(move |row| f(row).map(|r| r as i16)))),
      Node::OptI16(f) => Ok(Node::OptI16(Box::new(move |row| f(row)))),
      _ => Err(String::from("Unable to transform Node into Node of i16")),
    }
  }

  fn into_u64(self) -> Result<Node<'a, C>, String> {
    match self {
      Node::U8(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U16(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U32(f) => Ok(Node::U64(Box::new(move |row| f(row) as u64))),
      Node::U64(f) => Ok(Node::U64(f)),
      Node::OptU8(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU16(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU32(f) => Ok(Node::OptU64(Box::new(move |row| f(row).map(|r| r as u64)))),
      Node::OptU64(f) => Ok(Node::OptU64(f)),
      _ => Err(String::from("Unable to transform Node into Node of u64")),
    }
  }

  fn into_u32(self) -> Result<Node<'a, C>, String> {
    match self {
      Node::U8(f) => Ok(Node::U32(Box::new(move |row| f(row) as u32))),
      Node::U16(f) => Ok(Node::U32(Box::new(move |row| f(row) as u32))),
      Node::U32(f) => Ok(Node::U32(f)),
      Node::OptU8(f) => Ok(Node::OptU32(Box::new(move |row| f(row).map(|r| r as u32)))),
      Node::OptU16(f) => Ok(Node::OptU32(Box::new(move |row| f(row).map(|r| r as u32)))),
      Node::OptU32(f) => Ok(Node::OptU32(f)),
      _ => Err(String::from("Unable to transform Node into Node of u32")),
    }
  }

  fn into_u16(self) -> Result<Node<'a, C>, String> {
    match self {
      Node::U8(f) => Ok(Node::U16(Box::new(move |row| f(row) as u16))),
      Node::U16(f) => Ok(Node::U16(f)),
      Node::OptU8(f) => Ok(Node::OptU16(Box::new(move |row| f(row).map(|r| r as u16)))),
      Node::OptU16(f) => Ok(Node::OptU16(f)),
      _ => Err(String::from("Unable to transform Node into Node of u16")),
    }
  }

  fn into_u8(self) -> Result<Node<'a, C>, String> {
    match self {
      Node::U8(f) => Ok(Node::U8(f)),
      Node::U16(f) => Ok(Node::U8(Box::new(move |row| f(row) as u8))),
      Node::U32(f) => Ok(Node::U8(Box::new(move |row| f(row) as u8))),
      Node::U64(f) => Ok(Node::U8(Box::new(move |row| f(row) as u8))),
      Node::OptU8(f) => Ok(Node::OptU8(f)),
      Node::OptU16(f) => Ok(Node::OptU8(Box::new(move |row| f(row).map(|r| r as u8)))),
      Node::OptU32(f) => Ok(Node::OptU8(Box::new(move |row| f(row).map(|r| r as u8)))),
      Node::OptU64(f) => Ok(Node::OptU8(Box::new(move |row| f(row).map(|r| r as u8)))),
      _ => Err(String::from("Unable to transform Node into Node of u16")),
    }
  }

  fn cast_as_bool(self) -> Result<Node<'a, C>, String> {
    let dt = self.get_type();
    match self {
      Node::Bool(f) => Ok(Node::Bool(Box::new(move |row| f(row)))),
      Node::Char(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 'F'))),
      Node::U8(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::U16(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::U32(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::U64(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::I8(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::I16(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::I32(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::I64(f) => Ok(Node::Bool(Box::new(move |row| f(row) != 0))),
      Node::OptBool(f) => Ok(Node::OptBool(Box::new(move |row| f(row)))),
      Node::OptChar(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 'F')))),
      Node::OptU8(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptU16(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptU32(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptU64(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptI8(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptI16(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptI32(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      Node::OptI64(f) => Ok(Node::OptBool(Box::new(move |row| f(row).map(|r| r != 0)))),
      _ => Err(format!(
        "Datatype {:?} can't be cast to {}!",
        dt,
        std::any::type_name::<bool>()
      )),
    }
  }
  fn cast_as_char(self) -> Result<Node<'a, C>, String> {
    let dt = self.get_type();
    match self {
      Node::Bool(f) => Ok(Node::Char(Box::new(
        move |row| if f(row) { 'T' } else { 'F' },
      ))),
      Node::Char(f) => Ok(Node::Char(Box::new(move |row| f(row)))),
      Node::U8(f) => Ok(Node::Char(Box::new(move |row| f(row) as char))),
      Node::OptBool(f) => Ok(Node::OptChar(Box::new(move |row| {
        f(row).map(|r| if r { 'T' } else { 'F' })
      }))),
      Node::OptChar(f) => Ok(Node::OptChar(Box::new(move |row| f(row)))),
      Node::OptU8(f) => Ok(Node::OptChar(Box::new(move |row| {
        f(row).map(|r| r as char)
      }))),
      _ => Err(format!(
        "Datatype {:?} can't be cast to {}!",
        dt,
        std::any::type_name::<u8>()
      )),
    }
  }
  cast_fn!(cast_as_u8, u8, Node::U8, Node::OptU8, self);
  cast_fn!(cast_as_u16, u16, Node::U16, Node::OptU16, self);
  cast_fn!(cast_as_u32, u32, Node::U32, Node::OptU32, self);
  cast_fn!(cast_as_u64, u64, Node::U64, Node::OptU64, self);
  cast_fn!(cast_as_i8, i8, Node::I8, Node::OptI8, self);
  cast_fn!(cast_as_i16, i16, Node::I16, Node::OptI16, self);
  cast_fn!(cast_as_i32, i32, Node::I32, Node::OptI32, self);
  cast_fn!(cast_as_i64, i64, Node::I64, Node::OptI64, self);
  cast_fn!(cast_as_f32, f32, Node::F32, Node::OptF32, self);
  cast_fn!(cast_as_f64, f64, Node::F64, Node::OptF64, self);
  fn cast_as_string(self) -> Result<Node<'a, C>, String> {
    Ok(match self {
      Node::Bool(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::Char(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::U8(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::U16(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::U32(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::U64(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::I8(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::I16(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::I32(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::I64(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::F32(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::F64(f) => Node::String(Box::new(move |row| f(row).to_string())),
      Node::Array2xF64(f) => Node::String(Box::new(move |row| {
        let a: [f64; 2] = f(row);
        format!("[{}, {}]", a[0], a[1])
      })),
      Node::String(f) => Node::String(Box::new(f)),
      Node::OptBool(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptChar(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptU8(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptU16(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptU32(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptU64(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptI8(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptI16(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptI32(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptI64(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptF32(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptF64(f) => Node::OptString(Box::new(move |row| f(row).map(|r| r.to_string()))),
      Node::OptString(f) => Node::OptString(f),
      Node::OptArray2xF64(f) => Node::OptString(Box::new(move |row| {
        f(row).map(|a: [f64; 2]| format!("[{}, {}]", a[0], a[1]))
      })),
    })
  }
}

pub trait NodeFrom: Sized {
  fn node_from<'a, C: Row>(
    boxed_closure: Box<dyn Fn(&C) -> Self + Sync + Send + 'a>,
  ) -> Node<'a, C>;
  fn opt_node_from<'a, C: Row>(
    boxed_closure: Box<dyn Fn(&C) -> Option<Self> + Sync + Send + 'a>,
  ) -> Node<'a, C>;
}

macro_rules! impl_node_from {
  ($value:path, $ovalue:path, $t:ty) => {
    impl NodeFrom for $t {
      fn node_from<'a, C: Row>(
        boxed_closure: Box<dyn Fn(&C) -> Self + Sync + Send + 'a>,
      ) -> Node<'a, C> {
        $value(boxed_closure)
      }
      fn opt_node_from<'a, C: Row>(
        boxed_closure: Box<dyn Fn(&C) -> Option<Self> + Sync + Send + 'a>,
      ) -> Node<'a, C> {
        $ovalue(boxed_closure)
      }
    }
  };
}

impl_node_from!(Node::Bool, Node::OptBool, bool);
impl_node_from!(Node::U8, Node::OptU8, u8);
impl_node_from!(Node::U16, Node::OptU16, u16);
impl_node_from!(Node::U32, Node::OptU32, u32);
impl_node_from!(Node::U64, Node::OptU64, u64);
impl_node_from!(Node::I8, Node::OptI8, i8);
impl_node_from!(Node::I16, Node::OptI16, i16);
impl_node_from!(Node::I32, Node::OptI32, i32);
impl_node_from!(Node::I64, Node::OptI64, i64);
impl_node_from!(Node::F32, Node::OptF32, f32);
impl_node_from!(Node::F64, Node::OptF64, f64);

// CONSTANTS

// Here we could replace by Const in an enum
fn get_cst_node<'a, T: Table>(literal: &Literal) -> Result<Node<'a, T::RowType>, String> {
  match literal.clone() {
    Literal::Bool(v) => Ok(Node::<'a, T::RowType>::Bool(Box::new(move |_| v))),
    Literal::Char(v) => Ok(Node::<'a, T::RowType>::Char(Box::new(move |_| v))),
    Literal::U8(v) => Ok(Node::<'a, T::RowType>::U8(Box::new(move |_| v))),
    Literal::U16(v) => Ok(Node::<'a, T::RowType>::U16(Box::new(move |_| v))),
    Literal::U32(v) => Ok(Node::<'a, T::RowType>::U32(Box::new(move |_| v))),
    Literal::U64(v) => Ok(Node::<'a, T::RowType>::U64(Box::new(move |_| v))),
    Literal::I8(v) => Ok(Node::<'a, T::RowType>::I8(Box::new(move |_| v))),
    Literal::I16(v) => Ok(Node::<'a, T::RowType>::I16(Box::new(move |_| v))),
    Literal::I32(v) => Ok(Node::<'a, T::RowType>::I32(Box::new(move |_| v))),
    Literal::I64(v) => Ok(Node::<'a, T::RowType>::I64(Box::new(move |_| v))),
    Literal::F32(v) => Ok(Node::<'a, T::RowType>::F32(Box::new(move |_| v))),
    Literal::F64(v) => Ok(Node::<'a, T::RowType>::F64(Box::new(move |_| v))),
    Literal::String(v) => Ok(Node::<'a, T::RowType>::String(Box::new(move |_| v.clone()))),
    _ => Err(format!(
      "Type {:?} not compatible with constant",
      literal.get_type()
    )),
  }
}

// VARIABLE

fn get_var_node<'a, T: Table>(var: &Variable, table: &T) -> Result<Node<'a, T::RowType>, String> {
  let field_index = match var {
    Variable::ColName(cname) => table.col_index(cname).map(|i| i as u16),
    Variable::ColIndex(cindex) => Ok(*cindex),
  };
  field_index
    .and_then(|field_index| table.datatype(field_index).map(|dt| (field_index, dt)))
    .and_then(|(field_index, dt)| match &dt {
      FieldType::Bool => Ok(Node::<'a, T::RowType>::Bool(Box::new(move |row| {
        row.field_bool(field_index)
      }))),
      FieldType::Char => Ok(Node::<'a, T::RowType>::Char(Box::new(move |row| {
        row.field_char(field_index)
      }))),
      FieldType::U8 => Ok(Node::<'a, T::RowType>::U8(Box::new(move |row| {
        row.field_u8(field_index)
      }))),
      FieldType::U16 => Ok(Node::<'a, T::RowType>::U16(Box::new(move |row| {
        row.field_u16(field_index)
      }))),
      FieldType::U32 => Ok(Node::<'a, T::RowType>::U32(Box::new(move |row| {
        row.field_u32(field_index)
      }))),
      FieldType::U64 => Ok(Node::<'a, T::RowType>::U64(Box::new(move |row| {
        row.field_u64(field_index)
      }))),
      FieldType::I8 => Ok(Node::<'a, T::RowType>::I8(Box::new(move |row| {
        row.field_i8(field_index)
      }))),
      FieldType::I16 => Ok(Node::<'a, T::RowType>::I16(Box::new(move |row| {
        row.field_i16(field_index)
      }))),
      FieldType::I32 => Ok(Node::<'a, T::RowType>::I32(Box::new(move |row| {
        row.field_i32(field_index)
      }))),
      FieldType::I64 => Ok(Node::<'a, T::RowType>::I64(Box::new(move |row| {
        row.field_i64(field_index)
      }))),
      FieldType::F32 => Ok(Node::<'a, T::RowType>::F32(Box::new(move |row| {
        row.field_f32(field_index)
      }))),
      FieldType::F64 => Ok(Node::<'a, T::RowType>::F64(Box::new(move |row| {
        row.field_f64(field_index)
      }))),
      FieldType::String => Ok(Node::<'a, T::RowType>::String(Box::new(move |row| {
        row.field_str(field_index)
      }))),
      FieldType::Opt(ft) => match ft.as_ref() {
        FieldType::Bool => Ok(Node::<'a, T::RowType>::OptBool(Box::new(move |row| {
          row.field_opt_bool(field_index)
        }))),
        FieldType::Char => Ok(Node::<'a, T::RowType>::OptChar(Box::new(move |row| {
          row.field_opt_char(field_index)
        }))),
        FieldType::U8 => Ok(Node::<'a, T::RowType>::OptU8(Box::new(move |row| {
          row.field_opt_u8(field_index)
        }))),
        FieldType::U16 => Ok(Node::<'a, T::RowType>::OptU16(Box::new(move |row| {
          row.field_opt_u16(field_index)
        }))),
        FieldType::U32 => Ok(Node::<'a, T::RowType>::OptU32(Box::new(move |row| {
          row.field_opt_u32(field_index)
        }))),
        FieldType::U64 => Ok(Node::<'a, T::RowType>::OptU64(Box::new(move |row| {
          row.field_opt_u64(field_index)
        }))),
        FieldType::I8 => Ok(Node::<'a, T::RowType>::OptI8(Box::new(move |row| {
          row.field_opt_i8(field_index)
        }))),
        FieldType::I16 => Ok(Node::<'a, T::RowType>::OptI16(Box::new(move |row| {
          row.field_opt_i16(field_index)
        }))),
        FieldType::I32 => Ok(Node::<'a, T::RowType>::OptI32(Box::new(move |row| {
          row.field_opt_i32(field_index)
        }))),
        FieldType::I64 => Ok(Node::<'a, T::RowType>::OptI64(Box::new(move |row| {
          row.field_opt_i64(field_index)
        }))),
        FieldType::F32 => Ok(Node::<'a, T::RowType>::OptF32(Box::new(move |row| {
          row.field_opt_f32(field_index)
        }))),
        FieldType::F64 => Ok(Node::<'a, T::RowType>::OptF64(Box::new(move |row| {
          row.field_opt_f64(field_index)
        }))),
        FieldType::String => Ok(Node::<'a, T::RowType>::OptString(Box::new(move |row| {
          row.field_opt_str(field_index)
        }))),
        _ => Err(format!("Unsupported var type: {:?}", dt)),
      },
      _ => Err(format!("Unsupported var type: {:?}", dt)),
    })
}

// LOGICAL OP
// - Unary

fn get_boxed_unary_logical_op<'a, C, F>(
  arg: F,
  op: UnaryLogicalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  F: Fn(&C) -> bool + Sync + Send + 'a,
{
  match op {
    UnaryLogicalOperator::Not => Box::new(move |row| !arg(row)),
  }
}

fn get_boxed_unary_logical_op_opt<'a, C, F>(
  arg: F,
  op: UnaryLogicalOperator,
) -> Box<dyn Fn(&C) -> Option<bool> + Sync + Send + 'a>
where
  C: Row + 'a,
  F: Fn(&C) -> Option<bool> + Sync + Send + 'a,
{
  match op {
    UnaryLogicalOperator::Not => Box::new(move |row| arg(row).map(|r| !r)),
  }
}

// - Binary

fn get_boxed_logical_op<'a, C, L, R>(
  left: L,
  right: R,
  op: LogicalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> bool + Sync + Send + 'a,
  R: Fn(&C) -> bool + Sync + Send + 'a,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row) && right(row)),
    LogicalOperator::Or => Box::new(move |row| left(row) || right(row)),
  }
}

fn get_boxed_logical_op_opt_left<'a, C, L, R>(
  left: L,
  right: R,
  op: LogicalOperator,
) -> Box<dyn Fn(&C) -> Option<bool> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<bool> + Sync + Send + 'a,
  R: Fn(&C) -> bool + Sync + Send + 'a,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row).map(|l| l && right(row))),
    LogicalOperator::Or => Box::new(move |row| left(row).map(|l| l || right(row))),
  }
}

fn get_boxed_logical_op_opt_right<'a, C, L, R>(
  left: L,
  right: R,
  op: LogicalOperator,
) -> Box<dyn Fn(&C) -> Option<bool> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> bool + Sync + Send + 'a,
  R: Fn(&C) -> Option<bool> + Sync + Send + 'a,
{
  match op {
    LogicalOperator::And => Box::new(move |row| right(row).map(|r| left(row) && r)),
    LogicalOperator::Or => Box::new(move |row| right(row).map(|r| left(row) || r)),
  }
}

fn get_boxed_logical_op_opt_both<'a, C, L, R>(
  left: L,
  right: R,
  op: LogicalOperator,
) -> Box<dyn Fn(&C) -> Option<bool> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<bool> + Sync + Send + 'a,
  R: Fn(&C) -> Option<bool> + Sync + Send + 'a,
{
  match op {
    LogicalOperator::And => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l && r))),
    LogicalOperator::Or => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l || r))),
  }
}

// RELATIONAL OP
// - unary

// - binary

fn get_boxed_relational_op<'a, C, L, R, LT, RT>(
  left: L,
  right: R,
  op: RelationalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: PartialOrd<RT>,
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| left(row) < right(row)),
    RelationalOperator::Le => Box::new(move |row| left(row) <= right(row)),
    RelationalOperator::Ge => Box::new(move |row| left(row) >= right(row)),
    RelationalOperator::Gt => Box::new(move |row| left(row) > right(row)),
    RelationalOperator::Eq => Box::new(move |row| left(row) == right(row)),
    RelationalOperator::Ne => Box::new(move |row| left(row) != right(row)),
  }
}

fn get_boxed_relational_op_opt_left<'a, C, L, R, LT, RT>(
  left: L,
  right: R,
  op: RelationalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: PartialOrd<RT>,
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| left(row).is_some_and(|l| l < right(row))),
    RelationalOperator::Le => Box::new(move |row| left(row).is_some_and(|l| l <= right(row))),
    RelationalOperator::Ge => Box::new(move |row| left(row).is_some_and(|l| l >= right(row))),
    RelationalOperator::Gt => Box::new(move |row| left(row).is_some_and(|l| l > right(row))),
    RelationalOperator::Eq => Box::new(move |row| left(row).is_some_and(|l| l == right(row))),
    RelationalOperator::Ne => Box::new(move |row| left(row).is_some_and(|l| l != right(row))),
  }
}

fn get_boxed_relational_op_opt_right<'a, C, L, R, LT, RT>(
  left: L,
  right: R,
  op: RelationalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: PartialOrd<RT>,
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| right(row).is_some_and(|r| left(row) < r)),
    RelationalOperator::Le => Box::new(move |row| right(row).is_some_and(|r| left(row) <= r)),
    RelationalOperator::Ge => Box::new(move |row| right(row).is_some_and(|r| left(row) >= r)),
    RelationalOperator::Gt => Box::new(move |row| right(row).is_some_and(|r| left(row) > r)),
    RelationalOperator::Eq => Box::new(move |row| right(row).is_some_and(|r| left(row) == r)),
    RelationalOperator::Ne => Box::new(move |row| right(row).is_some_and(|r| left(row) != r)),
  }
}

fn get_boxed_relational_op_opt_both<'a, C, L, R, LT, RT>(
  left: L,
  right: R,
  op: RelationalOperator,
) -> Box<dyn Fn(&C) -> bool + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: PartialOrd<RT>,
{
  match op {
    RelationalOperator::Lt => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l < r))
        .unwrap_or(false)
    }),
    RelationalOperator::Le => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l <= r))
        .unwrap_or(false)
    }),
    RelationalOperator::Ge => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l >= r))
        .unwrap_or(false)
    }),
    RelationalOperator::Gt => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l > r))
        .unwrap_or(false)
    }),
    RelationalOperator::Eq => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l == r))
        .unwrap_or(false)
    }),
    RelationalOperator::Ne => Box::new(move |row| {
      left(row)
        .and_then(|l| right(row).map(|r| l != r))
        .unwrap_or(false)
    }),
  }
}

// BIT OP

fn get_boxed_bit_op<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: BitOperator,
) -> Box<dyn Fn(&C) -> T + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + BitAnd<RT, Output = T>
    + BitOr<RT, Output = T>
    + BitXor<RT, Output = T>
    + Shl<RT, Output = T>
    + Shr<RT, Output = T>,
{
  match op {
    BitOperator::And => Box::new(move |row| left(row) & right(row)),
    BitOperator::Or => Box::new(move |row| left(row) | right(row)),
    BitOperator::Xor => Box::new(move |row| left(row) ^ right(row)),
    BitOperator::Shl => Box::new(move |row| left(row) << right(row)),
    BitOperator::Shr => Box::new(move |row| left(row) >> right(row)),
  }
}

fn get_boxed_bit_op_opt_left<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: BitOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + BitAnd<RT, Output = T>
    + BitOr<RT, Output = T>
    + BitXor<RT, Output = T>
    + Shl<RT, Output = T>
    + Shr<RT, Output = T>,
{
  match op {
    BitOperator::And => Box::new(move |row| left(row).map(|l| l & right(row))),
    BitOperator::Or => Box::new(move |row| left(row).map(|l| l | right(row))),
    BitOperator::Xor => Box::new(move |row| left(row).map(|l| l ^ right(row))),
    BitOperator::Shl => Box::new(move |row| left(row).map(|l| l << right(row))),
    BitOperator::Shr => Box::new(move |row| left(row).map(|l| l >> right(row))),
  }
}

fn get_boxed_bit_op_opt_right<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: BitOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + BitAnd<RT, Output = T>
    + BitOr<RT, Output = T>
    + BitXor<RT, Output = T>
    + Shl<RT, Output = T>
    + Shr<RT, Output = T>,
{
  match op {
    BitOperator::And => Box::new(move |row| right(row).map(|r| left(row) & r)),
    BitOperator::Or => Box::new(move |row| right(row).map(|r| left(row) | r)),
    BitOperator::Xor => Box::new(move |row| right(row).map(|r| left(row) ^ r)),
    BitOperator::Shl => Box::new(move |row| right(row).map(|r| left(row) << r)),
    BitOperator::Shr => Box::new(move |row| right(row).map(|r| left(row) >> r)),
  }
}

fn get_boxed_bit_op_opt_both<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: BitOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + BitAnd<RT, Output = T>
    + BitOr<RT, Output = T>
    + BitXor<RT, Output = T>
    + Shl<RT, Output = T>
    + Shr<RT, Output = T>,
{
  match op {
    BitOperator::And => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l & r))),
    BitOperator::Or => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l | r))),
    BitOperator::Xor => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l ^ r))),
    BitOperator::Shl => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l << r))),
    BitOperator::Shr => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l >> r))),
  }
  /*match op {
    RelationalOperator::Lt => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  < r)).unwrap_or(false)),
    RelationalOperator::Le => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  <= r)).unwrap_or(false)),
    RelationalOperator::Ge => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  >= r)).unwrap_or(false)),
    RelationalOperator::Gt => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  > r)).unwrap_or(false)),
    RelationalOperator::Eq => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  == r)).unwrap_or(false)),
    RelationalOperator::Ne => Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l  != r)).unwrap_or(false)),
  }*/
}

// ARITHMETIC OP
// - unary

fn get_boxed_unary_arithm_op<'a, C, F, T>(
  arg: F,
  op: UnaryArithmeticOperator,
) -> Box<dyn Fn(&C) -> T + Sync + Send + 'a>
where
  C: Row + 'a,
  F: Fn(&C) -> T + Sync + Send + 'a,
  T: Neg<Output = T>,
{
  match op {
    UnaryArithmeticOperator::Minus => Box::new(move |row| arg(row).neg()),
    _ => unreachable!(), // Plus is not supposed to be used here
  }
}

fn get_boxed_unary_arithm_op_opt<'a, C, F, T>(
  arg: F,
  op: UnaryArithmeticOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  F: Fn(&C) -> Option<T> + Sync + Send + 'a,
  T: Neg<Output = T>,
{
  match op {
    UnaryArithmeticOperator::Minus => Box::new(move |row| arg(row).map(|r| r.neg())),
    _ => unreachable!(), // Plus is not supposed to be used here
  }
}

// - binary

fn get_boxed_arithm_op<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: ArithmeticOperator,
) -> Box<dyn Fn(&C) -> T + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + Sub<RT, Output = T>
    + Mul<RT, Output = T>
    + Div<RT, Output = T>
    + Rem<RT, Output = T>
    + Pow<RT, Output = T>,
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| left(row) + right(row)),
    ArithmeticOperator::Sub => Box::new(move |row| left(row) - right(row)),
    ArithmeticOperator::Mul => Box::new(move |row| left(row) * right(row)),
    ArithmeticOperator::Div => Box::new(move |row| left(row) / right(row)),
    ArithmeticOperator::Rem => Box::new(move |row| left(row) % right(row)),
  }
}

fn get_boxed_arithm_op_opt_left<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: ArithmeticOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> RT + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + Sub<RT, Output = T>
    + Mul<RT, Output = T>
    + Div<RT, Output = T>
    + Rem<RT, Output = T>
    + Pow<RT, Output = T>,
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| left(row).map(|l| l + right(row))),
    ArithmeticOperator::Sub => Box::new(move |row| left(row).map(|l| l - right(row))),
    ArithmeticOperator::Mul => Box::new(move |row| left(row).map(|l| l * right(row))),
    ArithmeticOperator::Div => Box::new(move |row| left(row).map(|l| l / right(row))),
    ArithmeticOperator::Rem => Box::new(move |row| left(row).map(|l| l % right(row))),
  }
}

fn get_boxed_arithm_op_opt_right<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: ArithmeticOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> LT + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + Sub<RT, Output = T>
    + Mul<RT, Output = T>
    + Div<RT, Output = T>
    + Rem<RT, Output = T>
    + Pow<RT, Output = T>,
{
  match op {
    ArithmeticOperator::Add => Box::new(move |row| right(row).map(|r| left(row) + r)),
    ArithmeticOperator::Sub => Box::new(move |row| right(row).map(|r| left(row) - r)),
    ArithmeticOperator::Mul => Box::new(move |row| right(row).map(|r| left(row) * r)),
    ArithmeticOperator::Div => Box::new(move |row| right(row).map(|r| left(row) / r)),
    ArithmeticOperator::Rem => Box::new(move |row| right(row).map(|r| left(row) % r)),
  }
}

fn get_boxed_arithm_op_opt_both<'a, C, L, R, LT, RT, T>(
  left: L,
  right: R,
  op: ArithmeticOperator,
) -> Box<dyn Fn(&C) -> Option<T> + Sync + Send + 'a>
where
  C: Row + 'a,
  L: Fn(&C) -> Option<LT> + Sync + Send + 'a,
  R: Fn(&C) -> Option<RT> + Sync + Send + 'a,
  LT: Add<RT, Output = T>
    + Sub<RT, Output = T>
    + Mul<RT, Output = T>
    + Div<RT, Output = T>
    + Rem<RT, Output = T>
    + Pow<RT, Output = T>,
{
  match op {
    ArithmeticOperator::Add => {
      Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l + r)))
    }
    ArithmeticOperator::Sub => {
      Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l - r)))
    }
    ArithmeticOperator::Mul => {
      Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l * r)))
    }
    ArithmeticOperator::Div => {
      Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l / r)))
    }
    ArithmeticOperator::Rem => {
      Box::new(move |row| left(row).and_then(|l| right(row).map(|r| l % r)))
    }
  }
}

// CAST

// FUNC
// - univar

fn abs_func<'a, T>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
{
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

fn single_real_arg_func<'a, T, F, D>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
  funcf: F,
  funcd: D,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
  F: Fn(f32) -> f32 + Sync + Send + 'a,
  D: Fn(f64) -> f64 + Sync + Send + 'a,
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
    Node::OptU8(f) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).map(|r| funcf(r as f32))
    }))),
    Node::OptU16(f) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).map(|r| funcf(r as f32))
    }))),
    Node::OptU32(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptU64(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI8(f) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).map(|r| funcf(r as f32))
    }))),
    Node::OptI16(f) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).map(|r| funcf(r as f32))
    }))),
    Node::OptI32(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI64(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| f(row).map(&funcf)))),
    Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(&funcd)))),
    _ => Err(String::from("Incompatible arg for func")),
  }
}

fn double_real_arg_func<'a, T, F, D>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
  funcf: F,
  funcd: D,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
  F: Fn(f32, f32) -> f32 + Sync + Send + 'a,
  D: Fn(f64, f64) -> f64 + Sync + Send + 'a,
{
  let right = compile_recur(it, table)?;
  let left = compile_recur(it, table)?;
  match (left, right) {
    (Node::F32(f), Node::F32(s)) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
    (Node::F32(f), Node::OptF32(s)) => Ok(Node::OptF32(Box::new(move |row| {
      s(row).map(|s| funcf(f(row), s))
    }))),
    (Node::OptF32(f), Node::F32(s)) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).map(|f| funcf(f, s(row)))
    }))),
    (Node::OptF32(f), Node::OptF32(s)) => Ok(Node::OptF32(Box::new(move |row| {
      f(row).and_then(|f| s(row).map(|s| funcf(f, s)))
    }))),
    (Node::F64(f), Node::F64(s)) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
    (Node::F64(f), Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| {
      s(row).map(|s| funcd(f(row), s))
    }))),
    (Node::OptF64(f), Node::F64(s)) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|f| funcd(f, s(row)))
    }))),
    (Node::OptF64(f), Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).and_then(|f| s(row).map(|s| funcd(f, s)))
    }))),
    // F64 or OptF64 is one is of this type
    (Node::F64(f), second) => match second.into_f64()? {
      Node::F64(s) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
      Node::OptF64(s) => Ok(Node::OptF64(Box::new(move |row| {
        s(row).map(|s| funcd(f(row), s))
      }))),
      _ => unreachable!(),
    },
    (Node::OptF64(f), second) => match second.into_f64()? {
      Node::F64(s) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).map(|f| funcd(f, s(row)))
      }))),
      Node::OptF64(s) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).and_then(|f| s(row).map(|s| funcd(f, s)))
      }))),
      _ => unreachable!(),
    },
    (first, Node::F64(s)) => match first.into_f64()? {
      Node::F64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
      Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).map(|f| funcd(f, s(row)))
      }))),
      _ => unreachable!(),
    },
    (first, Node::OptF64(s)) => match first.into_f64()? {
      Node::F64(f) => Ok(Node::OptF64(Box::new(move |row| {
        s(row).map(|s| funcd(f(row), s))
      }))),
      Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).and_then(|f| s(row).map(|s| funcd(f, s)))
      }))),
      _ => unreachable!(),
    },
    // F32 or OptF32 is one is of this type (F64 already considered before)
    // WARNING: even if other type is i/u64 or i/u32, MAY BE CHANGED IN THE FUTURE!
    (Node::F32(f), second) => match second.into_f32()? {
      Node::F32(s) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
      Node::OptF32(s) => Ok(Node::OptF32(Box::new(move |row| {
        s(row).map(|s| funcf(f(row), s))
      }))),
      _ => unreachable!(),
    },
    (Node::OptF32(f), second) => match second.into_f32()? {
      Node::F32(s) => Ok(Node::OptF32(Box::new(move |row| {
        f(row).map(|f| funcf(f, s(row)))
      }))),
      Node::OptF32(s) => Ok(Node::OptF32(Box::new(move |row| {
        f(row).and_then(|f| s(row).map(|s| funcf(f, s)))
      }))),
      _ => unreachable!(),
    },
    (first, Node::F32(s)) => match first.into_f32()? {
      Node::F32(f) => Ok(Node::F32(Box::new(move |row| funcf(f(row), s(row))))),
      Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| {
        f(row).map(|f| funcf(f, s(row)))
      }))),
      _ => unreachable!(),
    },
    (first, Node::OptF32(s)) => match first.into_f32()? {
      Node::F32(f) => Ok(Node::OptF32(Box::new(move |row| {
        s(row).map(|s| funcf(f(row), s))
      }))),
      Node::OptF32(f) => Ok(Node::OptF32(Box::new(move |row| {
        f(row).and_then(|f| s(row).map(|s| funcf(f, s)))
      }))),
      _ => unreachable!(),
    },
    // Else (no F32, no F64) => use F32 for 1 or 2 bytes type and f64 for 4 and 8 byte types?
    // So far, simpler to use f64 everywhere...
    (first, second) => match (first.into_f64()?, second.into_f64()?) {
      (Node::F64(f), Node::F64(s)) => Ok(Node::F64(Box::new(move |row| funcd(f(row), s(row))))),
      (Node::F64(f), Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| {
        s(row).map(|s| funcd(f(row), s))
      }))),
      (Node::OptF64(f), Node::F64(s)) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).map(|f| funcd(f, s(row)))
      }))),
      (Node::OptF64(f), Node::OptF64(s)) => Ok(Node::OptF64(Box::new(move |row| {
        f(row).and_then(|f| s(row).map(|s| funcd(f, s)))
      }))),
      _ => unreachable!(),
    },
  }
}

fn single_1arg_f64_func<'a, T, D>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
  funcd: D,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
  D: Fn(f64) -> f64 + Sync + Send + 'a,
{
  let elem = compile_recur(it, table)?;
  match elem {
    Node::U8(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::U16(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::U32(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::U64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I8(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I16(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I32(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::I64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::F32(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row) as f64)))),
    Node::F64(f) => Ok(Node::F64(Box::new(move |row| funcd(f(row))))),
    Node::OptU8(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptU16(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptU32(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptU64(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI8(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI16(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI32(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptI64(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptF32(f) => Ok(Node::OptF64(Box::new(move |row| {
      f(row).map(|r| funcd(r as f64))
    }))),
    Node::OptF64(f) => Ok(Node::OptF64(Box::new(move |row| f(row).map(&funcd)))),
    _ => Err(String::from("Incompatible arg for func")),
  }
}

fn parse_func<'a, T, O>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
  O: FromStr + NodeFrom + Default,
{
  let elem = compile_recur(it, table)?;
  match elem {
    Node::String(f) => Ok(O::node_from::<T::RowType>(Box::new(move |row| {
      O::from_str(f(row).as_str()).unwrap_or_default()
    }))),
    Node::OptString(f) => Ok(O::node_from::<T::RowType>(Box::new(move |row| {
      f(row)
        .map(|s| O::from_str(s.as_str()).unwrap_or_default())
        .unwrap_or(O::default())
    }))),
    _ => Err(String::from("Parse only possible for input String")),
  }
}

fn parse_opt_func<'a, T, O>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
  O: FromStr + NodeFrom + Default,
{
  let elem = compile_recur(it, table)?;
  match elem {
    Node::String(f) => Ok(O::opt_node_from::<T::RowType>(Box::new(move |row| {
      O::from_str(f(row).as_str()).ok()
    }))),
    Node::OptString(f) => Ok(O::opt_node_from::<T::RowType>(Box::new(move |row| {
      f(row).and_then(|s| O::from_str(s.as_str()).ok())
    }))),
    _ => Err(String::from(
      "Optional parse only possible for input String or OptString",
    )),
  }
}

/// Build a single closure to be called from the given list of tokens in the postfix order
/// (i.e. the input is the output of the shunting-yard algorithm).
/// The Node is a simple enum containing the the closure associated with its return type.
pub fn compile<'a, T>(postfix_tokens: Vec<Token>, table: &T) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
{
  /*println!("Postfix:");
  for t in postfix_tokens.iter() {
    println!("{:?}", t);
  }
  println!("Infix:");
  for t in postfix_tokens.iter().rev() {
    println!("{:?}", t);
  }*/
  compile_recur(&mut postfix_tokens.iter().rev().peekable(), table)
}

fn compile_recur<'a, T>(
  it: &mut Peekable<Rev<Iter<Token>>>,
  table: &T,
) -> Result<Node<'a, T::RowType>, String>
where
  T: Table,
  T::RowType: 'a,
{
  match it.next() {
    None => Err(String::from("Tokens depleted!")),
    Some(token) => {
      match token {
        Token::Variable(v) => get_var_node(v, table),
        Token::Literal(v) => get_cst_node::<T>(v),
        Token::Cast(c) => {
          let elem = compile_recur(it, table)?;
          match c {
            Cast::Bool => elem.cast_as_bool(),
            Cast::Char => elem.cast_as_char(),
            Cast::U8 => elem.cast_as_u8(),
            Cast::U16 => elem.cast_as_u16(),
            Cast::U32 => elem.cast_as_u32(),
            Cast::U64 => elem.cast_as_u64(),
            Cast::I8 => elem.cast_as_i8(),
            Cast::I16 => elem.cast_as_i16(),
            Cast::I32 => elem.cast_as_i32(),
            Cast::I64 => elem.cast_as_i64(),
            Cast::F32 => elem.cast_as_f32(),
            Cast::F64 => elem.cast_as_f64(),
            Cast::String => elem.cast_as_string(),
          }
        }
        Token::Function(f) => match f {
          Func::Abs => abs_func(it, table),
          // Single f32 or f64 arg
          Func::Sqrt => single_real_arg_func(it, table, |f| f.sqrt(), |d| d.sqrt()),
          Func::Exp => single_real_arg_func(it, table, |f| f.exp(), |d| d.exp()),
          Func::Ln => single_real_arg_func(it, table, |f| f.ln(), |d| d.ln()),
          Func::Log10 => single_real_arg_func(it, table, |f| f.log10(), |d| d.log10()),
          Func::ToRadians => {
            single_real_arg_func(it, table, |f| f.to_radians(), |d| d.to_radians())
          }
          Func::ToDegrees => {
            single_real_arg_func(it, table, |f| f.to_degrees(), |d| d.to_degrees())
          }
          Func::Sin => single_real_arg_func(it, table, |f| f.sin(), |d| d.sin()),
          Func::Cos => single_real_arg_func(it, table, |f| f.cos(), |d| d.cos()),
          Func::Tan => single_real_arg_func(it, table, |f| f.tan(), |d| d.tan()),
          Func::Asin => single_real_arg_func(it, table, |f| f.asin(), |d| d.asin()),
          Func::Acos => single_real_arg_func(it, table, |f| f.acos(), |d| d.acos()),
          Func::Atan => single_real_arg_func(it, table, |f| f.atan(), |d| d.atan()),
          // Parse
          Func::ParseBool => parse_func::<T, bool>(it, table),
          Func::ParseU8 => parse_func::<T, u8>(it, table),
          Func::ParseU16 => parse_func::<T, u16>(it, table),
          Func::ParseU32 => parse_func::<T, u32>(it, table),
          Func::ParseU64 => parse_func::<T, u64>(it, table),
          Func::ParseI8 => parse_func::<T, i8>(it, table),
          Func::ParseI16 => parse_func::<T, i16>(it, table),
          Func::ParseI32 => parse_func::<T, i32>(it, table),
          Func::ParseI64 => parse_func::<T, i64>(it, table),
          Func::ParseF32 => parse_func::<T, f32>(it, table),
          Func::ParseF64 => parse_func::<T, f64>(it, table),
          Func::ParseOptBool => parse_opt_func::<T, bool>(it, table),
          Func::ParseOptU8 => parse_opt_func::<T, u8>(it, table),
          Func::ParseOptU16 => parse_opt_func::<T, u16>(it, table),
          Func::ParseOptU32 => parse_opt_func::<T, u32>(it, table),
          Func::ParseOptU64 => parse_opt_func::<T, u64>(it, table),
          Func::ParseOptI8 => parse_opt_func::<T, i8>(it, table),
          Func::ParseOptI16 => parse_opt_func::<T, i16>(it, table),
          Func::ParseOptI32 => parse_opt_func::<T, i32>(it, table),
          Func::ParseOptI64 => parse_opt_func::<T, i64>(it, table),
          Func::ParseOptF32 => parse_opt_func::<T, f32>(it, table),
          Func::ParseOptF64 => parse_opt_func::<T, f64>(it, table),
          // 2x f32 or f64 args
          Func::Pow => double_real_arg_func(it, table, |f, s| f.powf(s), |f, s| f.powf(s)),
          Func::Atan2 => double_real_arg_func(it, table, |f, s| f.atan2(s), |f, s| f.atan2(s)),
          // Format
          Func::Format => {
            let val = compile_recur(it, table)?;
            if let Some(&&Token::Literal(Literal::String(fmt))) = it.peek().as_ref() {
              // The format is the same for all rows
              let formatter = Format::parse(fmt).map_err(|e| e.to_string())?;
              it.next(); // Consume the peeked token
              match formatter {
                Format::IntFormat(int_fmt) => match val {
                  Node::U8(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::U16(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::U32(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::U64(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::I8(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::I16(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::I32(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  Node::I64(val) => Ok(Node::String(Box::new(move |row| int_fmt.format(val(row))))),
                  _ => Err(String::from(
                    "IntFormat available only with type U8-64 or I8-64",
                  )),
                },
                Format::FloatFormat(float_fmt) => match val {
                  Node::F32(val) => Ok(Node::String(Box::new(move |row| {
                    float_fmt.format(val(row))
                  }))),
                  Node::F64(val) => Ok(Node::String(Box::new(move |row| {
                    float_fmt.format(val(row))
                  }))),
                  _ => Err(String::from(
                    "FloatFormat available only with type F32 or F64",
                  )),
                },
              }
            } else {
              Err(String::from(
                "The fmt method argument 1/2 must be a constant like '%+010d'.",
              ))
            }
          }
          Func::FormatOpt => {
            let val = compile_recur(it, table)?;
            let null_value = if let Some(&&Token::Literal(Literal::String(null_placeholder))) =
              it.peek().as_ref()
            {
              it.next(); // Consume the peeked token
              Ok(null_placeholder.clone())
            } else {
              Err(String::from(
                "The fmt_opt method argument 2/3 must be a constant like '-999'.",
              ))
            }?;
            if let Some(&&Token::Literal(Literal::String(fmt))) = it.peek().as_ref() {
              // The format is the same for all rows
              let formatter = Format::parse(fmt).map_err(|e| e.to_string())?;
              it.next(); // Consume the peeked token
              match formatter {
                Format::IntFormat(int_fmt) => match val {
                  Node::OptU8(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptU16(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptU32(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptU64(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptI8(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptI16(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptI32(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  Node::OptI64(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| int_fmt.format(v))
                  }))),
                  _ => Err(String::from(
                    "IntFormat available only with type OptU8-64 or OptI8-64",
                  )),
                },
                Format::FloatFormat(float_fmt) => match val {
                  Node::OptF32(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| float_fmt.format(v))
                  }))),
                  Node::OptF64(val) => Ok(Node::String(Box::new(move |row| {
                    val(row).map_or(null_value.clone(), |v| float_fmt.format(v))
                  }))),
                  _ => Err(String::from(
                    "FloatFormat available only with type OptF32 or OptF64",
                  )),
                },
              }
            } else {
              Err(String::from(
                "The fmt_opt method argument 1/3 must be a constant like '%+010d'.",
              ))
            }
          }
          // Astrometric functions
          Func::Hpx => {
            let de_deg = compile_recur(it, table)?.into_f64()?;
            let ra_deg = compile_recur(it, table)?.into_f64()?;
            if let Some(&&Token::Literal(Literal::U8(depth))) = it.peek().as_ref() {
              let depth = *depth;
              it.next();
              match (ra_deg, de_deg) {
                // Check if all F64 or at least one OptF64!!
                (Node::F64(ra_deg), Node::F64(de_deg)) => Ok(Node::U64(Box::new(move |row| {
                  hash(depth, ra_deg(row).to_radians(), de_deg(row).to_radians())
                }))),
                (ra_deg, de_deg) => {
                  let ra_deg = ra_deg.into_opt()?;
                  let de_deg = de_deg.into_opt()?;
                  match (ra_deg, de_deg) {
                    (Node::OptF64(ra_deg), Node::OptF64(de_deg)) => {
                      Ok(Node::OptU64(Box::new(move |row| {
                        match (ra_deg(row), de_deg(row)) {
                          (Some(ra), Some(de)) => {
                            Some(hash(depth, ra.to_radians(), de.to_radians()))
                          }
                          _ => None,
                        }
                      })))
                    }
                    _ => unreachable!(),
                  }
                }
              }
            } else {
              let depth = compile_recur(it, table)?.into_u8()?;
              match (depth, ra_deg, de_deg) {
                // Check if all F64 or at least one OptF64!!
                (Node::U8(depth), Node::F64(ra_deg), Node::F64(de_deg)) => {
                  Ok(Node::U64(Box::new(move |row| {
                    hash(
                      depth(row),
                      ra_deg(row).to_radians(),
                      de_deg(row).to_radians(),
                    )
                  })))
                }
                (depth, ra_deg, de_deg) => {
                  let depth = depth.into_opt()?;
                  let ra_deg = ra_deg.into_opt()?;
                  let de_deg = de_deg.into_opt()?;
                  match (depth, ra_deg, de_deg) {
                    (Node::OptU8(depth), Node::OptF64(ra_deg), Node::OptF64(de_deg)) => {
                      Ok(Node::OptU64(Box::new(move |row| {
                        match (depth(row), ra_deg(row), de_deg(row)) {
                          (Some(depth), Some(ra), Some(de)) => {
                            Some(hash(depth, ra.to_radians(), de.to_radians()))
                          }
                          _ => None,
                        }
                      })))
                    }
                    _ => unreachable!(),
                  }
                }
              }
            }
          }
          Func::JName => {
            let de_deg = compile_recur(it, table)?.into_f64()?;
            let ra_deg = compile_recur(it, table)?.into_f64()?;
            if let Some(&&Token::Literal(Literal::String(fmt))) = it.peek().as_ref() {
              // The format is the same for all rows
              let jnfmt = JNameFmt::from_str(fmt).map_err(|e| e.to_string())?;
              it.next(); // Consume the peeked token
              match (ra_deg, de_deg) {
                // Both are F64
                (Node::F64(ra_deg), Node::F64(de_deg)) => Ok(Node::String(Box::new(move |row| {
                  jnfmt.to_str(ra_deg(row), de_deg(row))
                }))),
                // At least one is an OptF64
                (ra_deg, de_deg) => {
                  let ra_deg = ra_deg.into_opt()?;
                  let de_deg = de_deg.into_opt()?;
                  match (ra_deg, de_deg) {
                    (Node::OptF64(ra_deg), Node::OptF64(de_deg)) => {
                      Ok(Node::OptString(Box::new(move |row| {
                        match (ra_deg(row), de_deg(row)) {
                          (Some(ra), Some(de)) => Some(jnfmt.to_str(ra, de)),
                          _ => None,
                        }
                      })))
                    }
                    _ => unreachable!(),
                  }
                }
              }
            } else {
              Err(String::from("The Jname argument 1/3 must be a constant."))
              // The format is different for each row
              /*let fmt = compile_recur(it, table)?;
              match (fmt, ra_deg, de_deg) {
                (Node::String(fmt), Node::F64(ra_deg), Node::F64(de_deg)) => {
                  todo!()
                },
                (fmt, ra_deg, de_deg) => {
                  todo!()
                }
              }*/
            }
          }
          Func::Jd2Mjd => single_1arg_f64_func(it, table, jd2mjd),
          Func::Mjd2Jd => single_1arg_f64_func(it, table, mjd2jd),
          Func::Mjd2JulianEpoch => single_1arg_f64_func(it, table, mjd2julian_epoch),
          Func::JulianEpoch2Mjd => single_1arg_f64_func(it, table, julian_epoch2mjd),
          Func::Haversine => {
            let de2_deg = compile_recur(it, table)?.into_f64()?;
            let ra2_deg = compile_recur(it, table)?.into_f64()?;
            let de1_deg = compile_recur(it, table)?.into_f64()?;
            let ra1_deg = compile_recur(it, table)?.into_f64()?;
            match (ra1_deg, de1_deg, ra2_deg, de2_deg) {
              // Check if all F64 or one OptF64!!
              (Node::F64(ra1_deg), Node::F64(de1_deg), Node::F64(ra2_deg), Node::F64(de2_deg)) => {
                Ok(Node::F64(Box::new(move |row| {
                  haversine_dist_deg(ra1_deg(row), de1_deg(row), ra2_deg(row), de2_deg(row))
                })))
              }
              // If at least one input is nullable, make all of them nullable (not to have to
              // deal with the 2^4 = 16 possibilities).
              (ra1_deg, de1_deg, ra2_deg, de2_deg) => {
                let ra1_deg = ra1_deg.into_opt()?;
                let de1_deg = de1_deg.into_opt()?;
                let ra2_deg = ra2_deg.into_opt()?;
                let de2_deg = de2_deg.into_opt()?;
                match (ra1_deg, de1_deg, ra2_deg, de2_deg) {
                  (
                    Node::OptF64(ra1_deg),
                    Node::OptF64(de1_deg),
                    Node::OptF64(ra2_deg),
                    Node::OptF64(de2_deg),
                  ) => Ok(Node::OptF64(Box::new(move |row| {
                    match (ra1_deg(row), de1_deg(row), ra2_deg(row), de2_deg(row)) {
                      (Some(ra1), Some(de1), Some(ra2), Some(de2)) => {
                        Some(haversine_dist_deg(ra1, de1, ra2, de2))
                      }
                      _ => None,
                    }
                  }))),
                  _ => unreachable!(),
                }
              }
            }
          }
          Func::PmPropagate => {
            let epoch_diff_yr = compile_recur(it, table)?.into_f64()?;
            let pm_de_mas_per_yr = compile_recur(it, table)?.into_f64()?;
            let pm_ra_mas_per_yr = compile_recur(it, table)?.into_f64()?;
            let de_deg = compile_recur(it, table)?.into_f64()?;
            let ra_deg = compile_recur(it, table)?.into_f64()?;
            match (
              ra_deg,
              de_deg,
              pm_ra_mas_per_yr,
              pm_de_mas_per_yr,
              epoch_diff_yr,
            ) {
              // Check if all F64 or at least one OptF64!!
              (Node::F64(ra), Node::F64(de), Node::F64(pmra), Node::F64(pmde), Node::F64(dt)) => {
                Ok(Node::Array2xF64(Box::new(move |row| {
                  pm_propagate_usual_units(ra(row), de(row), pmra(row), pmde(row), dt(row))
                })))
              }
              // If at least one input is nullable, make all of them nullable (not to have to
              // deal with the 2^5 = 32 possibilities).
              (ra_deg, de_deg, pm_ra_mas_per_yr, pm_de_mas_per_yr, epoch_diff_yr) => {
                let ra_deg = ra_deg.into_opt()?;
                let de_deg = de_deg.into_opt()?;
                let pm_ra_mas_per_yr = pm_ra_mas_per_yr.into_opt()?;
                let pm_de_mas_per_yr = pm_de_mas_per_yr.into_opt()?;
                let epoch_diff_yr = epoch_diff_yr.into_opt()?;
                match (
                  ra_deg,
                  de_deg,
                  pm_ra_mas_per_yr,
                  pm_de_mas_per_yr,
                  epoch_diff_yr,
                ) {
                  (
                    Node::OptF64(ra_deg),
                    Node::OptF64(de_deg),
                    Node::OptF64(pm_ra_mas_per_yr),
                    Node::OptF64(pm_de_mas_per_yr),
                    Node::OptF64(epoch_diff_yr),
                  ) => Ok(Node::OptArray2xF64(Box::new(move |row| {
                    match (
                      ra_deg(row),
                      de_deg(row),
                      pm_ra_mas_per_yr(row),
                      pm_de_mas_per_yr(row),
                      epoch_diff_yr(row),
                    ) {
                      (Some(ra), Some(de), Some(pmra), Some(pmde), Some(dt)) => {
                        Some(pm_propagate_usual_units(ra, de, pmra, pmde, dt))
                      }
                      _ => None,
                    }
                  }))),
                  _ => unreachable!(),
                }
              }
            }
          }
        },
        Token::VarFunc(vf) => {
          let n = vf.n_args;
          let mut v: Vec<Node<T::RowType>> = Vec::with_capacity(n as usize);
          for _ in 0..n {
            let node = compile_recur(it, table)?;
            v.push(node);
          }
          // IGNORE THIS SO FAR, SIMPLER TO ASK USER TO EXPLICITLY CAST
          // IT IS THE RESPONSIBILITY OF EACH VAR_FUNC TO HANDLE ITS OWN ARGUMENTS
          // (CAN BE A MIX OF TYPES, INCLUDING OR NOT OPT, ...)
          // Check for Option? (if one option, all options)
          // let contains_opt = v.iter().fold(false,|b, n| b || n.is_opt());
          // Check for Stronger type
          // Set everyone to the same type
          // Chek types
          /*let arg_type = v.first().unwrap().get_type();
          for n in v.iter().skip(1) {
            if !n.get_type().eq(&arg_type) {
              return Err(String::from("Different argument types in same variadic function. Add explicit casts."));
            }
          }*/
          match vf.vfunc {
            VarFunc::CMin => {
              // Ensures that all nodes have the same type (or Opt of same type)
              todo!()
            }
            VarFunc::CMax => {
              // Ensures that all nodes have the same type (or Opt of same type)
              todo!()
            }
            VarFunc::CAvg => {
              // Allow for 2 output types: F64 or OptF64
              // * determine if contains optional
              let mut contains_opt = false;
              for node in &v {
                contains_opt |= node.is_opt();
              }
              // * tranforms all node in (Opt)F64
              let nodes = v
                .drain(..)
                .map(|node| node.into_f64())
                .collect::<Result<Vec<Node<_>>, _>>()?;
              if contains_opt {
                Ok(Node::OptF64(Box::new(move |row| {
                  let (sum, n) = nodes
                    .iter()
                    .filter_map(|node| match node {
                      Node::F64(f) => Some(f(row)),
                      Node::OptF64(f) => f(row),
                      _ => unreachable!(), // I  hope an error is raised if Node not transformed
                    })
                    .fold((0.0, 0_u16), |(sum, n), val| (sum + val, n + 1));
                  if n == 0 { None } else { Some(sum / (n as f64)) }
                })))
              } else {
                let n = nodes.len() as f64;
                Ok(Node::F64(Box::new(move |row| {
                  nodes
                    .iter()
                    .map(|node| match node {
                      Node::F64(f) => f(row),
                      _ => unreachable!(), // I  hope an error is raised if Node not transformed
                    })
                    .sum::<f64>()
                    / n
                })))
              }
            }
            VarFunc::Concat => {
              v = v
                .drain(..)
                .map(|n| n.cast_as_string())
                .collect::<Result<Vec<Node<T::RowType>>, String>>()?;
              Ok(Node::String(Box::new(move |row| {
                v.iter().rev().fold(String::new(), |mut acc, n| {
                  //  Node::String ...
                  match n {
                    Node::String(sf) => acc.push_str(&sf(row)),
                    Node::OptString(opt_sf) => {
                      acc.push_str(&opt_sf(row).unwrap_or_else(|| String::from("NULL")))
                    }
                    _ => unreachable!(), // because of the 'cast_as_string'
                  };
                  acc
                })
              })))
            }
          }
        }
        Token::UnaryLogicalOperator(op) => {
          let elem = compile_recur(it, table)?;
          match elem {
            Node::Bool(f) => Ok(Node::Bool(get_boxed_unary_logical_op(f, op.clone()))),
            Node::OptBool(f) => Ok(Node::OptBool(get_boxed_unary_logical_op_opt(f, op.clone()))),
            _ => Err(String::from(
              "Incompatible arg type. Expected: Bool or OptBool",
            )),
          }
        }
        Token::LogicalOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          match (left, right) {
            (Node::Bool(l), Node::Bool(r)) => {
              Ok(Node::Bool(get_boxed_logical_op(l, r, op.clone())))
            }
            (Node::OptBool(l), Node::Bool(r)) => Ok(Node::OptBool(get_boxed_logical_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::Bool(l), Node::OptBool(r)) => Ok(Node::OptBool(get_boxed_logical_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::OptBool(
              get_boxed_logical_op_opt_both(l, r, op.clone()),
            )),
            _ => Err(String::from(
              "Incompatible arg types. Expected: 2x Bool or OptBool.",
            )),
          }
        }
        Token::UnaryRelationalOperator(op) => {
          let elem = compile_recur(it, table)?;
          match op.clone() {
            UnaryRelationalOperator::IsNull => match elem {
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
              _ => Err(format!(
                "Incompatible arg types. Expected: Option. Actual: {:?}",
                elem.get_type()
              )),
            },
            UnaryRelationalOperator::IsNotNull => match elem {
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
              _ => Err(format!(
                "Incompatible arg types. Expected: Option. Actual: {:?}",
                elem.get_type()
              )),
            },
            UnaryRelationalOperator::Like(lop) => match elem {
              Node::String(f) => Ok(Node::Bool(Box::new(move |row| lop.apply(&f(row))))),
              Node::OptString(f) => Ok(Node::Bool(Box::new(move |row| {
                f(row).is_some_and(|s| lop.apply(&s))
              }))),
              _ => Err(format!(
                "Incompatible arg type. Expected: Bool or OptBool. Actual: {:?}",
                elem.get_type()
              )),
            },
          }
        }
        Token::BitOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          // TODO: make a more complex switch case instead of using "to_compatible_type"
          let (left, right) = to_compatible_type(left, right)?;
          // - save types to print in case of error
          let (left_type, right_type) = (left.get_type(), right.get_type());
          match (left, right) {
            (Node::U8(l), Node::U8(r)) => Ok(Node::U8(get_boxed_bit_op(l, r, op.clone()))),
            (Node::U16(l), Node::U16(r)) => Ok(Node::U16(get_boxed_bit_op(l, r, op.clone()))),
            (Node::U32(l), Node::U32(r)) => Ok(Node::U32(get_boxed_bit_op(l, r, op.clone()))),
            (Node::U64(l), Node::U64(r)) => Ok(Node::U64(get_boxed_bit_op(l, r, op.clone()))),
            (Node::I8(l), Node::I8(r)) => Ok(Node::I8(get_boxed_bit_op(l, r, op.clone()))),
            (Node::I16(l), Node::I16(r)) => Ok(Node::I16(get_boxed_bit_op(l, r, op.clone()))),
            (Node::I32(l), Node::I32(r)) => Ok(Node::I32(get_boxed_bit_op(l, r, op.clone()))),
            (Node::I64(l), Node::I64(r)) => Ok(Node::I64(get_boxed_bit_op(l, r, op.clone()))),
            (Node::U8(l), Node::OptU8(r)) => {
              Ok(Node::OptU8(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::U16(l), Node::OptU16(r)) => {
              Ok(Node::OptU16(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::U32(l), Node::OptU32(r)) => {
              Ok(Node::OptU32(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::U64(l), Node::OptU64(r)) => {
              Ok(Node::OptU64(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::I8(l), Node::OptI8(r)) => {
              Ok(Node::OptI8(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::I16(l), Node::OptI16(r)) => {
              Ok(Node::OptI16(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::I32(l), Node::OptI32(r)) => {
              Ok(Node::OptI32(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::I64(l), Node::OptI64(r)) => {
              Ok(Node::OptI64(get_boxed_bit_op_opt_right(l, r, op.clone())))
            }
            (Node::OptU8(l), Node::U8(r)) => {
              Ok(Node::OptU8(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU16(l), Node::U16(r)) => {
              Ok(Node::OptU16(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU32(l), Node::U32(r)) => {
              Ok(Node::OptU32(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU64(l), Node::U64(r)) => {
              Ok(Node::OptU64(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI8(l), Node::I8(r)) => {
              Ok(Node::OptI8(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI16(l), Node::I16(r)) => {
              Ok(Node::OptI16(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI32(l), Node::I32(r)) => {
              Ok(Node::OptI32(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI64(l), Node::I64(r)) => {
              Ok(Node::OptI64(get_boxed_bit_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU8(l), Node::OptU8(r)) => {
              Ok(Node::OptU8(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU16(l), Node::OptU16(r)) => {
              Ok(Node::OptU16(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU32(l), Node::OptU32(r)) => {
              Ok(Node::OptU32(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU64(l), Node::OptU64(r)) => {
              Ok(Node::OptU64(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI8(l), Node::OptI8(r)) => {
              Ok(Node::OptI8(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI16(l), Node::OptI16(r)) => {
              Ok(Node::OptI16(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI32(l), Node::OptI32(r)) => {
              Ok(Node::OptI32(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI64(l), Node::OptI64(r)) => {
              Ok(Node::OptI64(get_boxed_bit_op_opt_both(l, r, op.clone())))
            }
            _ => Err(format!(
              "Incompatible arg type: {:?} and {:?}",
              left_type, right_type
            )),
          }
        }
        Token::RelationalOperator(op) => {
          let right = compile_recur(it, table)?;
          let left = compile_recur(it, table)?;
          // TODO: make a more complex switch case instead of using "to_compatible_type"
          let (left, right) = to_compatible_type(left, right)?;
          // - save types to print in case of error
          let (left_type, right_type) = (left.get_type(), right.get_type());
          match (left, right) {
            (Node::Bool(l), Node::Bool(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::Char(l), Node::Char(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::U8(l), Node::U8(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::U16(l), Node::U16(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::U32(l), Node::U32(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::U64(l), Node::U64(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::I8(l), Node::I8(r)) => Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone()))),
            (Node::I16(l), Node::I16(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::I32(l), Node::I32(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::I64(l), Node::I64(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::F32(l), Node::F32(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::F64(l), Node::F64(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::String(l), Node::String(r)) => {
              Ok(Node::Bool(get_boxed_relational_op(l, r, op.clone())))
            }
            (Node::Bool(l), Node::OptBool(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::Char(l), Node::OptChar(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U8(l), Node::OptU8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U16(l), Node::OptU16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U32(l), Node::OptU32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U64(l), Node::OptU64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I8(l), Node::OptI8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I16(l), Node::OptI16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I32(l), Node::OptI32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I64(l), Node::OptI64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::F32(l), Node::OptF32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::F64(l), Node::OptF64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::String(l), Node::OptString(r)) => Ok(Node::Bool(
              get_boxed_relational_op_opt_right(l, r, op.clone()),
            )),
            (Node::OptBool(l), Node::Bool(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptChar(l), Node::Char(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU8(l), Node::U8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU16(l), Node::U16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU32(l), Node::U32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU64(l), Node::U64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI8(l), Node::I8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI16(l), Node::I16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI32(l), Node::I32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI64(l), Node::I64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptF32(l), Node::F32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptF64(l), Node::F64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_left(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptString(l), Node::String(r)) => Ok(Node::Bool(
              get_boxed_relational_op_opt_left(l, r, op.clone()),
            )),
            (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::Bool(
              get_boxed_relational_op_opt_both(l, r, op.clone()),
            )),
            (Node::OptChar(l), Node::OptChar(r)) => Ok(Node::Bool(
              get_boxed_relational_op_opt_both(l, r, op.clone()),
            )),
            (Node::OptU8(l), Node::OptU8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU16(l), Node::OptU16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU32(l), Node::OptU32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU64(l), Node::OptU64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI8(l), Node::OptI8(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI16(l), Node::OptI16(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI32(l), Node::OptI32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptI64(l), Node::OptI64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptF32(l), Node::OptF32(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptF64(l), Node::OptF64(r)) => Ok(Node::Bool(get_boxed_relational_op_opt_both(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptString(l), Node::OptString(r)) => Ok(Node::Bool(
              get_boxed_relational_op_opt_both(l, r, op.clone()),
            )),
            _ => Err(format!(
              "Incompatible arg type: {:?} and {:?}",
              left_type, right_type
            )),
          }
        }
        Token::UnaryArithmeticOperator(op) => {
          let elem = compile_recur(it, table)?;
          match elem {
            Node::U8(f) => Ok(Node::I16(get_boxed_unary_arithm_op(
              move |row| f(row) as i16,
              op.clone(),
            ))),
            Node::U16(f) => Ok(Node::I32(get_boxed_unary_arithm_op(
              move |row| f(row) as i32,
              op.clone(),
            ))),
            Node::U32(f) => Ok(Node::I64(get_boxed_unary_arithm_op(
              move |row| f(row) as i64,
              op.clone(),
            ))),
            Node::U64(f) => Ok(Node::I64(get_boxed_unary_arithm_op(
              move |row| f(row) as i64,
              op.clone(),
            ))),
            Node::I8(f) => Ok(Node::I8(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I16(f) => Ok(Node::I16(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I32(f) => Ok(Node::I32(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::I64(f) => Ok(Node::I64(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::F32(f) => Ok(Node::F32(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::F64(f) => Ok(Node::F64(get_boxed_unary_arithm_op(f, op.clone()))),
            Node::OptU8(f) => Ok(Node::OptI16(get_boxed_unary_arithm_op_opt(
              move |row| f(row).map(|r| r as i16),
              op.clone(),
            ))),
            Node::OptU16(f) => Ok(Node::OptI32(get_boxed_unary_arithm_op_opt(
              move |row| f(row).map(|r| r as i32),
              op.clone(),
            ))),
            Node::OptU32(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(
              move |row| f(row).map(|r| r as i64),
              op.clone(),
            ))),
            Node::OptU64(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(
              move |row| f(row).map(|r| r as i64),
              op.clone(),
            ))),
            Node::OptI8(f) => Ok(Node::OptI8(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI16(f) => Ok(Node::OptI16(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI32(f) => Ok(Node::OptI32(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptI64(f) => Ok(Node::OptI64(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptF32(f) => Ok(Node::OptF32(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            Node::OptF64(f) => Ok(Node::OptF64(get_boxed_unary_arithm_op_opt(f, op.clone()))),
            _ => Err(format!(
              "No unary arithmetic operator for type {:?}",
              elem.get_type()
            )),
          }
        }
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
            (Node::U8(l), Node::OptU8(r)) => {
              Ok(Node::OptU8(get_boxed_arithm_op_opt_right(l, r, op.clone())))
            }
            (Node::U16(l), Node::OptU16(r)) => Ok(Node::OptU16(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U32(l), Node::OptU32(r)) => Ok(Node::OptU32(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::U64(l), Node::OptU64(r)) => Ok(Node::OptU64(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I8(l), Node::OptI8(r)) => {
              Ok(Node::OptI8(get_boxed_arithm_op_opt_right(l, r, op.clone())))
            }
            (Node::I16(l), Node::OptI16(r)) => Ok(Node::OptI16(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I32(l), Node::OptI32(r)) => Ok(Node::OptI32(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::I64(l), Node::OptI64(r)) => Ok(Node::OptI64(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::F32(l), Node::OptF32(r)) => Ok(Node::OptF32(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::F64(l), Node::OptF64(r)) => Ok(Node::OptF64(get_boxed_arithm_op_opt_right(
              l,
              r,
              op.clone(),
            ))),
            (Node::OptU8(l), Node::U8(r)) => {
              Ok(Node::OptU8(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU16(l), Node::U16(r)) => {
              Ok(Node::OptU16(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU32(l), Node::U32(r)) => {
              Ok(Node::OptU32(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU64(l), Node::U64(r)) => {
              Ok(Node::OptU64(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI8(l), Node::I8(r)) => {
              Ok(Node::OptI8(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI16(l), Node::I16(r)) => {
              Ok(Node::OptI16(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI32(l), Node::I32(r)) => {
              Ok(Node::OptI32(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptI64(l), Node::I64(r)) => {
              Ok(Node::OptI64(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptF32(l), Node::F32(r)) => {
              Ok(Node::OptF32(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptF64(l), Node::F64(r)) => {
              Ok(Node::OptF64(get_boxed_arithm_op_opt_left(l, r, op.clone())))
            }
            (Node::OptU8(l), Node::OptU8(r)) => {
              Ok(Node::OptU8(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU16(l), Node::OptU16(r)) => {
              Ok(Node::OptU16(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU32(l), Node::OptU32(r)) => {
              Ok(Node::OptU32(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptU64(l), Node::OptU64(r)) => {
              Ok(Node::OptU64(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI8(l), Node::OptI8(r)) => {
              Ok(Node::OptI8(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI16(l), Node::OptI16(r)) => {
              Ok(Node::OptI16(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI32(l), Node::OptI32(r)) => {
              Ok(Node::OptI32(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptI64(l), Node::OptI64(r)) => {
              Ok(Node::OptI64(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptF32(l), Node::OptF32(r)) => {
              Ok(Node::OptF32(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            (Node::OptF64(l), Node::OptF64(r)) => {
              Ok(Node::OptF64(get_boxed_arithm_op_opt_both(l, r, op.clone())))
            }
            _ => Err(format!(
              "Incompatible arg type: {:?} and {:?}",
              left_type, right_type
            )),
          }
        }
        Token::Branch(b) => {
          // Compile both branches
          let bfals = compile(b.bfals.clone(), table)?;
          let btrue = compile(b.btrue.clone(), table)?;
          // Ensures that both branches have compatible types
          let (mut btrue, mut bfals) = to_compatible_type(btrue, bfals)?;
          // If one is optional, ensure that the other is also optional
          if btrue.is_opt() {
            bfals = bfals.into_opt()?;
          } else if bfals.is_opt() {
            btrue = btrue.into_opt()?;
          }
          // Get the condition test
          let elem = compile_recur(it, table)?;
          // - save elem type if needed to print the error
          let elem_type = elem.get_type();
          // - save branches types to print the error (for debug purpose)
          let (left_type, right_type) = (btrue.get_type(), bfals.get_type());
          match elem {
            Node::Bool(f) => match (btrue, bfals) {
              (Node::Bool(l), Node::Bool(r)) => {
                Ok(Node::Bool(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::Char(l), Node::Char(r)) => {
                Ok(Node::Char(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::U8(l), Node::U8(r)) => {
                Ok(Node::U8(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::U16(l), Node::U16(r)) => {
                Ok(Node::U16(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::U32(l), Node::U32(r)) => {
                Ok(Node::U32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::U64(l), Node::U64(r)) => {
                Ok(Node::U64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::I8(l), Node::I8(r)) => {
                Ok(Node::I8(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::I16(l), Node::I16(r)) => {
                Ok(Node::I16(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::I32(l), Node::I32(r)) => {
                Ok(Node::I32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::I64(l), Node::I64(r)) => {
                Ok(Node::I64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::F32(l), Node::F32(r)) => {
                Ok(Node::F32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::F64(l), Node::F64(r)) => {
                Ok(Node::F64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::String(l), Node::String(r)) => {
                Ok(Node::String(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptBool(l), Node::OptBool(r)) => Ok(Node::OptBool(Box::new(move |row| {
                if f(row) { l(row) } else { r(row) }
              }))),
              (Node::OptChar(l), Node::OptChar(r)) => Ok(Node::OptChar(Box::new(move |row| {
                if f(row) { l(row) } else { r(row) }
              }))),
              (Node::OptU8(l), Node::OptU8(r)) => {
                Ok(Node::OptU8(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptU16(l), Node::OptU16(r)) => {
                Ok(Node::OptU16(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptU32(l), Node::OptU32(r)) => {
                Ok(Node::OptU32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptU64(l), Node::OptU64(r)) => {
                Ok(Node::OptU64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptI8(l), Node::OptI8(r)) => {
                Ok(Node::OptI8(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptI16(l), Node::OptI16(r)) => {
                Ok(Node::OptI16(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptI32(l), Node::OptI32(r)) => {
                Ok(Node::OptI32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptI64(l), Node::OptI64(r)) => {
                Ok(Node::OptI64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptF32(l), Node::OptF32(r)) => {
                Ok(Node::OptF32(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptF64(l), Node::OptF64(r)) => {
                Ok(Node::OptF64(Box::new(
                  move |row| if f(row) { l(row) } else { r(row) },
                )))
              }
              (Node::OptString(l), Node::OptString(r)) => {
                Ok(Node::OptString(Box::new(move |row| {
                  if f(row) { l(row) } else { r(row) }
                })))
              }
              // compatibility already tested before, but we let this in case we forget a case
              _ => Err(format!(
                "Incompatible arg type: {:?} and {:?}",
                left_type, right_type
              )),
            },
            _ => Err(format!(
              "Incompatible arg type. Expected: bool. Actual: {:?}.",
              elem_type
            )),
          }
        }
        _ => Err(String::from("Unsupported tokens!")),
      }
    }
  }
}

/// Basically sets the two input node to the same node type (except that one may be
/// of type Option while the other is not).
fn to_compatible_type<'a, C: Row + 'a>(
  left: Node<'a, C>,
  right: Node<'a, C>,
) -> Result<(Node<'a, C>, Node<'a, C>), String> {
  match (&left, &right) {
    // Stronger types
    (Node::F64(_), _) => Ok((left, right.into_f64()?)),
    (Node::OptF64(_), _) => Ok((left, right.into_f64()?)),
    (_, Node::F64(_)) => Ok((left.into_f64()?, right)),
    (_, Node::OptF64(_)) => Ok((left.into_f64()?, right)),
    (Node::F32(_), _) => Ok((left, right.into_f32()?)),
    (Node::OptF32(_), _) => Ok((left, right.into_f32()?)),
    (_, Node::F32(_)) => Ok((left.into_f32()?, right)),
    (_, Node::OptF32(_)) => Ok((left.into_f32()?, right)),
    (Node::I64(_), _) => Ok((left, right.into_i64()?)),
    (Node::OptI64(_), _) => Ok((left, right.into_i64()?)),
    (_, Node::I64(_)) => Ok((left.into_i64()?, right)),
    (_, Node::OptI64(_)) => Ok((left.into_i64()?, right)),
    // Unsigned integers
    //- u64
    (Node::U64(_), Node::U64(_)) => Ok((left, right)),
    (Node::U64(_), Node::U32(_)) => Ok((left, right.into_u64()?)),
    (Node::U64(_), Node::U16(_)) => Ok((left, right.into_u64()?)),
    (Node::U64(_), Node::U8(_)) => Ok((left, right.into_u64()?)),
    (Node::U64(_), Node::OptU64(_)) => Ok((left, right)),
    (Node::U64(_), Node::OptU32(_)) => Ok((left, right.into_u64()?)),
    (Node::U64(_), Node::OptU16(_)) => Ok((left, right.into_u64()?)),
    (Node::U64(_), Node::OptU8(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::U64(_)) => Ok((left, right)),
    (Node::OptU64(_), Node::U32(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::U16(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::U8(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::OptU64(_)) => Ok((left, right)),
    (Node::OptU64(_), Node::OptU32(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::OptU16(_)) => Ok((left, right.into_u64()?)),
    (Node::OptU64(_), Node::OptU8(_)) => Ok((left, right.into_u64()?)),
    // - u32
    (Node::U32(_), Node::U32(_)) => Ok((left, right)),
    (Node::U32(_), Node::U16(_)) => Ok((left, right.into_u32()?)),
    (Node::U32(_), Node::U8(_)) => Ok((left, right.into_u32()?)),
    (Node::U32(_), Node::OptU32(_)) => Ok((left, right)),
    (Node::U32(_), Node::OptU16(_)) => Ok((left, right.into_u32()?)),
    (Node::U32(_), Node::OptU8(_)) => Ok((left, right.into_u32()?)),
    (Node::OptU32(_), Node::U32(_)) => Ok((left, right.into_u32()?)),
    (Node::OptU32(_), Node::U16(_)) => Ok((left, right.into_u32()?)),
    (Node::OptU32(_), Node::U8(_)) => Ok((left, right.into_u32()?)),
    (Node::OptU32(_), Node::OptU32(_)) => Ok((left, right)),
    (Node::OptU32(_), Node::OptU16(_)) => Ok((left, right.into_u32()?)),
    (Node::OptU32(_), Node::OptU8(_)) => Ok((left, right.into_u32()?)),
    // - u16
    (Node::U16(_), Node::U16(_)) => Ok((left, right)),
    (Node::U16(_), Node::U8(_)) => Ok((left, right.into_u16()?)),
    (Node::U16(_), Node::OptU16(_)) => Ok((left, right)),
    (Node::U16(_), Node::OptU8(_)) => Ok((left, right.into_u16()?)),
    (Node::OptU16(_), Node::U16(_)) => Ok((left, right)),
    (Node::OptU16(_), Node::U8(_)) => Ok((left, right.into_u16()?)),
    (Node::OptU16(_), Node::OptU16(_)) => Ok((left, right)),
    (Node::OptU16(_), Node::OptU8(_)) => Ok((left, right.into_u16()?)),
    // - u8
    (Node::U8(_), Node::U8(_)) => Ok((left, right)),
    (Node::U8(_), Node::OptU8(_)) => Ok((left, right)),
    (Node::OptU8(_), Node::U8(_)) => Ok((left, right)),
    (Node::OptU8(_), Node::OptU8(_)) => Ok((left, right)),
    // Else unsigned vs signed
    // - u64
    (Node::U64(_), _) => Ok((left.into_i64()?, right.into_i64()?)),
    (Node::OptU64(_), _) => Ok((left.into_i64()?, right.into_i64()?)),
    (_, Node::U64(_)) => Ok((left.into_i64()?, right.into_i64()?)),
    (_, Node::OptU64(_)) => Ok((left.into_i64()?, right.into_i64()?)),
    // - u32
    (Node::U32(_), _) => Ok((left.into_i64()?, right.into_i64()?)),
    (Node::OptU32(_), _) => Ok((left.into_i64()?, right.into_i64()?)),
    (_, Node::U32(_)) => Ok((left.into_i64()?, right.into_i64()?)),
    (_, Node::OptU32(_)) => Ok((left.into_i64()?, right.into_i64()?)),
    // -u16
    (Node::U16(_), _) => Ok((left.into_i32()?, right.into_i32()?)),
    (Node::OptU16(_), _) => Ok((left.into_i32()?, right.into_i32()?)),
    (_, Node::U16(_)) => Ok((left.into_i32()?, right.into_i32()?)),
    (_, Node::OptU16(_)) => Ok((left.into_i32()?, right.into_i32()?)),
    // Signed integers (i64 already done)
    // - i32
    (Node::I32(_), _) => Ok((left, right.into_i32()?)),
    (Node::OptI32(_), _) => Ok((left, right.into_i32()?)),
    (_, Node::I32(_)) => Ok((left.into_i32()?, right)),
    (_, Node::OptI32(_)) => Ok((left.into_i32()?, right)),
    // - i16
    (Node::I16(_), _) => Ok((left, right.into_i16()?)),
    (Node::OptI16(_), _) => Ok((left, right.into_i16()?)),
    (_, Node::I16(_)) => Ok((left.into_i16()?, right)),
    (_, Node::OptI16(_)) => Ok((left.into_i16()?, right)),
    // -u8
    (Node::U8(_), _) => Ok((left.into_i16()?, right.into_i16()?)),
    (Node::OptU8(_), _) => Ok((left.into_i16()?, right.into_i16()?)),
    (_, Node::U8(_)) => Ok((left.into_i16()?, right.into_i16()?)),
    (_, Node::OptU8(_)) => Ok((left.into_i16()?, right.into_i16()?)),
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
    _ => Err(format!(
      "Incompatible types. Left: {:?}. Right: {:?}",
      left.get_type(),
      right.get_type()
    )),
  }
}
