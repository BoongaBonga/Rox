#![allow(dead_code)]
use crate::{ast::{expressions::*, statements::*}, token::*, token_type::*};
use std::mem::discriminant;
use std::rc::Rc;
use crate::Lox;


#[derive(Debug)]
pub struct ParseError {
  pub message: String,
  pub token: Token,
}

pub struct Parser{
  tokens: Vec<Token>,
  current: usize
}

impl Parser{
  pub fn new(tokens: Vec<Token>)->Self{
    Parser { tokens, current: 0 }
  }

  //kick it off!
  pub fn parse(&mut self)->Option<Vec<StmtRef>>{
    let mut statements: Vec<StmtRef> = Vec::new();
    //keep parsing until we reach the end of the token stream
    while !self.is_at_end(){
      match self.declaration(){
        Ok(statement) => statements.push(statement),
        Err(_) => self.synchronise() //TODO: decide if error needs to be propagated or smth
      };
    }
    Some(statements)
  }

  //---------------- cascading parsing methods ------------------

  //expression simply expands to an equality
  fn expression(&mut self) -> Result<ExprRef, ParseError> {
    self.assignment()
  }

  //assignment expands to or
  fn assignment(&mut self) -> Result<ExprRef, ParseError> {
    let expr = self.or()?;

    if self.match_token(&[TokenType::EQUAL, TokenType::PLUS_EQUALS, TokenType::MINUS_EQUALS]){
      let equals = self.previous().clone();
      let value = self.assignment()?;

      match expr.as_ref(){
        Expr::Variable(var_expr) => {
          let name = var_expr.name.clone();
          return Ok(Rc::new(Expr::Assign(AssignExpr { name, value })))
        },
        //a get expression expands to a set expression if there is an '=' at the end
        Expr::Get(get) => {
          return Ok(Rc::new(Expr::Set(SetExpr { object: get.object.clone(), name: get.name.clone(), value })))
        }
        _ => return Err(ParseError { message: "Invalid assignment target.".to_string(), token: equals })
      }
    }

    //plus plus, min, min
    

    Ok(expr)
  }

  fn or(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr = self.and()?;

    while self.match_token(&[TokenType::OR]){
      let operator = self.previous().clone();
      let right = self.and()?;
      expr = Rc::new(Expr::Logical(LogicalExpr { left: expr, operator, right: right }));
    }

    Ok(expr)
  }

  fn and(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr = self.equality()?;

    while self.match_token(&[TokenType::AND]){
      let operator = self.previous().clone();
      let right = self.equality()?;
      expr = Rc::new(Expr::Logical(LogicalExpr { left: expr, operator, right }))
    }

    Ok(expr)
  }

  //declaration expands to a stmt or a variable (for now...)
  fn declaration(&mut self) -> Result<StmtRef, ParseError> {
    if self.match_token(&[TokenType::CLASS]){ return self.class_declaration(); }
    if self.match_token(&[TokenType::FUN]){ return self.function("function"); }
    if self.match_token(&[TokenType::VAR]){ return self.var_declaration(); }
    self.statement()
  }

  fn class_declaration(&mut self) -> Result<StmtRef, ParseError> {
    let name = self.consume(&TokenType::IDENTIFIER, "Expected class name.".to_string())?.clone();

    let mut superclass = None;
    if self.match_token(&[TokenType::LESS]) {
      self.consume(&TokenType::IDENTIFIER, String::from("Expect superclass name."))?;
      superclass = Some(Rc::new(Expr::Variable(VariableExpr { name: self.previous().clone() })));
    }

    self.consume(&TokenType::LEFT_BRACE, "Expect '{' before class body.".to_string())?;

    let mut methods = Vec::new();
    while !self.check(&TokenType::RIGHT_BRACE) && !self.is_at_end() {
      let fun= self.function("method")?;
      methods.push(fun);
    }

    self.consume(&TokenType::RIGHT_BRACE, "Expect '}' after class body.".to_string())?;

    Ok(Rc::new(Stmt::Class(ClassStmt { name, superclass, methods })))
  }

  //statement expands to expression or a print statement
  fn statement(&mut self) -> Result<StmtRef, ParseError> {
    if self.match_token(&[TokenType::FOR]){
      return self.for_statement();
    }
    if self.match_token(&[TokenType::IF]){
      return self.if_statement();
    }
    if self.match_token(&[TokenType::PRINT]){
      return self.print_statement();
    }
    if self.match_token(&[TokenType::RETURN]){
      return self.return_statement();
    }
    if self.match_token(&[TokenType::WHILE]){
      return self.while_statement();
    }
    if self.match_token(&[TokenType::LEFT_BRACE]){
      return Ok(Rc::new(Stmt::Block(BlockStmt { statements: self.block()? })))
    }

    self.expression_statement()
  }

  fn for_statement(&mut self) -> Result<StmtRef, ParseError> {
    self.consume(&TokenType::LEFT_PAREN, "Expect '(' after 'for'.".to_string())?;

    let initialiser: Option<StmtRef>;
    if self.match_token(&[TokenType::SEMICOLON]){
      initialiser = None;
    } else if self.match_token(&[TokenType::VAR]){
      initialiser = Some(self.var_declaration()?);
    }else {
      initialiser = Some(self.expression_statement()?);
    }

    let mut condition: Option<ExprRef> = None;
    if !self.match_token(&[TokenType::SEMICOLON]){
      condition = Some(self.expression()?);
    }
    self.consume(&TokenType::SEMICOLON, "Expect ';' after loop condition.".to_string())?;

    let mut increment: Option<ExprRef> = None;
    if !self.check(&TokenType::RIGHT_PAREN){
      increment = Some(self.expression()?);
    }
    self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after for clauses.".to_string())?;

    let mut body = self.statement()?;

    if increment.is_some(){
      body = Rc::new(Stmt::Block(BlockStmt { 
        statements: vec![
          body,
          Rc::new(Stmt::Expression(ExpressionStmt { 
            expression: increment.unwrap()
          }))
        ]
       }))
    }

    if condition.is_none(){condition = Some(Rc::new(Expr::Literal(LiteralExpr { value: Literal::Bool(true) })))}
    body = Rc::new(Stmt::While(WhileStmt { condition: condition.unwrap(), body }));

    if initialiser.is_some(){
      body = Rc::new(Stmt::Block(BlockStmt { statements: vec![initialiser.unwrap(), body] }));
    }

    Ok(body)
  }

  fn if_statement(&mut self) -> Result<StmtRef, ParseError> {
    self.consume(&TokenType::LEFT_PAREN, "Expect '(' after 'if'.".to_string())?;
    let condition = self.expression()?;
    self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after if condition.".to_string())?;

    let then_branch = self.statement()?;
    let else_branch = match self.match_token(&[TokenType::ELSE]){
      true => Some(self.statement()?),
      false => None
    };

    Ok(Rc::new(Stmt::If(IfStmt { condition, then_branch, else_branch })))
  }

  fn print_statement(&mut self) -> Result<StmtRef, ParseError> {
    let value: ExprRef = self.expression()?;
    self.consume(&TokenType::SEMICOLON, "Expect ';' after value.".to_string())?;
    Ok(Rc::new(Stmt::Print(PrintStmt { expression: value })))
  }

  fn return_statement(&mut self) -> Result<StmtRef, ParseError>{
    let keyword = self.previous().clone();
    let value = if self.check(&TokenType::SEMICOLON){None} else{
      Some(self.expression()?)
    };

    self.consume(&TokenType::SEMICOLON, "Expect ';' after return value.".to_string())?;
    Ok(Rc::new(Stmt::Return(ReturnStmt { 
      keyword,
      value 
    })))
  }

  fn var_declaration(&mut self) -> Result<StmtRef, ParseError> {
    let name = self.consume(&TokenType::IDENTIFIER, "Expect variable name.".to_string())?.clone();

    let mut initialiser: Option<ExprRef> = None;
    if self.match_token(&[TokenType::EQUAL]){
      initialiser = Some(self.expression()?);
    }

    self.consume(&TokenType::SEMICOLON, "Expect ';' after variable declaration.".to_string())?;
    Ok(Rc::new(Stmt::Var(VarStmt { name, initialiser })))
  }

  fn while_statement(&mut self) -> Result<StmtRef, ParseError> {
    self.consume(&TokenType::LEFT_PAREN, "Expect '(' after 'if'.".to_string())?;
    let condition = self.expression()?;
    self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after if condition.".to_string())?;
    let body = self.statement()?;

    Ok(Rc::new(Stmt::While(WhileStmt { condition, body })))
  }

  fn expression_statement(&mut self) -> Result<StmtRef, ParseError> {
    let expr: ExprRef = self.expression()?;
    self.consume(&TokenType::SEMICOLON, "Expect ';' after expression.".to_string())?;
    Ok(Rc::new(Stmt::Expression(ExpressionStmt { expression: expr })))
  }

  fn function(&mut self, kind: &str) -> Result<StmtRef, ParseError> {
    //function declaration
    let name = self.consume(&TokenType::IDENTIFIER, format!("Expect {kind} name."))?.clone();
    self.consume(&TokenType::LEFT_PAREN, format!("Expect '(' after {kind} name."))?;
    
    let mut parameters: Vec<Token> = Vec::new();
    if !self.check(&TokenType::RIGHT_PAREN){
      loop{
        if parameters.len() >= 255{
          return Err(ParseError { message: String::from("Can't have more than 255 arguments."), token: self.peek().clone() });
        }

        parameters.push(
          self.consume(&TokenType::IDENTIFIER, String::from("Expect parameter name"))?.clone()
        );

        if !self.match_token(&[TokenType::COMMA]){ break; }
      }
    }

    self.consume(&TokenType::RIGHT_PAREN, format!("Expect ')' after parameters."))?;

    //function body
    self.consume(&TokenType::LEFT_BRACE, format!("Expect '{{' before {kind} body."))?;
    let body = self.block()?;

    Ok(Rc::new(Stmt::Function(FunctionStmt { 
      name, 
      params: parameters, 
      body 
    })))
  }

  fn block(&mut self) -> Result<Vec<StmtRef>, ParseError> {
    let mut statements: Vec<StmtRef> = Vec::new();

    while !self.check(&TokenType::RIGHT_BRACE) && !self.is_at_end(){
      statements.push(self.declaration()?);
    }

    self.consume(&TokenType::RIGHT_BRACE, "Expect '}' after block.".to_string())?;
    Ok(statements)
  }


  //equality       → comparison ( ( "!=" | "==" ) comparison )* ;
  fn equality(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr: ExprRef = self.comparison()?;

    //keep comparing as long as there are == or != tokens
    while self.match_token(&[TokenType::BANG_EQUAL, TokenType::EQUAL_EQUAL]){
      let operator: Token = self.previous().clone();
      let right: ExprRef = self.comparison()?;
      expr = Rc::new(Expr::Binary(BinaryExpr{
        left: expr,
        operator,
        right: right
      }));
    }
    Ok(expr)
  }

  //comparison     → term ( ( ">" | ">=" | "<" | "<=" ) term )* ;
  fn comparison(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr: ExprRef = self.term()?;

    while self.match_token(&[TokenType::GREATER, TokenType::GREATER_EQUAL, TokenType::LESS, TokenType::LESS_EQUAL]){
      let operator: Token = self.previous().clone();
      let right: ExprRef = self.term()?;
      expr = Rc::new(Expr::Binary(BinaryExpr{
        left: expr,
        operator,
        right: right
      }));
    }
    Ok(expr)
  }

  //term           → factor ( ( "-" | "+" ) factor )* ;
  fn term(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr = self.factor()?;

    while self.match_token(&[TokenType::MINUS, TokenType::PLUS]){
      let operator: Token = self.previous().clone();
      let right: ExprRef = self.factor()?;
      expr = Rc::new(Expr::Binary(BinaryExpr{
        left: expr,
        operator,
        right: right
      }));
    }
    Ok(expr)
  }

  //factor         → unary ( ( "/" | "*" ) unary )* ;
  fn factor(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr = self.unary()?;

    while self.match_token(&[TokenType::SLASH, TokenType::STAR]){
      let operator: Token = self.previous().clone();
      let right: ExprRef = self.unary()?;
      expr = Rc::new(Expr::Binary(BinaryExpr{
        left: expr,
        operator,
        right: right
      }));
    }
    Ok(expr)
  }

  //unary          → ( "!" | "-" ) unary
  //               | primary ;
  fn unary(&mut self) -> Result<ExprRef, ParseError> {
    if self.match_token(&[TokenType::BANG, TokenType::MINUS]){
      let operator = self.previous().clone();
      let right = self.unary()?;
      return Ok(Rc::new(Expr::Unary(UnaryExpr { operator, right: right})));
    }
    self.call()
  }

  fn finish_call(&mut self, callee: ExprRef) -> Result<ExprRef, ParseError>{
    let mut arguments: Vec<ExprRef> = Vec::new();

    //keep parsing arguments till the right brace
    if !self.check(&TokenType::RIGHT_PAREN){
      arguments.push(self.expression()?);

      while self.match_token(&[TokenType::COMMA]){
        //limit to 255 args
        if arguments.len() >= 255{
          return Err(ParseError{
            message: String::from("Can't have more than 255 arguments."), 
            token: self.peek().clone()
          });
        }

        arguments.push(self.expression()?);
      }
    }

    let paren = self.consume(&TokenType::RIGHT_PAREN, "Expect ')' after arguments.".to_string())?.clone();
    
    Ok(Rc::new(Expr::Call(CallExpr { callee, paren, arguments })))
  }

  //function calls
  fn call(&mut self) -> Result<ExprRef, ParseError> {
    let mut expr = self.primary()?;

    loop{
      if self.match_token(&[TokenType::LEFT_PAREN]){
        expr = self.finish_call(expr)?;
      }else if self.match_token(&[TokenType::DOT]) {
        let name = self.consume(&TokenType::IDENTIFIER, "Expect property name after '.'.".to_string())?.clone();
        expr = Rc::new(Expr::Get(GetExpr { object: expr, name }));
      }
      else{
        break;
      }
    }
    Ok(expr)
  }

  //and finally,
  //primary        → NUMBER | STRING | "true" | "false" | "nil"
  //               | "(" expression ")" ;
  fn primary(&mut self) -> Result<ExprRef, ParseError> {
    if self.match_token(&[TokenType::FALSE]){
      return Ok(Rc::new(Expr::Literal(LiteralExpr { value: Literal::Bool(false) })));
    }
    if self.match_token(&[TokenType::TRUE]){
      return Ok(Rc::new(Expr::Literal(LiteralExpr { value: Literal::Bool(true) })));
    }
    if self.match_token(&[TokenType::NIL]){
      return Ok(Rc::new(Expr::Literal(LiteralExpr { value: Literal::Nil })));
    }

    if self.match_token(&[TokenType::NUMBER, TokenType::STRING]){
      return Ok(Rc::new(Expr::Literal(LiteralExpr { value: self.previous().literal.clone().unwrap() })));
    }

    if self.match_token(&[TokenType::SUPER]){
      let keyword = self.previous().clone();
      self.consume(&TokenType::DOT, String::from("Expect '.' after 'super'."))?;
      let method = self.consume(&TokenType::IDENTIFIER, String::from("Expect superclass method name."))?.clone();
      return Ok(Rc::new(Expr::Super(SuperExpr { keyword, method })))
    }

    if self.match_token(&[TokenType::THIS]) {
      return Ok(Rc::new(Expr::This(ThisExpr { keyword: self.previous().clone() })))
    }

    if self.match_token(&[TokenType::IDENTIFIER]){
      return Ok(Rc::new(Expr::Variable(VariableExpr { name: self.previous().clone() })));
    }

    if self.match_token(&[TokenType::LEFT_PAREN]){
      let expr = self.expression()?;
      self.consume(&TokenType::RIGHT_PAREN, String::from("Expect ')' after expression."))?;
      return Ok(Rc::new(Expr::Grouping(GroupingExpr { expression: expr })));
    }

    //throw error
    Err(Parser::error(
        self.peek().clone(),
        "Expect expression.".to_string(),
    ))
  }



  //----------------GENERAL METHODS--------------//

  //checks if the current token is one of the two given tokens, if so it returns true and consumes
  //the token.
  fn match_token(&mut self, types: &[TokenType])->bool{
    for token_type in types{
      if self.check(token_type){
        self.advance();
        return true;
      }
    }
    false
  }

  //similar to match, but if it's not the token we expected, ruturn an error.
  fn consume(&mut self, token_type: &TokenType, message: String)->Result<&Token, ParseError>{
    if self.check(token_type){return Ok(self.advance());}

    Err(Parser::error(self.peek().clone(), message))
  }

  //checks whether the current token is of the given type
  fn check(&self, token_type: &TokenType)->bool{
    if self.is_at_end(){return false;}
    discriminant(&self.peek().t_type) == discriminant(token_type)
  }

  //consumes current token, ruturns it
  fn advance(&mut self)->&Token{
    if !self.is_at_end(){self.current += 1;}
    self.previous()
  }

  fn is_at_end(&self)->bool{
    match self.peek().t_type{
      TokenType::EOF => true,
      _ => false
    }
  }

  //peek the current token
  fn peek(&self)->&Token{
    &self.tokens[self.current]
  }
  //peek the last token
  fn previous(&self)->&Token{
    &self.tokens[self.current - 1]
  }


  //ERROR HANDLING
  fn error(token: Token, message: String)->ParseError{
    if token.t_type == TokenType::EOF{
      Lox::report(token.line, "at end".to_string(), message.clone());
    }else{
      Lox::report(
        token.line,
        format!("at '{}'", token.lexeme),
        message.clone()
      );
    }
    ParseError { message, token }
  }

  fn synchronise(&mut self){
    self.advance();

    while !self.is_at_end(){
      if self.previous().t_type == TokenType::SEMICOLON {return;}

      match self.peek().t_type{
        TokenType::CLASS
        | TokenType::FUN
        | TokenType::VAR
        | TokenType::FOR
        | TokenType::IF
        | TokenType::WHILE
        | TokenType::PRINT
        | TokenType::RETURN
        => return,
        _ => ()
      }

      self.advance();
    }
  }
}