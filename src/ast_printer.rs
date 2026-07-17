use crate::ast::expressions::*;
use crate::ast::statements::*;
use crate::token::Literal;

/// AST pretty-printer for both expressions and statements.
///
/// Example output:
///
/// (var x 123)
/// (print (+ x 1))
/// (if (> x 10)
///   (print x)
///   (print 0))
///
pub struct AstPrinter;

impl AstPrinter {
    pub fn new() -> Self {
        Self
    }

    // =========================================================
    // Public API
    // =========================================================

    pub fn print_expr(&mut self, expr: &ExprRef) -> String {
        expr.as_ref().accept(expr, self)
    }

    pub fn print_stmt(&mut self, stmt: &StmtRef) -> String {
        stmt.as_ref().accept(stmt, self)
    }

    pub fn print_statements(&mut self, statements: &[StmtRef]) -> String {
        statements
            .iter()
            .map(|s| self.print_stmt(s))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // =========================================================
    // Helpers
    // =========================================================

    fn parenthesize_exprs(
        &mut self,
        name: &str,
        exprs: &[&ExprRef],
    ) -> String {
        let mut result = String::new();

        result.push_str("({expr}");
        result.push_str(name);

        for expr in exprs {
            result.push(' ');
            result.push_str(&self.print_expr(expr));
        }

        result.push(')');
        result
    }

    fn parenthesize_parts(
        &mut self,
        name: &str,
        parts: &[String],
    ) -> String {
        let mut result = String::new();

        result.push('(');
        result.push_str(name);

        for part in parts {
            result.push(' ');
            result.push_str(part);
        }

        result.push(')');
        result
    }
}

// =============================================================
// Expr Visitor
// =============================================================

impl ExprVisitor<String> for AstPrinter {
    fn visit_super_expr(&mut self, expr: &ExprRef, inner: &SuperExpr) -> String {
        String::from("super.")
    }

    fn visit_assign_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &AssignExpr,
    ) -> String {
        self.parenthesize_exprs(
            &format!("{} = ", inner.name.lexeme),
            &[&inner.value],
        )
    }

    fn visit_binary_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &BinaryExpr,
    ) -> String {
        self.parenthesize_exprs(
            &inner.operator.lexeme,
            &[&inner.left, &inner.right],
        )
    }

    fn visit_call_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &CallExpr,
    ) -> String {
        let mut parts = Vec::new();

        parts.push(self.print_expr(&inner.callee));

        for arg in &inner.arguments {
            parts.push(self.print_expr(arg));
        }

        self.parenthesize_parts("call", &parts)
    }

    fn visit_get_expr(&mut self, _expr: &ExprRef, inner: &GetExpr) -> String {
        let object = self.print_expr(&inner.object);
        format!("({}.get('{}'))", object, inner.name.lexeme)
    }

    fn visit_grouping_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &GroupingExpr,
    ) -> String {
        self.parenthesize_exprs("group", &[&inner.expression])
    }

    fn visit_set_expr(&mut self, _expr: &ExprRef, inner: &SetExpr) -> String {
        let object = self.print_expr(&inner.object);
        let value = self.print_expr(&inner.value);
        format!("set {}.'{}' = {}", object, inner.name.lexeme, value)
    }

    fn visit_this_expr(&mut self, expr: &ExprRef, inner: &ThisExpr) -> String {
        String::from("(this)")
    }

    fn visit_literal_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &LiteralExpr,
    ) -> String {
        match &inner.value {
            Literal::Nil => "nil".to_string(),
            Literal::Bool(v) => format!("0b{}", v.to_string()),
            Literal::Number(v) => format!("f32_{}", v.to_string()),
            Literal::String(v) => format!("str_{:?}", v),
        }
    }

    fn visit_logical_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &LogicalExpr,
    ) -> String {
        self.parenthesize_exprs(
            &inner.operator.lexeme,
            &[&inner.left, &inner.right],
        )
    }

    fn visit_unary_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &UnaryExpr,
    ) -> String {
        self.parenthesize_exprs(
            &inner.operator.lexeme,
            &[&inner.right],
        )
    }

    fn visit_variable_expr(
        &mut self,
        _expr: &ExprRef,
        inner: &VariableExpr,
    ) -> String {
        inner.name.lexeme.clone()
    }
}

// =============================================================
// Stmt Visitor
// =============================================================

impl StmtVisitor<String> for AstPrinter {
    fn visit_block_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &BlockStmt,
    ) -> String {
        let mut parts = Vec::new();

        for stmt in &inner.statements {
            parts.push(self.print_stmt(stmt));
        }

        self.parenthesize_parts("block", &parts)
    }

    fn visit_class_stmt(&mut self, _stmt: &StmtRef, inner: &ClassStmt) -> String {
        let mut methods = Vec::new();
        for method in &inner.methods {
            methods.push(self.print_stmt(method));
        }
        self.parenthesize_parts(&format!("class {}", inner.name.lexeme), &methods)
    }

    fn visit_expression_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &ExpressionStmt,
    ) -> String {
      let temp = &[self.print_expr(&inner.expression)];
        self.parenthesize_parts(
            "expr",
            temp,
        )
    }

    fn visit_function_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &FunctionStmt,
    ) -> String {
        let params = inner
            .params
            .iter()
            .map(|p| p.lexeme.clone())
            .collect::<Vec<_>>()
            .join(" ");

        let mut body_parts = Vec::new();

        for stmt in &inner.body {
            body_parts.push(self.print_stmt(stmt));
        }

        let body = body_parts.join(" ");

        format!(
            "(fun {} ({}) {})",
            inner.name.lexeme,
            params,
            body
        )
    }

    fn visit_if_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &IfStmt,
    ) -> String {
        let mut parts = vec![
            self.print_expr(&inner.condition),
            self.print_stmt(&inner.then_branch),
        ];

        if let Some(else_branch) = &inner.else_branch {
            parts.push(self.print_stmt(else_branch));
        }

        self.parenthesize_parts("if", &parts)
    }

    fn visit_print_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &PrintStmt,
    ) -> String {
      let temp = &[self.print_expr(&inner.expression)];
        self.parenthesize_parts(
            "print",
            temp,
        )
    }

    fn visit_return_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &ReturnStmt,
    ) -> String {
        match &inner.value {
            Some(value) => {
              let parts = &[self.print_expr(value)];
                self.parenthesize_parts(
                    "return",
                    parts,
                )
            }
            None => "(return)".to_string(),
        }
    }

    fn visit_var_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &VarStmt,
    ) -> String {
        match &inner.initialiser {
            Some(initialiser) => {
              let parts = &[self.print_expr(initialiser)];
                self.parenthesize_parts(
                    &format!("var {}", inner.name.lexeme),
                    parts,
                )
            }
            None => {
                format!("(var {})", inner.name.lexeme)
            }
        }
    }

    fn visit_while_stmt(
        &mut self,
        _stmt: &StmtRef,
        inner: &WhileStmt,
    ) -> String {
      let expr = self.print_expr(&inner.condition);
      let stmt = self.print_stmt(&inner.body);
        self.parenthesize_parts(
            "while",
            &[
                expr,
                stmt,
            ],
        )
    }
}