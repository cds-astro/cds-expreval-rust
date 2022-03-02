use expreval::{compile_expression, multi_eval_expression, eval_expression};
use expreval::compiled::Node;
use expreval::literal::Literal;

mod common;

#[test]
fn test_bitshift() {
  use common::*;
  let table = TestTable::single(
    vec!["A", "B"].iter().map(|s| s.to_string()).collect(),
    vec![Literal::U32(12), Literal::U32(5)]
  );
  let expr1 = "(12 << 2) | 5";
  let expr2 = "(${A} << 2) | ${B}";
  let expr3 = "(A << 2) | B";
  // Compiled result
  let res1 = (12_u32 << 2) | 5_u32;
  // Eval expr1
  // parse_expression
  println!("{:?}", eval_expression(expr1));
  let res2 = match eval_expression(expr1).unwrap() {
    Literal::U32(v) => v,
    _ => unreachable!(),
  };
  // Simple eval expr2
  let res3 = match multi_eval_expression(expr2, &table).unwrap()
    .eval(&table.rows[0]).unwrap() {
    Literal::U32(v) => v,
    _ => unreachable!(),
  };
  // Compiled expr3
  let node = compile_expression(expr3, &table).unwrap();
  let res4 = match node {
    Node::U32(f) => f(&table.rows[0]),
    _ => unreachable!(),
  };
  //
  assert_eq!(res1, res2);
  assert_eq!(res1, res3);
  assert_eq!(res1, res4);
}


#[test]
fn test_fmt_f32() {
  use common::*;
  let val: f32 = 0.00123456789;
  let table = TestTable::singe_with_types(
    vec!["A", "B"].iter().map(|s| s.to_string()).collect(),
    vec![Literal::F32(val), Literal::Opt(Some(Box::new(Literal::F32(val))))],
    vec![Literal::F32(val), Literal::Opt(None)]
  );
  let expr1 = "fmt(\"%+10.4e\", 0.00123456789)";
  let expr2 = "fmt(\"%+10.4e\", ${A})";
  let expr3 = "fmt(\"%+10.4e\", A)";
  // Compiled result
  let res1 = format!("{:+10.4e}", val);
  // Eval expr1
  // parse_expression
  println!("{:?}", eval_expression(expr1));
  let res2 = match eval_expression(expr1).unwrap() {
    Literal::String(v) => v,
    _ => unreachable!(),
  };
  // Simple eval expr2
  let res3 = match multi_eval_expression(expr2, &table).unwrap()
    .eval(&table.rows[0]).unwrap() {
    Literal::String(v) => v,
    _ => unreachable!(),
  };
  // Compiled expr3
  let node = compile_expression(expr3, &table).unwrap();
  let res4 = match node {
    Node::String(f) => f(&table.rows[0]),
    _ => unreachable!(),
  };
  //
  assert_eq!(res1, res2);
  assert_eq!(res1, res3);
  assert_eq!(res1, res4);

  let expr1 = "fmtOpt(\"%+10.4e\", \"TROP_NAZE\", null)";
  let expr2 = "fmtOpt(\"%+10.4e\", \"TROP_NAZE\", ${B})";
  let expr3 = "fmtOpt(\"%+10.4e\", \"TROP_NAZE\", ${B})";
  // Compiled result
  let res1 = "TROP_NAZE";
  // Eval expr1
  // parse_expression
  println!("{:?}", eval_expression(expr1));
  let res2 = match eval_expression(expr1).unwrap() {
    Literal::String(v) => v,
    _ => unreachable!(),
  };
  // Simple eval expr2
  let res3 = match multi_eval_expression(expr2, &table).unwrap()
    .eval(&table.rows[0]).unwrap() {
    Literal::String(v) => v,
    _ => unreachable!(),
  };
  // Compiled expr3
  let node = compile_expression(expr3, &table).unwrap();
  let res4 = match node {
    Node::String(f) => f(&table.rows[0]),
    _ => unreachable!(),
  };
  //
  assert_eq!(res1, res2);
  assert_eq!(res1, res3);
  assert_eq!(res1, res4);
}

#[test]
fn test_time_funcs() {
  use common::*;
  let val_j2000_in_jd: f64 = 2451545.0;
  let table = TestTable::singe_with_types(
    vec!["A", "B"].iter().map(|s| s.to_string()).collect(),
    vec![Literal::F64(val_j2000_in_jd), Literal::Opt(Some(Box::new(Literal::F64(val_j2000_in_jd))))],
    vec![Literal::F64(val_j2000_in_jd), Literal::Opt(None)]
  );
  let expr1 = "mjd2julian_epoch(jd2mjd(2451545.0))";
  let expr2 = "mjd2julian_epoch(jd2mjd(${A}))";
  let expr3 = "mjd2julian_epoch(jd2mjd(A))";
  // Compiled result
  let res1 = 2000.0_f64;
  // Eval expr1
  // parse_expression
  println!("{:?}", eval_expression(expr1));
  let res2 = match eval_expression(expr1).unwrap() {
    Literal::F64(v) => v,
    _ => unreachable!(),
  };
  // Simple eval expr2
  let res3 = match multi_eval_expression(expr2, &table).unwrap()
    .eval(&table.rows[0]).unwrap() {
    Literal::F64(v) => v,
    _ => unreachable!(),
  };
  // Compiled expr3
  let node = compile_expression(expr3, &table).unwrap();
  let res4 = match node {
    Node::F64(f) => f(&table.rows[0]),
    _ => unreachable!(),
  };
  //
  assert_eq!(res1, res2);
  assert_eq!(res1, res3);
  assert_eq!(res1, res4);

  let expr2 = "mjd2julian_epoch(jd2mjd(${B}))";
  let expr3 = "mjd2julian_epoch(jd2mjd(B))";
  // Simple eval expr2
  match multi_eval_expression(expr2, &table).unwrap()
    .eval(&table.rows[0]).unwrap() {
    Literal::Opt(None) => (),
    _ => unreachable!(),
  };
  // Compiled expr3
  let node = compile_expression(expr3, &table).unwrap();
  let res4 = match node {
    Node::OptF64(f) => f(&table.rows[0]),
    _ => unreachable!(),
  };
  assert!(res4.is_none());
}
