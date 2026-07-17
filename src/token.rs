#![allow(dead_code)]
use crate::token_type::TokenType;
use std::fmt;

#[derive(Debug, Clone)]
pub enum Literal{
  Number(f64),
  String(String),
  Bool(bool),
  Nil
}
impl fmt::Display for Literal{
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result{
    match self{
      Self::Number(n) => write!(f, "{n}"),
      Self::String(s) => write!(f, "{s}"),
      Self::Bool(b) => write!(f, "{b}"),
      Self::Nil => write!(f, "Nil")
    }
  }
}


#[derive(Debug, Clone)]
pub struct Token{
  pub t_type: TokenType,
  pub lexeme: String,
  pub literal: Option<Literal>,
  pub line: usize,
  pub character: usize
}
impl Token{
  fn to_string(&self)->String{
    format!("{:?} {:?} {:?}", self.t_type, self.lexeme, self.literal)
  }
}