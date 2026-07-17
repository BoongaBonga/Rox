#![allow(dead_code, unused)]
use std::{any::Any, collections::{HashMap, LinkedList}};

use crate::{Lox, ast::{expressions::*, statements::*}, interpreter::Interpreter, token::Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FunctionType{
    NONE,
    FUNCTION,
    INITIALISER,
    METHOD
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClassType{
    NONE,
    CLASS,
    SUBCLASS
}
pub struct Resolver<'a>{
    interpreter: &'a mut Interpreter,
    scopes: LinkedList<HashMap<String, bool>>,
    current_function: FunctionType,
    current_class: ClassType,
}


impl<'a> Resolver<'a>{
    pub fn new(interpreter: &'a mut Interpreter) -> Self{
        Resolver { interpreter, scopes: LinkedList::new(), current_function: FunctionType::NONE, current_class: ClassType::NONE }
    }

    pub fn resolve_list(&mut self, statements: &Vec<StmtRef>) -> Result<(), ()>{
        for statement in statements{
            self.resolve_stmt(statement)?;
        }
        Ok(())
    }

    fn resolve_stmt(&mut self, stmt: &StmtRef) -> Result<(), ()> {
        stmt.as_ref().accept(stmt, self)
    }
    fn resolve_expr(&mut self, expr: &ExprRef) -> Result<(), ()>{
        expr.as_ref().accept(expr, self)
    }
    fn resolve_function(&mut self, function: &FunctionStmt, f_type: FunctionType) -> Result<(), ()> {
        let enclosing_function = self.current_function;
        self.current_function = f_type;

        self.begin_scope();
        for param in &function.params{
            self.declare(param);
            self.define(param);
        }
        self.resolve_list(&function.body)?;
        self.end_scope();
        self.current_function = enclosing_function;
        Ok(())
    }

    fn begin_scope(&mut self){
        self.scopes.push_front(HashMap::new())
    }
    fn end_scope(&mut self){
        self.scopes.pop_front();
    }

    fn declare(&mut self, name: &Token){
        let scope = match self.scopes.front_mut(){
            Some(s) => s,
            None => return
        };

        if scope.contains_key(&name.lexeme){
            Lox::error(name.line, "Already a variable with this name in this scope.".to_string());
        }

        scope.insert(name.lexeme.clone(), false);
    }
    fn define(&mut self, name: &Token){
        let scope = match self.scopes.front_mut(){
            Some(s) => s,
            None => return
        };

        scope.insert(name.lexeme.clone(), true);
    }

    fn resolve_local(&mut self, expr: &ExprRef, name: &Token){
        for (i, m) in self.scopes.iter().enumerate() {
            if m.contains_key(&name.lexeme){
                self.interpreter.resolve(expr, i);
                return;
            }
        }
    }
}

impl<'a> ExprVisitor<Result<(), ()>> for Resolver<'a>{
    fn visit_variable_expr(&mut self, expr: &ExprRef, inner: &VariableExpr) -> Result<(), ()> {
        //check if we're reading a variable in it's own initialiser
        //or accessing a variable that is not yet defined.
        if !self.scopes.is_empty(){
            if let Some(false) = self.scopes.front().unwrap().get(&inner.name.lexeme) {
                Lox::error(
                    inner.name.line,
            "Can't read local variable in its own initializer.".to_string(),
                );
                return Err(());
            }
        }

        self.resolve_local(expr, &inner.name);
        Ok(())
    }

    fn visit_assign_expr(&mut self, expr: &ExprRef, inner: &AssignExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.value)?;
        self.resolve_local(expr, &inner.name);
        Ok(())
    }

    fn visit_binary_expr(&mut self, expr: &ExprRef, inner: &BinaryExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.left)?;
        self.resolve_expr(&inner.right)?;
        Ok(())
    }

    fn visit_call_expr(&mut self, expr: &ExprRef, inner: &CallExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.callee)?;

        for argument in &inner.arguments{
            self.resolve_expr(argument)?;
        }
        Ok(())
    }

    fn visit_get_expr(&mut self, expr: &ExprRef, inner: &GetExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.object);
        Ok(())
    }

    fn visit_grouping_expr(&mut self, expr: &ExprRef, inner: &GroupingExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.expression)?;
        Ok(())
    }

    fn visit_literal_expr(&mut self, _: &ExprRef, _: &LiteralExpr) -> Result<(), ()> {
        Ok(())
    }

    fn visit_logical_expr(&mut self, expr: &ExprRef, inner: &LogicalExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.left)?;
        self.resolve_expr(&inner.right)?;
        Ok(())
    }

    fn visit_set_expr(&mut self, expr: &ExprRef, inner: &SetExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.value);
        self.resolve_expr(&inner.object);
        Ok(())
    }

    fn visit_super_expr(&mut self, expr: &ExprRef, inner: &SuperExpr) -> Result<(), ()> {
        match self.current_class {
            ClassType::NONE => Lox::error(inner.keyword.line, String::from("Can't use 'super' outside of a class."))?,
            ClassType::CLASS => Lox::error(inner.keyword.line, String::from("Can't use 'super' in a class with no superclass."))?,
            _ => ()
        }
        self.resolve_local(expr, &inner.keyword);
        Ok(())
    }

    fn visit_this_expr(&mut self, expr: &ExprRef, inner: &ThisExpr) -> Result<(), ()> {
        match self.current_class {
            ClassType::NONE => Lox::error(inner.keyword.line, String::from("Can't use 'this' outside of a class.")),
            ClassType::CLASS => { self.resolve_local(expr, &inner.keyword); Ok(()) },
            ClassType::SUBCLASS => { self.resolve_local(expr, &inner.keyword); Ok(()) }
        }
    }

    fn visit_unary_expr(&mut self, expr: &ExprRef, inner: &UnaryExpr) -> Result<(), ()> {
        self.resolve_expr(&inner.right)?;
        Ok(())
    }
}

impl<'a> StmtVisitor<Result<(), ()>> for Resolver<'a>{
    fn visit_block_stmt(&mut self, stmt: &StmtRef, inner: &BlockStmt) -> Result<(), ()> {
        self.begin_scope();
        self.resolve_list(&inner.statements)?;
        self.end_scope();
        Ok(())
    }

    fn visit_class_stmt(&mut self, stmt: &StmtRef, inner: &ClassStmt) -> Result<(), ()> {
        let enclosing_class = self.current_class;
        self.current_class = ClassType::CLASS;

        self.declare(&inner.name);
        self.define(&inner.name);

        if let Some(s) = &inner.superclass {
            let superclass_borrow = inner.superclass.clone().unwrap();
            let variable_borrow = match &*superclass_borrow { Expr::Variable(v) => v, _ => unreachable!() };
            if variable_borrow.name.lexeme == inner.name.lexeme {
                Lox::error(variable_borrow.name.line, String::from("A class can't inherit from itself."));
            }

            self.current_class = ClassType::SUBCLASS;

            self.resolve_expr(s);
        }

        if inner.superclass.is_some() {
            self.begin_scope();
            self.scopes.front_mut().unwrap().insert("super".to_string(), true);
        }

        self.begin_scope();
        self.scopes.front_mut().unwrap().insert("this".to_string(), true);

        for method in &inner.methods {
            let mut declaration = FunctionType::METHOD;

            let Stmt::Function(fun) = &**method else {
                return Err(())
            };
            if fun.name.lexeme == "init".to_string() {
                declaration = FunctionType::INITIALISER;
            }

            self.resolve_function(fun, declaration)?;
        }

        self.end_scope();

        if inner.superclass.is_some(){
            self.end_scope();
        }

        self.current_class = enclosing_class;
        Ok(())
    }

    fn visit_var_stmt(&mut self, stmt: &StmtRef, inner: &VarStmt) -> Result<(), ()> {
        self.declare(&inner.name);
        if let Some(initialiser) = &inner.initialiser{
            self.resolve_expr(initialiser)?;
        }
        self.define(&inner.name);
        Ok(())
    }

    fn visit_function_stmt(&mut self, stmt: &StmtRef, inner: &FunctionStmt) -> Result<(), ()> {
        self.declare(&inner.name);
        self.define(&inner.name);

        self.resolve_function(inner, FunctionType::FUNCTION)?;
        Ok(())
    }

    fn visit_expression_stmt(&mut self, stmt: &StmtRef, inner: &ExpressionStmt) -> Result<(), ()> {
        self.resolve_expr(&inner.expression)?;
        Ok(())
    }

    fn visit_if_stmt(&mut self, stmt: &StmtRef, inner: &IfStmt) -> Result<(), ()> {
        self.resolve_expr(&inner.condition)?;
        self.resolve_stmt(&inner.then_branch)?;
        if let Some(b) = &inner.else_branch { self.resolve_stmt(b); }
        Ok(())
    }

    fn visit_print_stmt(&mut self, stmt: &StmtRef, inner: &PrintStmt) -> Result<(), ()> {
        self.resolve_expr(&inner.expression)?;
        Ok(())
    }

    fn visit_return_stmt(&mut self, stmt: &StmtRef, inner: &ReturnStmt) -> Result<(), ()> {
        match self.current_function {
            FunctionType::NONE => {
                Lox::error(inner.keyword.line, String::from("Can't return from top-level code"));
                return Err(());
            },
            FunctionType::INITIALISER => {
                Lox::error(inner.keyword.line, String::from("Can't return a value from an initialiser."));
            },
            _ => ()
        }
        if let Some(v) = &inner.value {self.resolve_expr(v)?;}
        Ok(())
    }

    fn visit_while_stmt(&mut self, stmt: &StmtRef, inner: &WhileStmt) -> Result<(), ()> {
        self.resolve_expr(&inner.condition)?;
        self.resolve_stmt(&inner.body)?;
        Ok(())
    }
}