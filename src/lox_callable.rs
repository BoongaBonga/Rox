use crate::interpreter::{Interpreter, RuntimeError, Value};
use std::rc::Rc;


pub struct Callable {
  pub c: Rc<dyn LoxCallable>
}

/*impl Callable {
  pub fn new(c: Rc<dyn LoxCallable>) -> Self {
    Self { c }
  }
  pub fn get_rc(&self) -> Rc<dyn LoxCallable> {
    self.c.clone()
  }
}*/

pub trait LoxCallable {
  fn arity(&self) -> usize;
  
  fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError>;

  fn call_rc(self: Rc<Self>, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError> {
    //default implementation is just call
    self.call(interpreter, arguments)
  }

  fn to_string(&self) -> String{
    "<callable>".into()
  }
}

impl Clone for Callable {
  fn clone(&self) -> Callable {
    Self {
      c: self.c.clone()
    }
  }
}
impl std::fmt::Debug for Callable {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.c.to_string())
  }
}
impl std::fmt::Display for Callable {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}", self.c.to_string())
  }
}