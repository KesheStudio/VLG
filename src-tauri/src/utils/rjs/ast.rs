use serde_json::Value;

#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Value), Name(String), Member(Box<Expr>, String), Index(Box<Expr>, Box<Expr>),
    Array(Vec<Expr>), Object(Vec<(String, Expr)>), Call(Box<Expr>, Vec<Expr>),
    Arrow(Vec<Stmt>), Unary(String, Box<Expr>), Binary(Box<Expr>, String, Box<Expr>),
    Conditional(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>),
}
#[derive(Debug, Clone)]
pub enum Stmt {
    Assign(String, Expr), Set(Expr, Expr), Expr(Expr), Return(Option<Expr>),
    If(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>),
    For { name:String, start:Expr, condition:Expr, step:i64, body:Vec<Stmt> },
}
#[derive(Debug, Clone)]
pub struct Param { pub name: String, pub variadic: bool, pub ty: Option<TypeExpr> }
#[derive(Debug, Clone)]
pub struct Function { pub params: Vec<Param>, pub body: Vec<Stmt> }
#[derive(Debug, Clone)]
pub enum TypeExpr { Named(String), Array(Box<TypeExpr>), Union(Vec<TypeExpr>), Object(Vec<(String, TypeExpr)>) }
