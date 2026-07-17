use std::collections::HashMap;
use crate::interpreter::{RuntimeError, Value};
use crate::token::Token;
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
pub struct Environment{
  pub values: HashMap<String, Value>,
  pub enclosing: Option<Env>
}

pub type Env = Rc<RefCell<Environment>>;

impl Environment{
  pub fn new() -> Self {
    Self {
      values: HashMap::new(),
      enclosing: None,
    }
  }

  pub fn from_enclosing(enclosing: Rc<RefCell<Environment>>) -> Self {
    Self {
      values: HashMap::new(),
      enclosing: Some(enclosing),
    }
  }


  pub fn define(&mut self, name: String, value: Value){
    self.values.insert(name, value);
  }

  fn ancestor(env: Env, distance: usize) -> Env {
    let mut current = env;
    for _ in 0..distance{
      let environment = current.borrow().enclosing.as_ref().unwrap().clone();
      current = environment;
    }

    current
  }

  pub fn get_at(env: Env, distance: usize, name: &str) -> Option<Value> {
    let ancestor = Self::ancestor(env, distance);
    ancestor.borrow().values.get(name).cloned()
  }
  pub fn assign_at(env: Env, distance: usize, name: &Token, value: Value) {
    Self::ancestor(env, distance).borrow_mut().values.insert(name.lexeme.clone(), value);
  }

  pub fn get(&self, name: &Token) -> Result<Value, RuntimeError> {
    if let Some(v) = self.values.get(&name.lexeme) {
      return Ok(v.clone()); // Rc clone (cheap!)
    }

    if let Some(encl) = &self.enclosing{
      return encl.borrow().get(&name);
    }
    
    Err(RuntimeError::Error { token: name.clone(), message: format!("Tried to get undefined variable {}.", name.lexeme) })
  }

  pub fn assign(&mut self, name: &Token, value: Value) -> Result<(), RuntimeError>{
    if self.values.contains_key(&name.lexeme){
      *self.values.get_mut(&name.lexeme).unwrap() = value;
      return Ok(());
    }

    if let Some(encl) = &mut self.enclosing{
      encl.borrow_mut().assign(name, value)?;
      return Ok(());
    }

    Err(RuntimeError::Error { token: name.clone(), message: format!("Tried to assign to undefined variable {}.", name.lexeme) })
  }
}