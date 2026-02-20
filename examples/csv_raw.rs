//! Read a generic CSV line by line without loading data into a struct
//! and apply the expression on a streaming mode

// Faire un SELECT ... FROM csv_file WHERE
// sur fichier CSV en // ?

// https://docs.rs/csv/1.1.3/csv/cookbook/index.html

use std::error::Error;
use std::process;

use csv::StringRecord;
use structopt::StructOpt;

use expreval::compile_expression;
use expreval::compiled::Node;
use expreval::fieldtype::FieldType;
use expreval::literal::Literal;
use expreval::table::{Row, Table};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

const DATA: &str = "examples/data/hip_main.csv";

struct CsvFile {
  header: StringRecord,
}

impl Table for CsvFile {
  type RowType = DummyRow;
  fn col_index(&self, col_name: &str) -> Result<u16, String> {
    for (i, h) in self.header.iter().enumerate() {
      if col_name == h {
        return Ok(i as u16);
      }
    }
    Err(format!(
      "Colname {} not found in {:?}",
      col_name, self.header
    ))
  }
  fn datatype(&self, _col_index: u16) -> Result<FieldType, String> {
    Ok(FieldType::Opt(Box::new(FieldType::String)))
  }
}

struct DummyRow(StringRecord);

impl Row for DummyRow {
  fn field(&self, col_index: u16) -> Literal {
    Literal::Opt(
      self
        .0
        .get(col_index as usize)
        .map(|s| Literal::String(String::from(s)).into()),
    )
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
  fn field_f32(&self, _col_index: u16) -> f32 {
    unimplemented!()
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
  fn field_opt_str(&self, col_index: u16) -> Option<String> {
    self
      .0
      .get(col_index as usize)
      .map(|s| {
        if s.is_empty() {
          None
        } else {
          Some(String::from(s))
        }
      })
      .flatten()
  }
}

#[derive(StructOpt, Debug)]
#[structopt(
  name = "csv_raw",
  about = "Columns and row selection from unknown CSV files."
)]
pub struct Args {
  #[structopt(parse(from_os_str))]
  /// Input file path
  file: PathBuf,
  #[structopt(short, long)]
  filter: Option<String>,
  #[structopt(short, long)]
  col: Option<Vec<String>>,
}

fn example(args: Args) -> Result<(), Box<dyn Error>> {
  // Build the CSV reader and iterate over each record.
  let f = File::open(DATA)?;
  let reader = BufReader::new(f);
  let mut rdr = csv::Reader::from_reader(reader);
  let header = rdr.headers()?;
  let table = CsvFile {
    header: header.clone(),
  };
  let data = rdr.records();
  let node = compile_expression(
    args.filter.unwrap_or_else(|| String::from("true")).as_str(),
    &table,
  )?;
  // Get filter
  let filter = match node {
    Node::Bool(f) => {
      Ok(f)
      /*let mut table = read(table)?;
      let mut wtr = csv::Writer::from_writer(io::stdout());
      for r in table.0.drain(..).filter(move |row| f(row)) {
        wtr.serialize(r)?;
      }
      wtr.flush()?;
      Ok(())*/
    }
    _ => Err(String::from("Filter error. Expected: boolean expression!")),
  }?;
  // Get columns
  let col_nodes = args
    .col
    .unwrap_or_else(|| Default::default())
    .iter()
    .map(|col_exp| compile_expression(col_exp.as_str(), &table))
    .collect::<Result<Vec<Node<DummyRow>>, _>>()?;

  let mut new_header = StringRecord::from(table.header.iter().collect::<Vec<_>>());
  for (i, _) in col_nodes.iter().enumerate() {
    new_header.push_field(&format!("newcol_{}", (i + 1)));
  }
  print_record(new_header);
  for result in data {
    let mut row = DummyRow(result?);
    if filter(&row) {
      for cn in col_nodes.iter() {
        row.0.push_field(&new_col(cn, &row));
      }
      print_record(row.0);
    }
    // println!("{}", record);
  }
  println!();
  Ok(())
}

fn new_col(node: &Node<DummyRow>, row: &DummyRow) -> String {
  match node {
    Node::Bool(f) => format!("{}", f(row)),
    Node::Char(f) => format!("{}", f(row)),
    Node::U8(f) => format!("{}", f(row)),
    Node::U16(f) => format!("{}", f(row)),
    Node::U32(f) => format!("{}", f(row)),
    Node::U64(f) => format!("{}", f(row)),
    Node::I8(f) => format!("{}", f(row)),
    Node::I16(f) => format!("{}", f(row)),
    Node::I32(f) => format!("{}", f(row)),
    Node::I64(f) => format!("{}", f(row)),
    Node::F32(f) => format!("{}", f(row)),
    Node::F64(f) => format!("{}", f(row)),
    Node::String(f) => f(row),
    Node::OptBool(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptChar(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptU8(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptU16(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptU32(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptU64(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptI8(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptI16(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptI32(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptI64(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptF32(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptF64(f) => f(row)
      .map(|r| format!("{}", r))
      .unwrap_or_else(|| String::from("")),
    Node::OptString(f) => f(row).unwrap_or_else(|| String::from("")),
    Node::Array2xF64(_f) => todo!(),
    Node::OptArray2xF64(_f) => todo!(),
  }
}

fn print_record(record: StringRecord) {
  println!();
  let mut it = record.iter();
  print!("{}", it.next().unwrap_or(""));
  for field in it {
    print!(",{}", field);
  }
}

fn main() {
  // examples/data/hip_main.csv

  // cargo run --release --example csv_raw -- examples/data/hip_main.csv --filter '${Proxy} is not null'
  /*
  cargo run --release --example csv_raw -- examples/data/hip_main.csv \
    --filter '${Proxy} is not null' \
    --col '${HIP}' \
    --col '${Proxy}' \
    --col '${Vmag}' \
    --col '${VarFlag}' \
    --col '${r_Vmag}' \
    --col '${RAICRS}' \
    --col '${DEICRS}' \
    --col '${BTmag}' \
    --col '${e_BTmag}' \
    --col '${VTmag}' \
    --col '${e_VTmag}' \
    --col '${B-V}' \
    --col 'parse_opt_f32(${BTmag})-parse_opt_f32(${VTmag})'

  time ./csv_raw  examples/data/hip_main.csv

  time ./csv_raw  examples/data/hip_main.csv \
    --filter '${Proxy} is not null' \
    --col '${HIP}' \
    --col '${Proxy}' \
    --col '${Vmag}' \
    --col '${VarFlag}' \
    --col '${r_Vmag}' \
    --col '${RAICRS}' \
    --col '${DEICRS}' \
    --col '${BTmag}' \
    --col '${e_BTmag}' \
    --col '${VTmag}' \
    --col '${e_VTmag}' \
    --col '${B-V}' \
    --col 'parse_opt_f32(${BTmag})-parse_opt_f32(${VTmag})'

  time ./csv_raw  examples/data/hip_main.csv \
    --filter '${Proxy} is not null' \
    --col '${HIP}' \


  cargo run --release --example csv_raw -- examples/data/hip_main.csv \
    --col 'hpx(29,parse_f64(${RAICRS}),parse_f64(${DEICRS}))'

  */

  let args = Args::from_args();
  if let Err(err) = example(args) {
    println!("error running example: {}", err);
    process::exit(1);
  }
}
