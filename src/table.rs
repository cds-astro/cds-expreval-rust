//! Contains parts specific to relational table
use std::fmt::Debug;

use nom::error::{VerboseError, convert_error};

use super::{Token, fieldtype::FieldType, literal::Literal, shunting_yard, var::Variable};

/// Minimal information needed, by the expression evaluator, on the columns of a table.
///
/// # Info
/// We may remove the `Row` associated type because we may have several representations of
/// the row for a same table (bytes, array of objects, ...).
/// We keep here o far to avoid an additional parameter in the 'compiled' methods.
///
pub trait Table {
  type RowType: Row;

  /// Returns the index of the first column having the given name.
  /// If no column is found, returns an error.
  fn col_index(&self, col_name: &str) -> Result<u16, String>;

  /// Returns the type of the field of given index.
  /// It the type is not suported by this library, an error is returned.
  fn datatype(&self, col_index: u16) -> Result<FieldType, String>;
}

/// Representation of a row, from the point-of-view of the expression evaluator.
/// # Info
/// We assume that a field is accessed only once its type is known.
/// Thus, calling a field with the wrong type may panic.
pub trait Row {
  fn field(&self, col_index: u16) -> Literal;
  fn field_bool(&self, col_index: u16) -> bool;
  fn field_char(&self, col_index: u16) -> char;
  fn field_u8(&self, col_index: u16) -> u8;
  fn field_u16(&self, col_index: u16) -> u16;
  fn field_u32(&self, col_index: u16) -> u32;
  fn field_u64(&self, col_index: u16) -> u64;
  fn field_i8(&self, col_index: u16) -> i8;
  fn field_i16(&self, col_index: u16) -> i16;
  fn field_i32(&self, col_index: u16) -> i32;
  fn field_i64(&self, col_index: u16) -> i64;
  fn field_f32(&self, col_index: u16) -> f32;
  fn field_f64(&self, col_index: u16) -> f64;
  fn field_str(&self, col_index: u16) -> String;
  fn field_opt_bool(&self, col_index: u16) -> Option<bool>;
  fn field_opt_char(&self, col_index: u16) -> Option<char>;
  fn field_opt_u8(&self, col_index: u16) -> Option<u8>;
  fn field_opt_u16(&self, col_index: u16) -> Option<u16>;
  fn field_opt_u32(&self, col_index: u16) -> Option<u32>;
  fn field_opt_u64(&self, col_index: u16) -> Option<u64>;
  fn field_opt_i8(&self, col_index: u16) -> Option<i8>;
  fn field_opt_i16(&self, col_index: u16) -> Option<i16>;
  fn field_opt_i32(&self, col_index: u16) -> Option<i32>;
  fn field_opt_i64(&self, col_index: u16) -> Option<i64>;
  fn field_opt_f32(&self, col_index: u16) -> Option<f32>;
  fn field_opt_f64(&self, col_index: u16) -> Option<f64>;
  fn field_opt_str(&self, col_index: u16) -> Option<String>;
}

#[derive(Debug)]
struct TokenAndFieldIndex {
  token_index: u16,
  field_index: u16,
}

impl TokenAndFieldIndex {
  fn new(token_index: u16, field_index: u16) -> Self {
    Self {
      token_index,
      field_index,
    }
  }
}

#[derive(Debug)]
pub struct TableExp<'a> {
  postfix_tokens: Vec<Token<'a>>,
  token_and_field_index: Vec<TokenAndFieldIndex>,
}

impl TableExp<'_> {
  pub fn eval<R: Row>(&mut self, row: &R) -> Result<Literal, String> {
    for TokenAndFieldIndex {
      token_index,
      field_index,
    } in self.token_and_field_index.iter()
    {
      if let Token::Literal(literal) = &mut self.postfix_tokens[*token_index as usize] {
        literal.replace(row.field(*field_index));
      } else {
        unreachable!()
      }
    }
    super::eval(&self.postfix_tokens)
  }
}

pub(crate) fn parse<'a, T: Table>(expression: &'a str, table: &T) -> Result<TableExp<'a>, String> {
  let tokens = match Token::lex_parse::<VerboseError<_>>(expression) {
    Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => Err(convert_error(expression, e)),
    Err(nom::Err::Incomplete(e)) => Err(format!("Missing data to be parsed: {:?}", e)),
    Ok((remaining, tokens)) => {
      if remaining.is_empty() {
        Ok(tokens)
      } else {
        Err(format!(
          "Expression: {}. Unparsed part: {}",
          expression, remaining
        ))
      }
    }
  }?;

  let mut postfix_tokens = shunting_yard(tokens)?;
  // Here add method to chek types, add casts if necessary, ... ??
  let mut token_and_field_index = Vec::new();
  for (token_index, token) in postfix_tokens.iter_mut().enumerate() {
    if let Token::Variable(var) = token {
      let field_index = match var {
        Variable::ColName(cname) => table.col_index(cname),
        Variable::ColIndex(cindex) => Ok(*cindex),
      }?;
      token_and_field_index.push(TokenAndFieldIndex::new(token_index as u16, field_index));
    }
  }
  // Replace Var by Default Literal of the good type (thus only the inside of the literal will need modifications)
  for tfi in token_and_field_index.iter() {
    let dt = table.datatype(tfi.field_index)?;
    postfix_tokens[tfi.token_index as usize] = Token::Literal(Literal::get_default(&dt));
  }
  Ok(TableExp {
    postfix_tokens,
    token_and_field_index,
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::compile_expression;
  use crate::compiled::Node;
  use crate::literal::Literal;
  use std::time::SystemTime;

  struct DummyTable {}

  impl Table for DummyTable {
    type RowType = [f32; 3];
    fn col_index(&self, col_name: &str) -> Result<u16, String> {
      Ok(match col_name {
        "Vmag" => 0,
        "Bmag" => 1,
        _ => unreachable!(),
      })
    }

    fn datatype(&self, _col_index: u16) -> Result<FieldType, String> {
      Ok(FieldType::F32)
    }
  }

  impl Row for [f32; 3] {
    fn field(&self, col_index: u16) -> Literal {
      Literal::F32(self[col_index as usize])
      /*match col_index {
          0 => self.0,
          1 => self.1,
          2 => self.2,
          _ => unreachable!(),
        }
      )*/
    }
    fn field_bool(&self, _col_index: u16) -> bool {
      unimplemented!()
    }
    fn field_char(&self, _col_index: u16) -> char {
      unimplemented!()
    }
    fn field_u8(&self, _col_index: u16) -> u8 {
      unimplemented!()
    }
    fn field_u16(&self, _col_index: u16) -> u16 {
      unimplemented!()
    }
    fn field_u32(&self, _col_index: u16) -> u32 {
      unimplemented!()
    }
    fn field_u64(&self, _col_index: u16) -> u64 {
      unimplemented!()
    }
    fn field_i8(&self, _col_index: u16) -> i8 {
      unimplemented!()
    }
    fn field_i16(&self, _col_index: u16) -> i16 {
      unimplemented!()
    }
    fn field_i32(&self, _col_index: u16) -> i32 {
      unimplemented!()
    }
    fn field_i64(&self, _col_index: u16) -> i64 {
      unimplemented!()
    }
    fn field_f32(&self, col_index: u16) -> f32 {
      self[col_index as usize]
      /*match col_index {
        0 => self.0,
        1 => self.1,
        2 => self.2,
        _ => unreachable!(),
      }*/
    }
    fn field_f64(&self, _col_index: u16) -> f64 {
      unimplemented!()
    }
    fn field_str(&self, _col_index: u16) -> String {
      unimplemented!()
    }
    fn field_opt_bool(&self, _col_index: u16) -> Option<bool> {
      unimplemented!()
    }
    fn field_opt_char(&self, _col_index: u16) -> Option<char> {
      unimplemented!()
    }
    fn field_opt_u8(&self, _col_index: u16) -> Option<u8> {
      unimplemented!()
    }
    fn field_opt_u16(&self, _col_index: u16) -> Option<u16> {
      unimplemented!()
    }
    fn field_opt_u32(&self, _col_index: u16) -> Option<u32> {
      unimplemented!()
    }
    fn field_opt_u64(&self, _col_index: u16) -> Option<u64> {
      unimplemented!()
    }
    fn field_opt_i8(&self, _col_index: u16) -> Option<i8> {
      unimplemented!()
    }
    fn field_opt_i16(&self, _col_index: u16) -> Option<i16> {
      unimplemented!()
    }
    fn field_opt_i32(&self, _col_index: u16) -> Option<i32> {
      unimplemented!()
    }
    fn field_opt_i64(&self, _col_index: u16) -> Option<i64> {
      unimplemented!()
    }
    fn field_opt_f32(&self, _col_index: u16) -> Option<f32> {
      unimplemented!()
    }
    fn field_opt_f64(&self, _col_index: u16) -> Option<f64> {
      unimplemented!()
    }
    fn field_opt_str(&self, _col_index: u16) -> Option<String> {
      unimplemented!()
    }
  }

  #[test]
  fn test_dummy() {
    let _s = "2*(${Bmag}-${Vmag}) + 1 / sqrt(-asin(3.5 * $2 - 0.5 * sin(sqrt(2))))";
    let s = "2*(${Bmag}-${Vmag}) + 1 / sqrt(1.0 + 3.5 * $2)";

    let now = SystemTime::now();
    let tokens = parse(s, &DummyTable {});
    println!("Parse in: {} mus", now.elapsed().unwrap().as_micros());

    let mut tabexp = tokens.unwrap();
    println!("Result: {:?}", tabexp);

    let now = SystemTime::now();
    let node = compile_expression(s, &DummyTable {}).unwrap();
    println!("Parse 2 in: {} mus", now.elapsed().unwrap().as_micros());

    let n = 1_000_000;
    // let rows: Vec<(f32, f32, f32)> = (0..n).map(|i| (0.1 * i as f32, 0.2 * i as f32, 0.3 * i as f32)).collect();
    let rows: Vec<[f32; 3]> = (0..n)
      .map(|i| [0.1 * i as f32, 0.2 * i as f32, 0.3 * i as f32])
      .collect();

    let now = SystemTime::now();
    let sum = rows
      .iter()
      .map(|row| {
        2.0_f64 * ((row[1] - row[0]) as f64) + 1.0_f64 / (1.0_f64 + 3.5_f64 * row[2] as f64).sqrt()
      })
      .sum::<f64>();
    println!(
      "Sum = {:?}; in: {} s",
      sum,
      now.elapsed().unwrap().as_secs_f32()
    );

    match node {
      Node::F64(f) => {
        let now = SystemTime::now();
        let sum = rows.iter().map(|row| f(row)).sum::<f64>();
        println!(
          "Sum = {:?}; in: {} s with compiled version!",
          sum,
          now.elapsed().unwrap().as_secs_f32()
        );
      }
      _ => todo!(),
    }

    // https://doc.rust-lang.org/stable/rust-by-example/error/iter_result.html
    let now = SystemTime::now();
    let sum = rows
      .iter()
      .map(|row| tabexp.eval(row))
      .filter_map(Result::ok)
      .map(|r| r.to_f64())
      .filter_map(Result::ok)
      .sum::<f64>();
    println!(
      "Sum = {:?}; in: {} s with interpreted version",
      sum,
      now.elapsed().unwrap().as_secs_f32()
    );

    let now = SystemTime::now();
    let sum = rows
      .iter()
      .map(|row| {
        let f0 = row.field(0).to_f32();
        let f1 = row.field(1).to_f32();
        let f2 = row.field(2).to_f64();
        match (f0, f1, f2) {
          (Ok(f0), Ok(f1), Ok(f2)) => {
            Ok(2.0_f64 * ((f1 - f0) as f64) + 1.0_f64 / (1.0_f64 + 3.5_f64 * f2).sqrt())
          }
          _ => Err(String::from("Unable to get types")),
        }
      })
      .filter_map(Result::ok)
      .sum::<f64>();
    println!(
      "Sum = {:?}; in: {} s",
      sum,
      now.elapsed().unwrap().as_secs_f32()
    );

    // cargo test test_dummy --release -- --nocapture
    // Parse in: 237 mus
    // Result: TableExp { postfix_tokens: [Literal(U64(2)), Literal(F32(0.0)), Literal(F32(0.0)), ArithmeticOperator(Sub), ArithmeticOperator(Mul), Literal(U64(1)), Literal(F64(1.0)), Literal(F64(3.5)), Literal(F32(0.0)), ArithmeticOperator(Mul), ArithmeticOperator(Add), Function(Sqrt), ArithmeticOperator(Div), ArithmeticOperator(Add)], token_and_field_index: [TokenAndFieldIndex { token_index: 1, field_index: 1 }, TokenAndFieldIndex { token_index: 2, field_index: 0 }, TokenAndFieldIndex { token_index: 8, field_index: 2 }] }
    // Parse 2 in: 234 mus
    // Sum = 9999999167798.836; in: 0.07698209 s
    // Sum = 9999999167798.836; in: 0.33245635 s with compiled version!
    // Sum = 9999999167798.836; in: 3.5907526 s with interpreted version
    // Sum = 9999999167798.836; in: 0.33600184 s
  }
}
