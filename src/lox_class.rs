use crate::{lox_callable::LoxCallable, lox_function::LoxFunction};
use crate::lox_instance::LoxInstance;
use std::{collections::HashMap, rc::Rc};
use crate::interpreter::{Object, Value, Interpreter, RuntimeError, val};

#[derive(Clone, Debug)]
pub struct LoxClass {
    pub name: String,
    pub methods: HashMap<String, LoxFunction>,
    pub superclass: Option<Rc<LoxClass>>
}

impl LoxClass {
    pub fn new(name: String, methods: HashMap<String, LoxFunction>, superclass: Option<Rc<LoxClass>>) -> Self {
        Self {name, methods, superclass}
    }

    pub fn find_method(&self, name: &str) -> Option<&LoxFunction> {
        match self.methods.get(name) {
            Some(m) => Some(m),
            None => {
                if let Some(s) = &self.superclass {
                    s.find_method(name)
                }else{
                    None
                }
            }
        }
    }
}

impl LoxCallable for LoxClass {
    fn arity(&self) -> usize {
        let initialiser = self.find_method("init");
        match initialiser {
            None => 0,
            Some(i) => i.arity()
        }
    }

    fn to_string(&self) -> String {
        self.name.clone()
    }

    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError> {
        let instance = LoxInstance::new(Rc::new(self.clone()));

        let initializer = self.find_method("init");
        if let Some(i) = initializer {
            i.bind(val(Object::Instance(instance.clone()))).call(interpreter, arguments)?;
        }

        Ok(val(Object::Instance(instance)))
    }

    fn call_rc(self: Rc<Self>, _interpreter: &mut Interpreter, _arguments: Vec<Value>) -> Result<Value, RuntimeError> {
        let instance = LoxInstance::new(self.clone());
        Ok(val(Object::Instance(instance)))
    }
}