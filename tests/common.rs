
use expreval::literal::Literal;
use expreval::table::{Row, Table};
use expreval::fieldtype::FieldType;

pub struct TestRow(Vec<Literal>);

impl Row for TestRow {
  fn field(&self, col_index: u16) -> Literal {
    self.0[col_index as usize].clone()
  }
  fn field_bool(&self, col_index: u16) -> bool {
    match &self.0[col_index as usize] {
      Literal::Bool(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_char(&self, col_index: u16) -> char {
    match &self.0[col_index as usize] {
      Literal::Char(c) => *c,
      _ => unreachable!()
    }
  }
  fn field_u8(&self, col_index: u16) -> u8 {
    match &self.0[col_index as usize] {
      Literal::U8(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_u16(&self, col_index: u16) -> u16 {
    match &self.0[col_index as usize] {
      Literal::U16(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_u32(&self, col_index: u16) -> u32 {
    match &self.0[col_index as usize] {
      Literal::U32(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_u64(&self, col_index: u16) -> u64 {
    match &self.0[col_index as usize] {
      Literal::U64(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_i8(&self, col_index: u16) -> i8 {
    match &self.0[col_index as usize] {
      Literal::I8(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_i16(&self, col_index: u16) -> i16 {
    match &self.0[col_index as usize] {
      Literal::I16(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_i32(&self, col_index: u16) -> i32 {
    match &self.0[col_index as usize] {
      Literal::I32(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_i64(&self, col_index: u16) -> i64 {
    match &self.0[col_index as usize] {
      Literal::I64(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_f32(&self, col_index: u16) -> f32 {
    match &self.0[col_index as usize] {
      Literal::F32(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_f64(&self, col_index: u16) -> f64 {
    match &self.0[col_index as usize] {
      Literal::F64(b) => *b,
      _ => unreachable!()
    }
  }
  fn field_str(&self, col_index: u16) -> String {
    match &self.0[col_index as usize] {
      Literal::String(b) => b.clone(),
      _ => unreachable!()
    }
  }
  fn field_opt_bool(&self, col_index: u16) -> Option<bool> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::Bool(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_char(&self, col_index: u16) -> Option<char> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::Char(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_u8(&self, col_index: u16) -> Option<u8> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::U8(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_u16(&self, col_index: u16) -> Option<u16> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::U16(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_u32(&self, col_index: u16) -> Option<u32> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::U32(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_u64(&self, col_index: u16) -> Option<u64> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::U64(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_i8(&self, col_index: u16) -> Option<i8> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::I8(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_i16(&self, col_index: u16) -> Option<i16> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::I16(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_i32(&self, col_index: u16) -> Option<i32> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::I32(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_i64(&self, col_index: u16) -> Option<i64> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::I64(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_f32(&self, col_index: u16) -> Option<f32> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::F32(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_f64(&self, col_index: u16) -> Option<f64> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          &Literal::F64(b) => Some(b),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
  fn field_opt_str(&self, col_index: u16) -> Option<String> {
    match &self.0[col_index as usize] {
      Literal::Opt(Some(b)) => {
        match b.as_ref() {
          Literal::String(b) => Some(b.clone()),
          _ => unreachable!()
        }
      },
      Literal::Opt(None) => None,
      _ => unreachable!()
    }
  }
}

pub struct TestTable {
  names: Vec<String>,
  types: Vec<FieldType>,
  pub rows: Vec<TestRow>,
}

impl TestTable {
  pub fn single(names: Vec<String>, row: Vec<Literal>) -> Self {
    assert_eq!(names.len(), row.len());
    TestTable {
      names,
      types: row.iter().map(|l| l.get_type()).collect(),
      rows: vec![TestRow(row)]
    }
  }

  // Get types from first row, then only store the second
  pub fn singe_with_types(names: Vec<String>, row_4_type: Vec<Literal>, row: Vec<Literal>) -> Self {
    assert_eq!(names.len(), row.len());
    TestTable {
      names,
      types: row_4_type.iter().map(|l| l.get_type()).collect(),
      rows: vec![TestRow(row)]
    }
  }
}

impl Table for TestTable {
  type RowType = TestRow;

  fn col_index(&self, col_name: &str) -> usize {
    self.names.binary_search(&String::from(col_name)).unwrap()
  }

  fn datatype(&self, col_index: u16) -> FieldType {
    self.types[col_index as usize].clone()
  }
}

// impl Table, Row
// fill
// compare expression with compiled expressions!!