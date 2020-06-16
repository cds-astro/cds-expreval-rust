

use nom::error::{VerboseError, convert_error};

use std::fmt::Debug;
use std::time::SystemTime;

use super::var::Variable;
use super::literal::Literal;
use super::{Token, shunting_yard};
use super::fieldtype::FieldType;
use crate::compiled::{compile, Node};

pub trait Table {
  type RowType: 'static + Row;
  fn col_index(&self, col_name: &str) -> usize;
  fn datatype(&self, col_index: u16) -> FieldType;
  // fn row_iter() -> Iterator<Item=TableRow>;
}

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
  fn new(token_index: u16, field_index: u16) -> TokenAndFieldIndex {
    TokenAndFieldIndex {
      token_index: token_index as u16,
      field_index: field_index as u16,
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
    for TokenAndFieldIndex {token_index, field_index} in self.token_and_field_index.iter() {
      if let Token::Literal(literal) = &mut self.postfix_tokens[*token_index as usize] {
        literal.replace(row.field(*field_index));
      } else {
        unreachable!()
      }
    }
    super::eval(&self.postfix_tokens)
  }
}



pub fn parse<'a, T: Table>(expression: &'a str, table: &T) -> Result<TableExp<'a>, String>{
  //let now = SystemTime::now();
  let tokens = match Token::lex_parse::<VerboseError<_>>(expression) {
    Err(nom::Err::Error(e))
    | Err(nom::Err::Failure(e)) => Err(convert_error(expression, e)),
    Err(nom::Err::Incomplete(e)) => Err(String::from("Missing data to be parsed")),
    Ok((remaining, tokens)) => {
      if remaining.len() > 0 {
        Err(format!("Expression: {}. Unparsed part: {}", expression, remaining))
      } else {
        Ok(tokens)
      }
    },
  }?;
  //let t1 = now.elapsed().unwrap().as_micros();
  //let now = SystemTime::now();
  let mut postfix_tokens = shunting_yard(tokens)?;
  //let t2 = now.elapsed().unwrap().as_micros();
  // Here add method to chek types, add casts if necessary, ... ??
  //let now = SystemTime::now();
  let mut token_and_field_index = Vec::new();
  for (token_index, token) in postfix_tokens.iter_mut().enumerate() {
    // .filter(|(i, t)| if let &Token::Variable(_) = *t { true } else { false } ) {
    if let Token::Variable(var) = token {
      let field_index = match var {
        Variable::ColName(ref cname) => {
          let cindex = table.col_index(cname) as u16;
          // var.chg_to_colindex(cindex);
          cindex
        },
        Variable::ColIndex(ref cindex) => {
          *cindex
        }
      };
      token_and_field_index.push(TokenAndFieldIndex::new(token_index as u16, field_index));
      // println!("i: {}, token: {:?}", i, t);
    }
  }
  // Replace Var by Default Literal of the good type (thus only the inside of the literal will need modifications)
  for tfi in token_and_field_index.iter() {
    postfix_tokens[tfi.token_index as usize] = Token::Literal(
      Literal::get_default(&table.datatype(tfi.field_index))
    );
  }
  //let t3 = now.elapsed().unwrap().as_micros();
  //println!("t1: {}, t2: {}, t3: {}", t1, t2, t3);
  Ok(
    TableExp {
      postfix_tokens,
      token_and_field_index,
    }
  )
}

pub fn parse2<T: Table>(expression: &str, table: &T) -> Result<Node<T::RowType>, String> {
  let tokens = match Token::lex_parse::<VerboseError<_>>(expression) {
    Err(nom::Err::Error(e))
    | Err(nom::Err::Failure(e)) => Err(convert_error(expression, e)),
    Err(nom::Err::Incomplete(e)) => Err(String::from("Missing data to be parsed")),
    Ok((remaining, tokens)) => {
      if remaining.len() > 0 {
        Err(format!("Expression: {}. Unparsed part: {}", expression, remaining))
      } else {
        Ok(tokens)
      }
    },
  }?;
  //let t1 = now.elapsed().unwrap().as_micros();
  //let now = SystemTime::now();
  let mut postfix_tokens = shunting_yard(tokens)?;
  compile(postfix_tokens, table)
}


#[cfg(test)]
mod tests {
  use super::*;
  use crate::literal::Literal;
  use nom::error::{VerboseError, convert_error};
  use std::hint::unreachable_unchecked;
  use std::time::SystemTime;

  struct DummyTable {}
  
  impl Table for DummyTable {
    type RowType = (f32, f32, f32);
    fn col_index(&self, col_name: &str) -> usize {
      match col_name {
        "Vmag" => 0,
        "Bmag" => 1,
        _ => unreachable!(),
      }
    }

    fn datatype(&self, col_index: u16) -> FieldType {
      FieldType::F32
    }
  }

  impl Row for (f32, f32, f32) {
    fn field(&self, col_index: u16) -> Literal {
      Literal::F32(
        match col_index {
          0 => self.0,
          1 => self.1,
          2 => self.2,
          _ => unreachable!(),
        }
      )
    }
    fn field_bool(&self, col_index: u16) -> bool {
      unimplemented!()
    }
    fn field_char(&self, col_index: u16) -> char {
      unimplemented!()
    }
    fn field_u8(&self, col_index: u16) -> u8 {
      unimplemented!()
    }
    fn field_u16(&self, col_index: u16) -> u16 {
      unimplemented!()
    }
    fn field_u32(&self, col_index: u16) -> u32 {
      unimplemented!()
    }
    fn field_u64(&self, col_index: u16) -> u64 {
      unimplemented!()
    }
    fn field_i8(&self, col_index: u16) -> i8 {
      unimplemented!()
    }
    fn field_i16(&self, col_index: u16) -> i16 {
      unimplemented!()
    }
    fn field_i32(&self, col_index: u16) -> i32 {
      unimplemented!()
    }
    fn field_i64(&self, col_index: u16) -> i64 {
      unimplemented!()
    }
    fn field_f32(&self, col_index: u16) -> f32 {
      match col_index {
        0 => self.0,
        1 => self.1,
        2 => self.2,
        _ => unreachable!(),
      }
    }
    fn field_f64(&self, col_index: u16) -> f64 {
      unimplemented!()
    }
    fn field_str(&self, col_index: u16) -> String {
      unimplemented!()
    }
    fn field_opt_bool(&self, col_index: u16) -> Option<bool> {
      unimplemented!()
    }
    fn field_opt_char(&self, col_index: u16) -> Option<char> {
      unimplemented!()
    }
    fn field_opt_u8(&self, col_index: u16) -> Option<u8> {
      unimplemented!()
    }
    fn field_opt_u16(&self, col_index: u16) -> Option<u16> {
      unimplemented!()
    }
    fn field_opt_u32(&self, col_index: u16) -> Option<u32> {
      unimplemented!()
    }
    fn field_opt_u64(&self, col_index: u16) -> Option<u64> {
      unimplemented!()
    }
    fn field_opt_i8(&self, col_index: u16) -> Option<i8> {
      unimplemented!()
    }
    fn field_opt_i16(&self, col_index: u16) -> Option<i16> {
      unimplemented!()
    }
    fn field_opt_i32(&self, col_index: u16) -> Option<i32> {
      unimplemented!()
    }
    fn field_opt_i64(&self, col_index: u16) -> Option<i64> {
      unimplemented!()
    }
    fn field_opt_f32(&self, col_index: u16) -> Option<f32> {
      unimplemented!()
    }
    fn field_opt_f64(&self, col_index: u16) -> Option<f64> {
      unimplemented!()
    }
    fn field_opt_str(&self, col_index: u16) -> Option<String> {
      unimplemented!()
    }
  }

  #[test]
  fn test_dummy() {
    let s = "2*(${Bmag}-${Vmag}) + 1 / sqrt(-asin(3.5 * $2 - 0.5 * sin(sqrt(2))))";
    let s = "2*(${Bmag}-${Vmag}) + 1 / sqrt(1.0 + 3.5 * $2)";

    let now = SystemTime::now();
    let tokens = parse(s, &DummyTable{});
    println!("Parse in: {} mus", now.elapsed().unwrap().as_micros());

    let mut tabexp = tokens.unwrap();
    println!("Result: {:?}", tabexp);


    let now = SystemTime::now();
    let node = parse2(s, &DummyTable{}).unwrap();
    println!("Parse 2 in: {} mus", now.elapsed().unwrap().as_micros());
    
    let n = 10_000_000;
    let rows: Vec<(f32, f32, f32)> = (0..n).map(|i| (0.1 * i as f32, 0.2 * i as f32, 0.3 * i as f32)).collect();

    let now = SystemTime::now();
    let sum = rows.iter()
      .map(|row| (2.0_f64 * ((row.1 - row.0) as f64) + 1.0_f64 / (1.0_f64 + 3.5_f64 * row.2 as f64).sqrt()))
      .sum::<f64>();
    println!("Sum = {:?}; in: {} s", sum, now.elapsed().unwrap().as_secs_f32());

    match node {
      Node::F64(f) => {
        let now = SystemTime::now();
        let sum = rows.iter()
          .map(|row| f(row))
          .sum::<f64>();
        println!("Sum = {:?}; in: {} s with compiled version!", sum, now.elapsed().unwrap().as_secs_f32());
      },
      /*Node::OptF32(f) => {
        let now = SystemTime::now();
        let sum = rows.iter()
          .map(|row| f(row) as f64)
          .sum::<f64>();
        println!("Sum = {:?}; in: {} s", sum, now.elapsed().unwrap().as_secs_f32());
      }*/
      _ => todo!(),
    }
    
    // https://doc.rust-lang.org/stable/rust-by-example/error/iter_result.html
    let now = SystemTime::now();
    let sum = rows.iter()
      .map(|row| tabexp.eval(row))
      .filter_map(Result::ok)
      .map(|r| r.to_f64())
      .filter_map(Result::ok)
      .sum::<f64>();
      //.filter_map(Result::ok)
      //.map(|r| r.unwrap()) // safe because we filter map before
      //.sum::<f64>();
    println!("Sum = {:?}; in: {} s with interpreted version", sum, now.elapsed().unwrap().as_secs_f32());

    let now = SystemTime::now();
    let sum = rows.iter()
      .map(|row| {
        let f0 = row.field(0).to_f32();
        let f1 = row.field(1).to_f32();
        let f2 = row.field(2).to_f64();
        match (f0, f1, f2) {
          (Ok(f0), Ok(f1), Ok(f2)) => Ok((2.0_f64 * ((f1 - f0) as f64) + 1.0_f64 / (1.0_f64 + 3.5_f64 * f2).sqrt())),
          _ => Err(String::from("Unable to get types"))
        }

      })
      .filter_map(Result::ok)
      .sum::<f64>();
    println!("Sum = {:?}; in: {} s", sum, now.elapsed().unwrap().as_secs_f32());
    
    // println!("Node type: {:?}", node.get_type());
    
    

    // TEST EVAL PERF,
    // SUPPORT OPTION (i.e. NULL VALUES)

    // assert_eq!(shunting_yard(tokens), Ok(vec![Token::Literal(Literal::F64(-59.99999999999999))]));

    // 100x slower!! (destop)
    // Idea: stack = a single [u8] ?
    
    // New compiled version only 4 time slower (laptop)
    // 0.3 s for 1e7 rows
    // => 30 s for 1e9 rows
    // => 1.5s for 1e9 rows with 20 threads!!
  }
}

