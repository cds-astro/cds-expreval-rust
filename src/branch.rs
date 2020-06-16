use super::{Token, Operator, Stack};
use super::literal::Literal;

/// Represents the ternary operator, storing the 2 possible branches.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch<'a> {
  pub(crate) btrue: Vec<Token<'a>>,
  pub(crate) bfals: Vec<Token<'a>>,
}

impl<'a> Branch<'a> {

  pub(super) fn new(btrue: Vec<Token<'a>>, bfals: Vec<Token<'a>>) -> Branch<'a> {
    Branch { btrue, bfals }
  }

}

impl<'a> Operator<'a> for Branch<'a> {
  fn precedence(&self) -> u8 {
    13
  }

  fn is_left_associative(&self) -> bool {
    false
  }

  fn eval(&self, stack: &mut Vec<Literal>) -> Result<(), String> {
    const ERR: &str = "Eval(). Expected: 1 literal. Actual: empty stack";
    let literal = stack.pop().ok_or_else(|| String::from(ERR))?;
    if let Literal::Bool(b) = &literal {
      let res = super::eval(if *b { &self.btrue } else { &self.bfals })?;
      stack.push(res);
      Ok(())
    } else {
      Err(format!("Expected: literal bool. Actual: {:?}", &literal))
    }
  }

  fn try_eval_literal(&mut self, stack: &mut Vec<Token<'a>>) -> Result<bool, String> {
    if let Some(token) = stack.top() {
      if let Token::Literal(literal) = &token {
        if let Literal::Bool(b) = literal {
          stack.pop();
          stack.append(if *b { &mut self.btrue } else {  &mut self.bfals });
          Ok(true)
        } else {
          Err(format!("Expected: literal bool. Actual: {:?}", &literal))
        }
      } else {
        Ok(false)
      }
    } else {
      Err(String::from("Expected: 1 token. Actual: empty stack"))
    }
  }
}
