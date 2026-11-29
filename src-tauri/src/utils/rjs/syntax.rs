use serde_json::Value;
use crate::utils::rjs::lexer::{Token,TokenKind};
use crate::utils::rjs::ast::{Expr,Stmt,Function,Param,TypeExpr};

pub struct Syntax { pub tokens:Vec<Token>, pub at:usize }
impl Syntax {
 pub fn new(tokens:Vec<Token>)->Self{Self{tokens,at:0}}
 pub fn eof(&self)->bool{matches!(&self.cur().kind,TokenKind::End)}
 pub fn cur(&self)->&Token{&self.tokens[self.at]}
 pub fn sym(&self,s:&str)->bool{matches!(&self.cur().kind,TokenKind::Symbol(x) if x==s)}
 pub fn eat_sym(&mut self,s:&str)->bool{if self.sym(s){self.bump();true}else{false}}
 pub fn bump(&mut self)->Token{let t=self.cur().clone();if !matches!(&t.kind,TokenKind::End){self.at+=1;}t}
 pub fn ident(&mut self)->Result<String,String>{match self.bump().kind{TokenKind::Ident(s)=>Ok(s),_=>Err(self.err("expected identifier"))}}
 pub fn expect_sym(&mut self,s:&str)->Result<(),String>{if self.eat_sym(s){Ok(())}else{Err(self.err(format!("expected '{s}'")))} }
 pub fn err(&self,m:impl Into<String>)->String{format!("RJS parse error at byte {}: {}",self.cur().offset,m.into())}
 pub fn string(&mut self)->Result<String,String>{match self.bump().kind{TokenKind::String(s)=>Ok(s),_=>Err(self.err("expected quoted string"))}}
 pub fn parse_type(&mut self)->Result<TypeExpr,String>{
   let mut parts=vec![self.parse_type_atom()?]; while self.eat_sym("|"){parts.push(self.parse_type_atom()?);} Ok(if parts.len()==1{parts.remove(0)}else{TypeExpr::Union(parts)})
 }
 fn parse_type_atom(&mut self)->Result<TypeExpr,String>{
   let mut t=if self.eat_sym("["){self.expect_sym("]")?;TypeExpr::Array(Box::new(TypeExpr::Named("any".into())))}else if self.eat_sym("{"){let mut f=Vec::new();while !self.eat_sym("}"){let n=self.ident()?;self.expect_sym(":")?;let ty=self.parse_type()?;f.push((n,ty));if !self.eat_sym(",")&&!self.sym("}"){return Err(self.err("expected ',' or '}' in type"));}}TypeExpr::Object(f)}else{TypeExpr::Named(self.ident()?)};
   while self.eat_sym("["){self.expect_sym("]")?;t=TypeExpr::Array(Box::new(t));} Ok(t)
 }
 pub fn parse_function(&mut self)->Result<Function,String>{
   self.expect_sym("(")?;let mut params=Vec::new();
   while !self.eat_sym(")") { let variadic=self.eat_sym("...");let name=self.ident()?;let ty=if self.eat_sym(":"){Some(self.parse_type()?)}else{None};params.push(Param{name,variadic,ty});if self.eat_sym(")"){break;}self.expect_sym(",")?; }
   if params.iter().enumerate().any(|(i,p)|p.variadic && i+1!=params.len()){return Err(self.err("variadic parameter must be last"));}
   let body=self.parse_block()?;Ok(Function{params,body})
 }
 pub fn parse_block(&mut self)->Result<Vec<Stmt>,String>{self.expect_sym("{")?;let mut out=Vec::new();while !self.eat_sym("}"){if self.eof(){return Err(self.err("unterminated block"));}out.push(self.parse_stmt()?);self.eat_sym(";");}Ok(out)}
 fn parse_stmt(&mut self)->Result<Stmt,String>{
   if self.eat_ident_kw("return"){if self.sym(";")||self.sym("}"){return Ok(Stmt::Return(None));}return Ok(Stmt::Return(Some(self.parse_expr(0)?)));}
   if self.eat_ident_kw("if"){let branches=self.parse_if_tail()?;return Ok(Stmt::If(branches.0,branches.1));}
   if self.eat_ident_kw("for"){self.expect_sym("(")?;let name=self.ident()?;self.expect_sym("=")?;let start=self.parse_expr(0)?;self.expect_sym(",")?;let condition=self.parse_expr(0)?;self.expect_sym(",")?;let step_name=self.ident()?;if step_name!=name{return Err(self.err("for update variable must match initializer"));}let step=if self.eat_sym("++"){1}else if self.eat_sym("--"){ -1 }else{return Err(self.err("for update must use i++ or i--"));};self.expect_sym(")")?;let body=self.parse_block()?;return Ok(Stmt::For{name,start,condition,step,body});}
   let save=self.at; if let TokenKind::Ident(name)=self.cur().kind.clone(){self.bump();if self.eat_sym("="){let e=self.parse_expr(0)?;return Ok(Stmt::Assign(name,e));}self.at=save;}
   let lhs=self.parse_expr(0)?;if self.eat_sym("="){let rhs=self.parse_expr(0)?;Ok(Stmt::Set(lhs,rhs))}else{Ok(Stmt::Expr(lhs))}
 }
 fn parse_if_tail(&mut self)->Result<(Vec<(Expr,Vec<Stmt>)>,Vec<Stmt>),String>{
   let mut branches=Vec::new();self.expect_sym("(")?;let c=self.parse_expr(0)?;self.expect_sym(")")?;branches.push((c,self.parse_block()?));
   while self.eat_ident_kw("else"){if self.eat_ident_kw("if"){self.expect_sym("(")?;let c=self.parse_expr(0)?;self.expect_sym(")")?;branches.push((c,self.parse_block()?));}else{let b=self.parse_block()?;return Ok((branches,b));}}
   Err(self.err("if branch chain must end with else"))
 }
 pub fn eat_ident_kw(&mut self,k:&str)->bool{if matches!(&self.cur().kind,TokenKind::Ident(s) if s==k){self.bump();true}else{false}}
 pub fn parse_expr(&mut self,min:u8)->Result<Expr,String>{
   let mut lhs=match self.bump().kind{
    TokenKind::String(s)=>Expr::Literal(Value::String(s)),TokenKind::Number(n)=>Expr::Literal(serde_json::from_str(&n).map_err(|e|self.err(format!("invalid number: {e}")))?),
    TokenKind::Ident(s) if s=="true"=>Expr::Literal(Value::Bool(true)),TokenKind::Ident(s) if s=="false"=>Expr::Literal(Value::Bool(false)),TokenKind::Ident(s) if s=="null"=>Expr::Literal(Value::Null),
    TokenKind::Ident(s) if s=="if"=>{let (a,b)=self.parse_if_tail()?;Expr::Conditional(a,b)},TokenKind::Ident(s)=>Expr::Name(s),
    TokenKind::Symbol(s) if s=="!"||s=="-"=>Expr::Unary(s,Box::new(self.parse_expr(10)?)),
    TokenKind::Symbol(s) if s=="("=>{if self.eat_sym(")"){self.expect_sym("=>")?;Expr::Arrow(self.parse_block()?)}else{let first=self.parse_expr(0)?;if self.eat_sym(","){let mut args=vec![first];while !self.eat_sym(")"){args.push(self.parse_expr(0)?);if !self.eat_sym(","){self.expect_sym(")")?;break;}}self.expect_sym("=>")?;let _=args;return Err(self.err("arrow function parameters are not supported in expression context; use named func"));}self.expect_sym(")")?;first}},
    TokenKind::Symbol(s) if s=="["=>{let mut a=Vec::new();while !self.eat_sym("]"){a.push(self.parse_expr(0)?);if !self.eat_sym(","){self.expect_sym("]")?;break;}}Expr::Array(a)},
    TokenKind::Symbol(s) if s=="{"=>{let mut f=Vec::new();while !self.eat_sym("}"){let n=self.ident()?;self.expect_sym("=")?;let v=self.parse_expr(0)?;f.push((n,v));let next_field=matches!(&self.cur().kind,TokenKind::Ident(_))&&matches!(self.tokens.get(self.at+1).map(|t|&t.kind),Some(TokenKind::Symbol(x)) if x=="=");if !self.eat_sym(",")&&!self.sym("}")&&!next_field{return Err(self.err("expected object field separator"));}}Expr::Object(f)},
    x=>return Err(self.err(format!("expected expression, got {x:?}")))
   };
   loop {
    if 12>=min && self.eat_sym("."){let n=self.ident()?;lhs=Expr::Member(Box::new(lhs),n);continue;}
    if 12>=min && self.eat_sym("["){let idx=self.parse_expr(0)?;self.expect_sym("]")?;lhs=Expr::Index(Box::new(lhs),Box::new(idx));continue;}
    if 12>=min && self.eat_sym("("){let mut a=Vec::new();while !self.eat_sym(")"){a.push(self.parse_expr(0)?);if !self.eat_sym(","){self.expect_sym(")")?;break;}}lhs=Expr::Call(Box::new(lhs),a);continue;}
    let op=match &self.cur().kind{TokenKind::Symbol(s)=>s.as_str(),_=>""};let (prec,right)=match op{"||"=>(1,false),"&&"=>(2,false),"=="|"!="=>(3,false),">"|"<"|">="|"<="=>(4,false),"+"|"-"=>(5,false),"*"|"/"|"%"=>(6,false),_=>break};if prec<min{break;}let op=self.bump();let rhs=self.parse_expr(if right{prec}else{prec+1})?;let o=if let TokenKind::Symbol(s)=op.kind{s}else{unreachable!()};lhs=Expr::Binary(Box::new(lhs),o,Box::new(rhs));
   }Ok(lhs)
 }
}
