use expreval::{compile_expression, Token, multi_eval_expression, eval_expression};
use expreval::compiled::Node;
use nom::error::VerboseError;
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
