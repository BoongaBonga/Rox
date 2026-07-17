#![allow(dead_code)]
use crate::lox_function::LoxFunction;
use crate::lox_callable::Callable;
use crate::lox_instance::LoxInstance;
use crate::token::*;
use crate::token_type::TokenType;
use crate::ast::{statements::*, expressions::*};
use crate::environment::*;
use crate::lox_class::LoxClass;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::lox_callable::LoxCallable;
use std::time::{SystemTime, UNIX_EPOCH};

//little function to help wrap values
pub fn val(obj: Object) -> Value{
  Rc::new(RefCell::new(obj))
}


//runtime values
#[derive(Clone, Debug)]
pub enum Object {
  Number(f64),
  Bool(bool),
  Nil,
  String(String),
  Callable(Callable),
  Instance(LoxInstance),
  Class(Rc<LoxClass>)
}

impl From<Literal> for Object {
    fn from(lit: Literal) -> Self {
        match lit {
            Literal::Number(n) => Object::Number(n),
            Literal::String(s) => Object::String(s),
            Literal::Bool(b) => Object::Bool(b),
            Literal::Nil => Object::Nil,
        }
    }
}
impl From<&Literal> for Object {
    fn from(lit: &Literal) -> Self {
        match lit {
            Literal::Number(n) => Object::Number(*n),
            Literal::String(s) => Object::String(s.clone()),
            Literal::Bool(b) => Object::Bool(*b),
            Literal::Nil => Object::Nil,
        }
    }
}

#[derive(Debug)]
pub enum RuntimeError{
  Error{
    token: Token,
    message: String
  },
  Return(Value)
}


//clock function native
#[derive(Clone, Debug)]
pub struct Clock;
impl LoxCallable for Clock {
  fn arity(&self) -> usize {
    0
  }

  fn call(&self, _interpreter: &mut Interpreter, _arguments: Vec<Value>) -> Result<Value, RuntimeError> {
    let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_secs_f64();

    Ok(val(Object::Number(now)))
  }

    fn to_string(&self) -> String {
      "<native fn>".into()
    }
}

#[derive(Clone, Debug)]
pub struct Wipe;
impl LoxCallable for Wipe {
  fn arity(&self) -> usize {
    0
  }

  fn call(&self, _interpreter: &mut Interpreter, _arguments: Vec<Value>) -> Result<Value, RuntimeError> {
    print!("{}[2J", 27 as char);

    Ok(val(Object::Nil))
  }

  fn to_string(&self) -> String {
    "<native fn>".into()
  }
}


pub struct Interpreter{
  pub globals: Env,
  pub environment: Env,
  locals: HashMap<*const Expr, usize>
}

impl Interpreter{
  pub fn new() -> Self{
    let globals = Rc::new(RefCell::new(Environment::new()));

    //instantiate native functions
    globals.borrow_mut().define("clock".into(), val(Object::Callable(
      Callable{
        c: Rc::new(Clock)
      }
    )));
    globals.borrow_mut().define("wipe".into(), val(Object::Callable(
      Callable{
        c: Rc::new(Wipe)
      }
    )));

    //return the interpreter
    Self {
      globals: globals.clone(),
      environment: globals.clone(),
      locals: HashMap::new()
    }
  }

  pub fn interpret(&mut self, statements: Vec<StmtRef>)->Result<(),RuntimeError>{
    for stmt in &statements{
      self.execute(stmt)?;
    }
    Ok(())
  }

  pub fn evaluate(&mut self, expr: &ExprRef)->Result<Value, RuntimeError>{
    expr.as_ref().accept(expr, self)
  }
  pub fn execute(&mut self, stmt: &StmtRef)->Result<(), RuntimeError>{
    stmt.as_ref().accept(stmt, self)
  }

  pub fn resolve(&mut self, expr: &ExprRef, depth: usize){
    self.locals.insert(Rc::as_ptr(expr), depth);
  }

  pub fn execute_block(
    &mut self,
    statements: &Vec<StmtRef>,
    environment: Env,
  ) -> Result<(), RuntimeError> {

    let previous = self.environment.clone();
    self.environment = environment;

    for stmt in statements {
      if let Err(e) = self.execute(&stmt){
        self.environment = previous;
        return Err(e);
      }
    }

    self.environment = previous;
    Ok(())
  }


  pub fn is_truthy(&self, object: &Object)->bool{
    match object{
      Object::Nil => false,
      Object::Bool(b) => *b,
      _ => true
    }
  }

  pub fn is_equal(&self, a: &Object, b: &Object)->bool{
    match (a, b){
      //two nulls are one true!
      (Object::Nil, Object::Nil) => true,
      //a null and a bool
      (Object::Nil, Object::Bool(b)) |
      (Object::Bool(b), Object::Nil) => !b,
      //two bools
      (Object::Bool(b1), Object::Bool(b2)) => b1 == b2,
      //two numbers
      (Object::Number(n1), Object::Number(n2)) => n1 == n2,
      //two strings
      (Object::String(s1), Object::String(s2)) => s1 == s2,
      (_, _) => false
    }
  }

  pub fn stringify(object: &Object) -> String{
    match object{
      Object::Nil => "nil".to_string(),
      Object::Number(n) => format!("{}", n),
      Object::String(s) => s.clone(),
      Object::Bool(b) => format!("{}", b),
      Object::Callable(f) => f.to_string(),
      Object::Class(c) => c.to_string(),
      Object::Instance(i) => i.to_string(),
    }
  }

  fn check_number_operand(&self, operator: &Token, operand: &Object)->Result<(), RuntimeError>{
    match operand{
      Object::Number(_) => Ok(()),
      _ => Err(RuntimeError::Error { token: operator.clone(), message: "Operand must be a number.".to_string() })
    }
  }
  fn check_number_operands(&self, operator: &Token, left: &Object, right: &Object)->Result<(), RuntimeError>{
    match (left, right){
      (Object::Number(_), Object::Number(_)) => Ok(()),
      (_, _) => Err(RuntimeError::Error { token: operator.clone(), message: "Operands must be numbers.".to_string() })
    }
  }


  fn look_up_variable(&self, name: &Token, expr: &ExprRef) -> Result<Value, RuntimeError>{
    let distance = self.locals.get(&Rc::as_ptr(expr));
    match distance{
      Some(d) => Ok(Environment::get_at(self.environment.clone(), *d, &name.lexeme).unwrap()),
      None => self.globals.borrow_mut().get(name)
    }
  }
}

pub type Value = Rc<RefCell<Object>>;

//interpreting different expressions
impl ExprVisitor<Result<Value, RuntimeError>> for Interpreter{
  //literal ez
  fn visit_literal_expr(&mut self, _expr: &ExprRef, inner: &LiteralExpr)->Result<Value, RuntimeError> {
    Ok(val(inner.value.clone().into()))
  }

  //if conditions!!!
  fn visit_logical_expr(&mut self, _expr: &ExprRef, inner: &LogicalExpr) -> Result<Value, RuntimeError> {
    let left = self.evaluate(&inner.left)?;

    match inner.operator.t_type{
      TokenType::OR => {
        if self.is_truthy(&left.borrow()) {return Ok(left);}
      },
      _ => {
        if !self.is_truthy(&left.borrow()) {return Ok(left);}
      }
    }

    self.evaluate(&inner.right)
  }

  //setters for class instances
  fn visit_set_expr(&mut self, _expr: &ExprRef, inner: &SetExpr) -> Result<Value, RuntimeError> {
      let object = self.evaluate(&inner.object)?;

      let mut borrow = object.borrow_mut();
      let Object::Instance(instance) = &mut *borrow else {
          return Err(RuntimeError::Error { token: inner.name.clone(), message: String::from("Only instances have fields.") })
      };

      let value = self.evaluate(&inner.value)?;
      instance.set(&inner.name, value.clone());
      Ok(value)
  }

  fn visit_super_expr(&mut self, expr: &ExprRef, inner: &SuperExpr) -> Result<Value, RuntimeError> {
    let distance = self.locals.get(&Rc::as_ptr(expr)).unwrap();
    let binding = Environment::get_at(self.environment.clone(), *distance, "super").unwrap();
    let borrow = &*binding.borrow();
    let superclass = match borrow {Object::Class(c) => c, _=> unreachable!()};

    let object = Environment::get_at(self.environment.clone(), distance - 1, "this").unwrap();

    let method = match superclass.find_method(&inner.method.lexeme){
      Some(s) => s,
      None => return Err(RuntimeError::Error { token: inner.method.clone(), message: format!("Undefined property {}.", inner.method.lexeme) })
    };

    Ok(val(Object::Callable(Callable { c: Rc::new(method.bind(object)) } )))
  }

  //this exprs
  fn visit_this_expr(&mut self, expr: &ExprRef, inner: &ThisExpr) -> Result<Value, RuntimeError> {
    self.look_up_variable(&inner.keyword, expr)
  }

  //grouping
  fn visit_grouping_expr(&mut self, _expr: &ExprRef, inner: &GroupingExpr)->Result<Value, RuntimeError> {
    self.evaluate(&inner.expression)
  }

  //unary
  fn visit_unary_expr(&mut self, _expr: &ExprRef, inner: &UnaryExpr)->Result<Value, RuntimeError> {
    let right: Value = self.evaluate(&inner.right)?;

    match inner.operator.t_type{
      TokenType::MINUS => {
        self.check_number_operand(&inner.operator, &right.borrow())?;
        Ok(val(Object::Number(-expect_number(&right))))
      },

      TokenType::BANG => Ok(val(Object::Bool(!self.is_truthy(&right.borrow())))),

      _ => Err(RuntimeError::Error { token: inner.operator.clone(), message: "This token cannot be used in a unary expression.".to_string() })
    }
  }

  //variables
  fn visit_variable_expr(&mut self, expr: &ExprRef, inner: &VariableExpr) -> Result<Value, RuntimeError> {
    self.look_up_variable(&inner.name, expr)
  }

  //binary
  fn visit_binary_expr(&mut self, _expr: &ExprRef, inner: &BinaryExpr)->Result<Value, RuntimeError> {
    let left = self.evaluate(&inner.left)?;
    let right = self.evaluate(&inner.right)?;

    match &inner.operator.t_type{
      TokenType::MINUS => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Number(expect_number(&left) - expect_number(&right))))
      },
      TokenType::SLASH => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        if let Object::Number(n) = &*right.borrow(){
          if *n == 0.0{return Err(RuntimeError::Error { token: inner.operator.clone(), message: "Cannot divide by zero.".to_string() })}
        }
        Ok(val(Object::Number(expect_number(&left) / expect_number(&right))))
      },
      TokenType::STAR => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Number(expect_number(&left) * expect_number(&right))))
      },
      TokenType::PLUS => {
        match (&*left.borrow(), &*right.borrow()){
          // strings
          (Object::String(s1), Object::String(s2)) => {
            Ok(val(Object::String(format!("{}{}", s1, s2))))
          }
          // number + string
          (Object::Number(n), Object::String(s)) => {
              Ok(val(Object::String(format!("{}{}", n, s))))
          }
          // string + number
          (Object::String(s), Object::Number(n)) => {
              Ok(val(Object::String(format!("{}{}", s, n))))
          }
          //number + number
          (Object::Number(n1), Object::Number(n2)) => {
              Ok(val(Object::Number(n1+n2)))
          }

          _ => Err(RuntimeError::Error {
            token: inner.operator.clone(),
            message: "Adding invalid types together".to_string(),
          }),
        }
      },
      TokenType::GREATER => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Bool(expect_number(&left) > expect_number(&right))))
      },
      TokenType::GREATER_EQUAL => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Bool(expect_number(&left) >= expect_number(&right))))
      },
      TokenType::LESS => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Bool(expect_number(&left) < expect_number(&right))))
      },
      TokenType::LESS_EQUAL => {
        self.check_number_operands(&inner.operator, &left.borrow(), &right.borrow())?;
        Ok(val(Object::Bool(expect_number(&left) <= expect_number(&right))))
      },
      TokenType::BANG_EQUAL => Ok(val(Object::Bool(!self.is_equal(&left.borrow(), &right.borrow())))),
      TokenType::EQUAL_EQUAL => Ok(val(Object::Bool(self.is_equal(&left.borrow(), &right.borrow())))),

      _ => panic!("Invalid operation in binary expression")
    }
  }


  fn visit_call_expr(&mut self, _expr: &ExprRef, inner: &CallExpr) -> Result<Value, RuntimeError> {
      let callee = self.evaluate(&inner.callee)?;

      let mut arguments: Vec<Value> = Vec::new(); 
      for argument in &inner.arguments{
        arguments.push(self.evaluate(argument)?);
      }

      //type check, must be callable
      let borrow = callee.borrow();
      let function = match &*borrow{
        Object::Callable(f) => f,
        //call classes
        Object::Class(c) => {
          //check class call arity
          if arguments.len() != c.arity() {
            return Err(RuntimeError::Error { 
              token: inner.paren.clone(), 
              message: format!("Expected {} arguments but got {}.", c.arity(), arguments.len())
            })
          }
          //call class
          return Ok(c.call(self, arguments)?);
        },
        //call anything else
        _ => return Err(RuntimeError::Error { 
          token: inner.paren.clone(), 
          message: "Can only call functions and classes.".to_string() 
        })
      };

      //arity check
      if arguments.len() != function.c.arity() {
        return Err(RuntimeError::Error { 
          token: inner.paren.clone(), 
          message: format!("Expected {} arguments but got {}.", function.c.arity(), arguments.len())
        })
      }
      Ok(function.c.clone().call_rc(self, arguments)?)
  }

  fn visit_get_expr(&mut self, _expr: &ExprRef, inner: &GetExpr) -> Result<Value, RuntimeError> {
    let object = self.evaluate(&inner.object)?;
    match &*object.borrow() {
      Object::Instance(i) => {
        Ok(i.get(&inner.name)?)
      },
      _ => Err(RuntimeError::Error { token: inner.name.clone(), message: "Only instances have properties.".to_string() })
    }
  }

  fn visit_assign_expr(&mut self, expr: &ExprRef, inner: &AssignExpr) -> Result<Value, RuntimeError> {
    let value = self.evaluate(&inner.value)?;
    
    let distance = self.locals.get(&Rc::as_ptr(expr));
    match distance{
      Some(d) => Environment::assign_at(self.environment.clone(), *d, &inner.name, value.clone()),
      None => self.globals.borrow_mut().assign(&inner.name, value.clone())?
    };

    Ok(value)
  }
}


fn expect_number(object: &Value)->f64{
  match *object.borrow(){ 
    Object::Number(n) => n,
    _ => panic!("expected number!")
  }
}





//---------------STATEMENTS---------------------//


//statement interpretation
impl StmtVisitor<Result<(), RuntimeError>> for Interpreter {
  fn visit_expression_stmt(&mut self, _stmt: &StmtRef, inner: &ExpressionStmt)->Result<(), RuntimeError> {
    self.evaluate(&inner.expression)?;
    Ok(())
  }

  fn visit_function_stmt(&mut self, stmt: &StmtRef, inner: &FunctionStmt) -> Result<(), RuntimeError> {
    let function = LoxFunction{
      declaration: stmt.clone(),
      closure: self.environment.clone(),
      is_initialiser: false,
    };
    self.environment.borrow_mut().define(
      inner.name.lexeme.clone(),
      val(Object::Callable(Callable { c: Rc::new(function) }))
    );
    Ok(())
  }

  fn visit_if_stmt(&mut self, _stmt: &StmtRef, inner: &IfStmt) -> Result<(), RuntimeError> {
    let condition = &*self.evaluate(&inner.condition)?; 
      if self.is_truthy(&condition.borrow()){
        self.execute(&inner.then_branch)?;
      }else if inner.else_branch.is_some(){
        self.execute(&inner.else_branch.as_ref().unwrap())?;
      }
      Ok(())
  }

  fn visit_print_stmt(&mut self, _stmt: &StmtRef, inner: &PrintStmt)->Result<(), RuntimeError> {
      let value: Value = self.evaluate(&inner.expression)?;
      println!("{}", Interpreter::stringify(&value.borrow()));
      Ok(())
  }

  fn visit_return_stmt(&mut self, _stmt: &StmtRef, inner: &ReturnStmt) -> Result<(), RuntimeError> {
      let value = match &inner.value{
        Some(v) => self.evaluate(&v)?,
        None => val(Object::Nil)
      };

      Err(RuntimeError::Return(value))
  }

  fn visit_var_stmt(&mut self, _stmt: &StmtRef, inner: &VarStmt) -> Result<(), RuntimeError> {
    let value: Option<Value> = match &inner.initialiser{
      Some(e) => Some(self.evaluate(&e)?),
      None => None
    };

    match value{
      Some(v) => self.environment.borrow_mut().define(inner.name.lexeme.clone(), v),
      None => self.environment.borrow_mut().define(inner.name.lexeme.clone(), val(Object::Nil))
    }

    Ok(())
  }

  fn visit_while_stmt(&mut self, _stmt: &StmtRef, inner: &WhileStmt) -> Result<(), RuntimeError> {
    'while_loop: loop{
      let condition = &*self.evaluate(&inner.condition)?;
      if !self.is_truthy(&condition.borrow()){break 'while_loop;}

      self.execute(&inner.body)?;
    }
    Ok(())
  }

  fn visit_block_stmt(&mut self, _stmt: &StmtRef, inner: &BlockStmt) -> Result<(), RuntimeError> {
    let new_env = Rc::new(RefCell::new(
      Environment::from_enclosing(self.environment.clone())
    ));
    self.execute_block(&inner.statements, new_env)
  }

  fn visit_class_stmt(&mut self, _stmt: &StmtRef, inner: &ClassStmt) -> Result<(), RuntimeError> {
    let mut superclass: Option<Rc<LoxClass>> = None;
    if let Some(stmt_super) = &inner.superclass {
      let super_expr = self.evaluate(&stmt_super)?;
      superclass = match &*super_expr.borrow(){
        Object::Class(c) => Some(c.clone()), 
        _=> {
          let var_expr = match &**stmt_super {Expr::Variable(v) => v, _ => unreachable!()};
          return Err(RuntimeError::Error { token: var_expr.name.clone(), message: String::from("Superclass must be a class.") })
        }
      };
    }

    //define the class in the environment
    self.environment.borrow_mut().define(
      inner.name.lexeme.clone(), 
      val(Object::Nil)
    );

    if inner.superclass.is_some() {
      self.environment = Rc::new(RefCell::new(Environment::from_enclosing(self.environment.clone())));
      self.environment.borrow_mut().define("super".to_string(), val(Object::Class(superclass.clone().unwrap())));
    }

    let mut methods = HashMap::new();
    for method in &inner.methods {
      //destructure the method to get the name
      let Stmt::Function(fun_stmt) = &**method else {unreachable!()};
      
      let function = LoxFunction{
        declaration: method.clone(), 
        closure: self.environment.clone(),
        is_initialiser: fun_stmt.name.lexeme == "init".to_string()
      };
      
      methods.insert(fun_stmt.name.lexeme.clone(), function);
    }

    let klass = LoxClass{
      name: inner.name.lexeme.clone(), 
      methods,
      superclass
    };

    if inner.superclass.is_some() {
      let enclosing = self.environment.borrow().enclosing.clone();
      self.environment = enclosing.unwrap();
    }

    self.environment.borrow_mut().assign(&inner.name, val(Object::Class(Rc::new(klass))))?;

    Ok(())
  }
}