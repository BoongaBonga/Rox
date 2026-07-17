use std::{collections::HashMap, rc::Rc, cell::RefCell};

use crate::{interpreter::{Object, RuntimeError, Value, val}, lox_callable::Callable, lox_class::LoxClass};
use crate::token::Token;

#[derive(Clone, Debug)]
pub struct LoxInstance {
    pub klass: Rc<LoxClass>,
    fields: Rc<RefCell<HashMap<String, Value>>>,
}

impl LoxInstance {
    pub fn new(klass: Rc<LoxClass>) -> Self {
        Self { 
            klass: klass.clone(),
            fields: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    pub fn to_string(&self) -> String {
        format!("{} instance", self.klass.name)
    }

    pub fn get(&self, name: &Token) -> Result<Value, RuntimeError> {
        if self.fields.borrow().contains_key(&name.lexeme) {
            return Ok(self.fields.borrow().get(&name.lexeme).unwrap().clone())
        }

        let method = self.klass.find_method(&name.lexeme);
        match method {
            Some(m) => return Ok(val(Object::Callable(Callable { c: Rc::new(m.bind(val(Object::Instance(self.clone())))) } ))),
            None => ()
        }
        
        Err(RuntimeError::Error { token: name.clone(), message: format!("Undefined property {}.", name.lexeme) })
    }

    pub fn set(&mut self, name: &Token, value: Value) {
        self.fields.borrow_mut().insert(name.lexeme.clone(), value);
    }
}