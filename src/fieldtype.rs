//! Define possible field types, used e.g. in cast operations.

#[derive(Debug, PartialEq, Clone)]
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
  Array{ len: usize, atype: Box<FieldType>},
}
