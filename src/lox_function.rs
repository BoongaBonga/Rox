//use crate::ast::statements::{FunctionStmt};
use crate::environment::*;
use crate::lox_instance::LoxInstance;
use crate::{lox_callable::*, ast::statements::*};
use crate::interpreter::{Interpreter, Object, RuntimeError, Value, val};
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug, Clone)]
pub struct LoxFunction {
    pub declaration: StmtRef,
    pub closure: Env,
    pub is_initialiser: bool,
}

impl LoxCallable for LoxFunction{
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError> {
        let mut environment = Environment::from_enclosing(self.closure.clone());

        let Stmt::Function(declaration) = &*self.declaration else {unreachable!()};
        for (param, arg) in declaration.params.iter().zip(arguments.into_iter()) {
            environment.define(param.lexeme.clone(), arg);
        }

        //execute the block
        let environment = Rc::new(RefCell::new(environment));
        match interpreter.execute_block(&declaration.body, environment) {
            Ok(_) => {
                if self.is_initialiser {
                    return Ok(Environment::get_at(self.closure.clone(), 0, "this").unwrap());
                }
                Ok(val(Object::Nil))
            },
            Err(err) => match err{
                error @ RuntimeError::Error { .. }=> Err(error),
                RuntimeError::Return(val) => {
                    if self.is_initialiser{
                        return Ok(Environment::get_at(self.closure.clone(), 0, "this").unwrap());
                    }
                    Ok(val)
                }
            },
        }
    }

    fn arity(&self) -> usize {
        let Stmt::Function(declaration) = &*self.declaration else {unreachable!()};
        declaration.params.len()
    }

    fn to_string(&self) -> String {
        let Stmt::Function(declaration) = &*self.declaration else {unreachable!()};
        format!("<fn {}>", declaration.name.lexeme)
    }
}

impl LoxFunction {
    pub fn bind(&self, instance: Value) -> LoxFunction {
        let mut environment = Environment::from_enclosing(self.closure.clone());
        environment.define(String::from("this"), instance);
        LoxFunction { declaration: self.declaration.clone(), closure: Rc::new(RefCell::new(environment)), is_initialiser: self.is_initialiser }
    }
}