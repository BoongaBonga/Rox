#![allow(dead_code)]
use crate::token_type::*;
use crate::token::*;
use std::collections::HashMap;
use crate::Lox;
use std::str::FromStr;
use once_cell::sync::Lazy;

static KEYWORDS: Lazy<HashMap<&'static str, TokenType>> = Lazy::new(|| {
    HashMap::from([
        ("and", TokenType::AND),
        ("class", TokenType::CLASS),
        ("else", TokenType::ELSE),
        ("false", TokenType::FALSE),
        ("for", TokenType::FOR),
        ("fun", TokenType::FUN),
        ("if", TokenType::IF),
        ("nil", TokenType::NIL),
        ("or", TokenType::OR),
        ("print", TokenType::PRINT),
        ("return", TokenType::RETURN),
        ("super", TokenType::SUPER),
        ("this", TokenType::THIS),
        ("true", TokenType::TRUE),
        ("var", TokenType::VAR),
        ("while", TokenType::WHILE),
    ])
});

pub struct Scanner{
  source: String,
  pub tokens: Vec<Token>,
  start: usize,
  current: usize,
  line: usize,
  character: usize
}

impl Scanner{
  pub fn new(source: &str)->Self{
    Self { 
      source: String::from(source), 
      tokens: Vec::new(),
      start: 0,
      current: 0,
      line: 1,
      character: 1
    }
  }


  pub fn scan_tokens(mut self)-> Vec<Token>{
    while !self.is_at_end(){
      //we are at the beginning of the new lexeme
      self.start = self.current;
      self.scan_token();
    }

    //add end of file token
    self.tokens.push(
      Token { 
        t_type: TokenType::EOF, 
        lexeme: String::from(""), 
        literal: None, 
        line: self.line, 
        character: self.character
      }
    );
    self.tokens
  }

  fn is_at_end(&self)->bool{
    self.current >= self.source.len()
  }


  fn scan_token(&mut self){
    let c: char = self.advance();
    match c{
      '('=> self.add_token(TokenType::LEFT_PAREN, None),
      ')'=> self.add_token(TokenType::RIGHT_PAREN, None),
      '{'=> self.add_token(TokenType::LEFT_BRACE, None),
      '}'=> self.add_token(TokenType::RIGHT_BRACE, None),
      ','=> self.add_token(TokenType::COMMA, None),
      '.'=> self.add_token(TokenType::DOT, None),
      '-'=> {
        if self.is_at_end() {self.add_token(TokenType::MINUS, None);}
        let next = self.source[self.current..].chars().next().unwrap();
        match next {
          '=' => self.add_token(TokenType::MINUS_EQUALS, None),
          '-' => self.add_token(TokenType::MINUS_MINUS, None),
          _ => self.add_token(TokenType::MINUS, None)
        }
        self.current += next.len_utf8();
        self.character += 1;
      },
      '+'=> {
        if self.is_at_end() {self.add_token(TokenType::PLUS, None);}
        let next = self.source[self.current..].chars().next().unwrap();
        match next {
          '=' => self.add_token(TokenType::PLUS_EQUALS, None),
          '+' => self.add_token(TokenType::PLUS_PLUS, None),
          _ => {
            self.add_token(TokenType::PLUS, None);
            return;
          }
        }
        self.current += next.len_utf8();
        self.character += 1;
      },
      ';'=> self.add_token(TokenType::SEMICOLON, None),
      '*'=> self.add_token(TokenType::STAR, None), 
      '!'=> {
        let t = if self.match_c('='){TokenType::BANG_EQUAL}else{TokenType::BANG};
        self.add_token(t, None); 
      },
      '='=> {
        let t = if self.match_c('='){TokenType::EQUAL_EQUAL}else{TokenType::EQUAL};
        self.add_token(t, None); 
      },
      '<'=> {
        let t = if self.match_c('='){TokenType::LESS_EQUAL}else{TokenType::LESS};
        self.add_token(t, None); 
      },
      '>'=> {
        let t = if self.match_c('='){TokenType::GREATER_EQUAL}else{TokenType::GREATER};
        self.add_token(t, None); 
      },
      '/'=>{
        if self.match_c('/'){
          //comment till end of line
          while self.peek() != '\n' && !self.is_at_end(){self.advance();}
        }else if self.match_c('*') {
            //comment till end comment
            while self.peek() != '*' || self.peek_next() != '/' && !self.is_at_end(){
              if self.peek() == '\n'{self.line += 1}
              self.advance();
            }
            self.current += 2;
        }else{
          self.add_token(TokenType::SLASH, None);
        }
      },
      ' '=>(),
      '\r'=>(),
      '\t'=>(), //ignore whitespace
      '\n'=> self.line += 1,
      '"'=> self.string(),
      _ => {
        if c.is_ascii_digit(){
          self.number();
        }else if c.is_alphabetic(){
          self.identifier();
        }else{
          let _ = Lox::error(self.line, "Unexpected character".to_string());
        }
      },
    }
  }

  fn identifier(&mut self){
    while self.peek().is_alphanumeric() || self.peek() == '_'{self.advance();}

    let text: &str = &self.source[self.start..self.current];
    match KEYWORDS.get(text){
      Some(t) => self.add_token(t.clone(), None),
      None => self.add_token(TokenType::IDENTIFIER, None)
    }
  }

  fn number(&mut self){
    while self.peek().is_ascii_digit(){self.advance();}

    //look for a fractional part
    if self.peek() == '.' && self.peek_next().is_ascii_digit(){
      //consume the .
      self.advance();

      while self.peek().is_ascii_digit(){self.advance();}
    }

    self.add_token(TokenType::NUMBER, Some(Literal::Number(FromStr::from_str(&self.source[self.start..self.current]).unwrap())));
  }

  fn string(&mut self){
    //get the whole string
    while self.peek() != '"' && !self.is_at_end(){
      if self.peek() == '\n'{self.line += 1}
      self.advance();
    }

    //check edgecases and errors
    if self.is_at_end(){
      let _ = Lox::error(self.line, "Unterminated string".to_string());
      return;
    }

    //the closing "
    self.advance();

    //trim the surrounding quotes
    let value: String = String::from(&self.source[self.start+1..self.current-1]);
    self.add_token(TokenType::STRING, Some(Literal::String(value)));
  }

  fn match_c(&mut self, expected: char)->bool{
    if self.is_at_end() {return false};
    if self.source[self.current..].chars().next().unwrap() != expected {return false;}
    self.current += expected.len_utf8();
    self.character += 1;
    true
  }

  fn peek(&self)->char{
    if self.is_at_end(){return '\n';}
    self.source[self.current..].chars().next().unwrap()
  }
  fn peek_next(&self)->char{
    if self.current+1 >= self.source.len(){return '\0';}
    self.source[self.current+1..].chars().next().unwrap()
  }

  fn advance(&mut self) -> char {
    let c = self.source[self.current..].chars().next().unwrap();
    self.current += c.len_utf8();
    self.character += 1;
    c
  }

  fn add_token(&mut self, tokentype: TokenType, literal: Option<Literal>){
    let text: String = String::from(&self.source[self.start..self.current]);
    self.tokens.push(
      Token {
        t_type: tokentype, 
        lexeme: text, 
        literal, 
        line: self.line,
        character: self.character
      }
    );
  }
}