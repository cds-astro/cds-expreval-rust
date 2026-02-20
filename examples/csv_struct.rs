//! Load a CSV of well known type into a vec of struct using serde
//! and then apply expression on each line.

use std::error::Error;
use std::vec::Vec;
use std::{fs, io};

use csv::Reader;
use serde::{Deserialize, Serialize};
use structopt::StructOpt;

use expreval::compile_expression;
use expreval::compiled::Node;
use expreval::fieldtype::FieldType;
use expreval::literal::Literal;
use expreval::table::{Row, Table};

const DATA: &str = "examples/data/hip_main.csv";

struct HipTable(Vec<HipRow>);

// Make a procedural marcro
#[derive(Debug, Serialize, Deserialize)]
struct HipRow {
  #[serde(rename = "HIP")]
  hip: u32,
  #[serde(rename = "Proxy")]
  proxy: Option<char>,
  #[serde(rename = "Vmag")]
  vmag: Option<f32>,
  #[serde(rename = "VarFlag")]
  var_flg: Option<u8>,
  #[serde(rename = "r_Vmag")]
  r_vmag: char,
  #[serde(rename = "RAICRS")]
  ra: f64,
  #[serde(rename = "DEICRS")]
  dec: f64,
  #[serde(rename = "BTmag")]
  btmag: Option<f32>,
  #[serde(rename = "e_BTmag")]
  e_btmag: Option<f32>,
  #[serde(rename = "VTmag")]
  vtmag: Option<f32>,
  #[serde(rename = "e_VTmag")]
  e_vtmag: Option<f32>,
  #[serde(rename = "B-V")]
  b_v: Option<f32>,
}

impl Row for HipRow {
  fn field(&self, col_index: u16) -> Literal {
    match col_index {
      0 => Literal::U32(self.hip),
      1 => Literal::Opt(self.proxy.map(|v| Literal::Char(v).into())),
      2 => Literal::Opt(self.vmag.map(|v| Literal::F32(v).into())),
      3 => Literal::Opt(self.var_flg.map(|v| Literal::U8(v).into())),
      4 => Literal::Char(self.r_vmag),
      5 => Literal::F64(self.ra),
      6 => Literal::F64(self.dec),
      7 => Literal::Opt(self.btmag.map(|v| Literal::F32(v).into())),
      8 => Literal::Opt(self.e_btmag.map(|v| Literal::F32(v).into())),
      9 => Literal::Opt(self.vtmag.map(|v| Literal::F32(v).into())),
      10 => Literal::Opt(self.e_vtmag.map(|v| Literal::F32(v).into())),
      11 => Literal::Opt(self.b_v.map(|v| Literal::F32(v).into())),
      _ => panic!("Out of bound index: {}!", col_index),
    }
  }

  fn field_bool(&self, _col_index: u16) -> bool {
    unimplemented!()
  }
  fn field_char(&self, col_index: u16) -> char {
    match col_index {
      4 => self.r_vmag,
      _ => panic!("Out of bound index: {}!", col_index),
    }
  }
  fn field_u8(&self, _col_index: u16) -> u8 {
    unimplemented!()
  }
  fn field_u16(&self, _col_index: u16) -> u16 {
    unimplemented!()
  }
  fn field_u32(&self, col_index: u16) -> u32 {
    match col_index {
      0 => self.hip,
      _ => panic!("Out of bound index: {}!", col_index),
    }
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
  fn field_f32(&self, _col_index: u16) -> f32 {
    unimplemented!()
  }
  fn field_f64(&self, col_index: u16) -> f64 {
    match col_index {
      5 => self.ra,
      6 => self.dec,
      _ => panic!("Out of bound index: {}!", col_index),
    }
  }
  fn field_str(&self, _col_index: u16) -> String {
    unimplemented!()
  }
  fn field_opt_bool(&self, _col_index: u16) -> Option<bool> {
    unimplemented!()
  }
  fn field_opt_char(&self, col_index: u16) -> Option<char> {
    match col_index {
      1 => self.proxy,
      _ => panic!("Out of bound index: {}!", col_index),
    }
  }
  fn field_opt_u8(&self, col_index: u16) -> Option<u8> {
    match col_index {
      3 => self.var_flg,
      _ => panic!("Out of bound index: {}!", col_index),
    }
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
  fn field_opt_f32(&self, col_index: u16) -> Option<f32> {
    match col_index {
      2 => self.vmag,
      7 => self.btmag,
      8 => self.e_btmag,
      9 => self.vtmag,
      10 => self.e_vtmag,
      11 => self.b_v,
      _ => panic!("Out of bound index: {}!", col_index),
    }
  }
  fn field_opt_f64(&self, _col_index: u16) -> Option<f64> {
    unimplemented!()
  }
  fn field_opt_str(&self, _col_index: u16) -> Option<String> {
    unimplemented!()
  }
}

impl Table for HipTable {
  type RowType = HipRow;

  fn col_index(&self, col_name: &str) -> Result<u16, String> {
    Ok(match col_name {
      "HIP" => 0,
      "Proxy" => 1,
      "Vmag" => 2,
      "VarFlag" => 3,
      "r_Vmag" => 4,
      "RAICRS" => 5,
      "DEICRS" => 6,
      "BTmag" => 7,
      "e_BTmag" => 8,
      "VTmag" => 9,
      "e_VTmag" => 10,
      "B-V" => 11,
      _ => panic!("Unknown colname: {}", col_name),
    })
  }

  fn datatype(&self, col_index: u16) -> Result<FieldType, String> {
    Ok(match col_index {
      0 => FieldType::U32,
      1 => FieldType::Opt(Box::new(FieldType::Char)),
      2 => FieldType::Opt(Box::new(FieldType::F32)),
      3 => FieldType::Opt(Box::new(FieldType::U8)),
      4 => FieldType::Char,
      5 => FieldType::F64,
      6 => FieldType::F64,
      7 => FieldType::Opt(Box::new(FieldType::F32)),
      8 => FieldType::Opt(Box::new(FieldType::F32)),
      9 => FieldType::Opt(Box::new(FieldType::F32)),
      10 => FieldType::Opt(Box::new(FieldType::F32)),
      11 => FieldType::Opt(Box::new(FieldType::F32)),
      _ => panic!("Out of bound index: {}!", col_index),
    })
  }
}

fn read(mut table: HipTable) -> Result<HipTable, Box<dyn Error>> {
  let data = fs::read_to_string(DATA)?;
  let mut rdr = Reader::from_reader(data.as_bytes());
  for result in rdr.deserialize() {
    let row: HipRow = result?;
    table.0.push(row);
  }
  Ok(table)
}

#[derive(StructOpt, Debug)]
#[structopt(
  name = "csv_struct",
  about = "Additional columns or row selection from a well known CSV file."
)]
pub struct Args {
  #[structopt(subcommand)]
  mode: Mode,
}

#[derive(StructOpt, Debug)]
#[structopt(name = "mode", about = "Expression mode")]
pub enum Mode {
  #[structopt(name = "filter")]
  Filter { exp: String },
  #[structopt(name = "newcol")]
  NewCol { exp: String },
}

fn main() -> Result<(), Box<dyn Error>> {
  // cargo run --example csv_struct
  // cargo run --release --example csv_struct
  // cargo run --release --example csv_struct -- filter '${Proxy} is not null'
  // ./target/release/examples/csv_struct filter '${Proxy} is not null'
  // time ./target/release/examples/csv_struct filter '${Proxy} is null' > toto.csv
  // time ./target/release/examples/csv_struct newcol '${BTmag}-${VTmag}' > toto.csv
  // ./target/release/examples/csv_struct newcol '${Proxy} is null ? ${BTmag}-${VTmag} : ${VTmag}-${BTmag}'

  let args = Args::from_args();
  match args.mode {
    Mode::Filter { exp } => {
      let table = HipTable(Default::default());
      let node = compile_expression(exp.as_str(), &table)?;
      match node {
        Node::Bool(f) => {
          let mut table = read(table)?;
          let mut wtr = csv::Writer::from_writer(io::stdout());
          for r in table.0.drain(..).filter(move |row| f(row)) {
            wtr.serialize(r)?;
          }
          wtr.flush()?;
          Ok(())
        }
        _ => Err(String::from("Filter error. Expected: boolean expression!")),
      }?;
    }
    Mode::NewCol { exp } => {
      let table = HipTable(Default::default());
      let node = compile_expression(exp.as_str(), &table)?;
      match node {
        Node::OptF32(f) => {
          #[derive(Debug, Serialize, Deserialize)]
          struct WithAddedCol {
            //#[serde(flatten)]
            org: HipRow,
            #[serde(rename = "newcol")]
            add: Option<f32>,
          }

          let mut table = read(table)?;
          // let mut wtr = csv::Writer::from_writer(io::stdout());
          let mut wtr = csv::WriterBuilder::new()
            .has_headers(false)
            .from_writer(io::stdout());
          for r in table.0.drain(..) {
            let res: Option<f32> = f(&r);
            wtr.serialize(&WithAddedCol { org: r, add: res })?;
          }
          wtr.flush()?;
          Ok(())
        }
        _ => Err(String::from(
          "New col error. Expected: OptionF32 expression!",
        )),
      }?;
    }
  }
  Ok(())
}
