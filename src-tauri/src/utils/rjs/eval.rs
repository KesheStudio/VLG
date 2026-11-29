use crate::utils::rjs::ast::{Expr, Function, Stmt, TypeExpr};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
pub struct FunctionDecl {
    pub function: Function,
}
pub struct Evaluator {
    pub globals: HashMap<String, Value>,
    pub scopes: Vec<HashMap<String, Value>>,
    pub functions: HashMap<String, FunctionDecl>,
    pub types: HashMap<String, TypeExpr>,
    active_visible: Vec<HashSet<String>>,
    active_callable: Vec<HashSet<String>>,
    function_depth: usize,
}
#[derive(Clone)]
struct Flow {
    value: Value,
    returned: bool,
}
impl Evaluator {
    pub fn new() -> Self {
        Self {
            globals: HashMap::new(),
            scopes: Vec::new(),
            functions: HashMap::new(),
            types: HashMap::new(),
            active_visible: Vec::new(),
            active_callable: Vec::new(),
            function_depth: 0,
        }
    }
    pub fn define_function(&mut self, name: String, function: Function) {
        self.functions.insert(name, FunctionDecl { function });
    }
    pub fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        Ok(self.eval_flow_expr(e)?.value)
    }
    fn eval_flow_expr(&mut self, e: &Expr) -> Result<Flow, String> {
        match e {
            Expr::Literal(v) => Ok(Flow {
                value: v.clone(),
                returned: false,
            }),
            Expr::Name(n) => Ok(Flow {
                value: self
                    .lookup(n)
                    .cloned()
                    .ok_or_else(|| format!("unknown or forward reference '{n}'"))?,
                returned: false,
            }),
            Expr::Member(a, n) => {
                let v = self.eval_flow_expr(a)?;
                if v.returned {
                    return Ok(v);
                };
                Ok(Flow {
                    value: v.value.get(n).cloned().ok_or_else(|| {
                        format!("member '{n}' does not exist or value is not an object")
                    })?,
                    returned: false,
                })
            }
            Expr::Index(a, i) => {
                let v = self.eval_flow_expr(a)?;
                let ix = self.eval_flow_expr(i)?;
                let n = ix
                    .value
                    .as_u64()
                    .ok_or("array index must be a non-negative integer")?
                    as usize;
                Ok(Flow {
                    value: v
                        .value
                        .as_array()
                        .and_then(|x| x.get(n))
                        .cloned()
                        .ok_or("array index is out of range")?,
                    returned: false,
                })
            }
            Expr::Array(items) => {
                let mut a = Vec::new();
                for x in items {
                    let v = self.eval_flow_expr(x)?;
                    if v.returned {
                        return Ok(v);
                    }
                    a.push(v.value);
                }
                Ok(Flow {
                    value: Value::Array(a),
                    returned: false,
                })
            }
            Expr::Object(fields) => {
                self.scopes.push(HashMap::new());
                let result = (|| {
                    let mut o = Map::new();
                    for (k, e) in fields {
                        let v = self.eval_flow_expr(e)?;
                        if v.returned {
                            return Ok(v);
                        }
                        if self.scopes.last().unwrap().contains_key(k) {
                            return Err(format!("duplicate field '{k}'"));
                        }
                        self.scopes
                            .last_mut()
                            .unwrap()
                            .insert(k.clone(), v.value.clone());
                        o.insert(k.clone(), v.value);
                    }
                    Ok(Flow {
                        value: Value::Object(o),
                        returned: false,
                    })
                })();
                self.scopes.pop();
                result
            }
            Expr::Arrow(body) => {
                self.scopes.push(HashMap::new());
                self.function_depth += 1;
                let f = self.exec_block(body);
                self.function_depth -= 1;
                self.scopes.pop();
                let f = f?;
                Ok(Flow {
                    value: f.value,
                    returned: false,
                })
            }
            Expr::Unary(op, a) => {
                let v = self.eval_flow_expr(a)?;
                let out = match op.as_str() {
                    "!" => Value::Bool(!truthy(&v.value)),
                    "-" => {
                        let n = v.value.as_f64().ok_or("unary '-' requires a number")?;
                        serde_json::Number::from_f64(-n)
                            .map(Value::Number)
                            .ok_or("invalid numeric result")?
                    }
                    _ => return Err(format!("unsupported unary operator {op}")),
                };
                Ok(Flow {
                    value: out,
                    returned: v.returned,
                })
            }
            Expr::Binary(a, op, b) => {
                let x = self.eval_flow_expr(a)?;
                if x.returned {
                    return Ok(x);
                }
                if op == "&&" && !truthy(&x.value) {
                    return Ok(Flow {
                        value: Value::Bool(false),
                        returned: false,
                    });
                }
                if op == "||" && truthy(&x.value) {
                    return Ok(Flow {
                        value: Value::Bool(true),
                        returned: false,
                    });
                }
                let y = self.eval_flow_expr(b)?;
                if y.returned {
                    return Ok(y);
                }
                Ok(Flow {
                    value: binary(&x.value, op, &y.value)?,
                    returned: false,
                })
            }
            Expr::Conditional(branches, otherwise) => {
                if self.function_depth == 0 {
                    return Err("if can only be used inside a function".into());
                }
                for (cond, body) in branches {
                    let c = self.eval_flow_expr(cond)?;
                    if truthy(&c.value) {
                        return self.exec_block(body);
                    }
                }
                self.exec_block(otherwise)
            }
            Expr::Call(target, args) => {
                if let Expr::Member(obj, method) = target.as_ref() {
                    if method == "len" {
                        let v = self.eval_flow_expr(obj)?;
                        if !args.is_empty() {
                            return Err("len() takes no arguments".into());
                        }
                        let n = if let Some(a) = v.value.as_array() {
                            a.len()
                        } else if let Some(s) = v.value.as_str() {
                            s.chars().count()
                        } else if let Some(o) = v.value.as_object() {
                            o.len()
                        } else {
                            return Err("len() requires an array, string, or object".into());
                        };
                        return Ok(Flow {
                            value: Value::Number(n.into()),
                            returned: false,
                        });
                    }
                }
                let name = if let Expr::Name(n) = target.as_ref() {
                    n
                } else {
                    return Err("only named functions can be called".into());
                };
                let decl = self
                    .functions
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("unknown function '{name}'"))?;
                if let Some(allowed) = self.active_callable.last() {
                    if !allowed.contains(name) {
                        return Err(format!(
                            "function '{name}' is not visible at this call point"
                        ));
                    }
                }
                let mut values = Vec::new();
                for a in args {
                    let v = self.eval_flow_expr(a)?;
                    if v.returned {
                        return Ok(v);
                    }
                    values.push(v.value);
                }
                let fixed = decl.function.params.iter().filter(|p| !p.variadic).count();
                let variadic = decl
                    .function
                    .params
                    .last()
                    .map(|p| p.variadic)
                    .unwrap_or(false);
                if (!variadic && values.len() != fixed) || (variadic && values.len() < fixed) {
                    return Err(format!(
                        "function '{name}' expects {}{} arguments, got {}",
                        fixed,
                        if variadic { " or more" } else { "" },
                        values.len()
                    ));
                }
                let mut scope = HashMap::new();
                let mut vi = 0;
                for p in &decl.function.params {
                    if p.variadic {
                        let rest = values[vi..].to_vec();
                        if let Some(t) = &p.ty {
                            if !rest.iter().all(|v| validate_type(v, t, &self.types)) {
                                return Err(format!(
                                    "variadic argument for '{}' does not match its declared type",
                                    p.name
                                ));
                            }
                        }
                        scope.insert(p.name.clone(), Value::Array(rest));
                        vi = values.len();
                    } else {
                        let v = values[vi].clone();
                        if let Some(t) = &p.ty {
                            if !validate_type(&v, t, &self.types) {
                                return Err(format!(
                                    "argument '{}' does not match its declared type",
                                    p.name
                                ));
                            }
                        }
                        scope.insert(p.name.clone(), v);
                        vi += 1;
                    }
                }
                let visible = self.globals.keys().cloned().collect::<HashSet<_>>();
                let callable = self.functions.keys().cloned().collect::<HashSet<_>>();
                self.scopes.push(scope);
                self.active_visible.push(visible);
                self.active_callable.push(callable);
                self.function_depth += 1;
                let result = self.exec_block(&decl.function.body);
                self.function_depth -= 1;
                self.active_callable.pop();
                self.active_visible.pop();
                self.scopes.pop();
                let result = result?;
                Ok(Flow {
                    value: result.value,
                    returned: false,
                })
            }
        }
    }
    fn exec_block(&mut self, body: &[Stmt]) -> Result<Flow, String> {
        let mut last = Value::Null;
        for s in body {
          let f = self.exec_stmt(s)?;
          if f.returned {
              return Ok(f);
          }
          last = f.value;
        }
        Ok(Flow {
            value: last,
            returned: false,
        })
    }
    fn exec_stmt(&mut self, s: &Stmt) -> Result<Flow, String> {
        match s {
            Stmt::Assign(n, e) => {
                let v = self.eval_flow_expr(e)?;
                if v.returned {
                    return Ok(v);
                }
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(n.clone(), v.value.clone());
                } else {
                    self.globals.insert(n.clone(), v.value.clone());
                }
                Ok(v)
            }
            Stmt::Set(target, e) => {
                let v = self.eval_flow_expr(e)?;
                if v.returned {
                    return Ok(v);
                }
                self.assign_path(target, v.value.clone())?;
                Ok(v)
            }
            Stmt::Expr(e) => self.eval_flow_expr(e),
            Stmt::Return(e) => {
                let v = if let Some(e) = e {
                    self.eval_flow_expr(e)?
                } else {
                    Flow {
                        value: Value::Null,
                        returned: false,
                    }
                };
                Ok(Flow {
                    value: v.value,
                    returned: true,
                })
            }
            Stmt::If(branches, otherwise) => {
                if self.function_depth == 0 {
                    return Err("if can only be used inside a function".into());
                }
                for (c, b) in branches {
                    let v = self.eval_flow_expr(c)?;
                    if truthy(&v.value) {
                        return self.exec_block(b);
                    }
                }
                self.exec_block(otherwise)
            }
            Stmt::For {
                name,
                start,
                condition,
                step,
                body,
            } => {
                if self.function_depth == 0 {
                    return Err("for can only be used inside a function".into());
                }
                let init = self.eval_flow_expr(start)?;
                let mut i = init
                    .value
                    .as_i64()
                    .ok_or("for initializer must be an integer")?;
                let mut scope = HashMap::new();
                scope.insert(name.clone(), Value::Number(i.into()));
                self.scopes.push(scope);
                let mut last = Value::Null;
                let mut iterations = 0usize;
                loop {
                    if iterations >= 1_000_000 {
                        return Err("for loop exceeded 1,000,000 iterations".into());
                    }
                    iterations += 1;
                    let c = self.eval_flow_expr(condition)?;
                    if !truthy(&c.value) {
                        break;
                    }
                    let f = self.exec_block(body)?;
                    if f.returned {
                        self.scopes.pop();
                        return Ok(f);
                    }
                    last = f.value;
                    i += *step;
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .insert(name.clone(), Value::Number(i.into()));
                }
                self.scopes.pop();
                Ok(Flow {
                    value: last,
                    returned: false,
                })
            }
        }
    }
    fn lookup(&self, n: &str) -> Option<&Value> {
        for s in self.scopes.iter().rev() {
            if let Some(v) = s.get(n) {
                return Some(v);
            }
        }
        if let Some(allowed) = self.active_visible.last() {
            if !allowed.contains(n) {
                return None;
            }
        }
        self.globals.get(n)
    }
    fn assign_path(&mut self, target: &Expr, value: Value) -> Result<(), String> {
        enum Access {
            Key(String),
            Index(usize),
        }
        fn collect(e: &Expr, out: &mut Vec<Access>, ev: &mut Evaluator) -> Result<String, String> {
            match e {
                Expr::Name(n) => Ok(n.clone()),
                Expr::Member(a, k) => {
                    let root = collect(a, out, ev)?;
                    out.push(Access::Key(k.clone()));
                    Ok(root)
                }
                Expr::Index(a, i) => {
                    let root = collect(a, out, ev)?;
                    let ix = ev.eval(i)?;
                    let n = ix
                        .as_u64()
                        .ok_or("array assignment index must be a non-negative integer")?
                        as usize;
                    out.push(Access::Index(n));
                    Ok(root)
                }
                _ => Err("assignment target must start with a variable".into()),
            }
        }
        let mut path = Vec::new();
        let root = collect(target, &mut path, self)?;
        let base = self
            .lookup_mut(&root)
            .ok_or_else(|| format!("unknown variable '{root}'"))?;
        let mut cur = base;
        for access in &path[..path.len().saturating_sub(1)] {
            cur = match access {
                Access::Key(k) => cur
                    .get_mut(k.as_str())
                    .ok_or_else(|| format!("assignment path '{k}' does not exist"))?,
                Access::Index(i) => cur
                    .as_array_mut()
                    .and_then(|a| a.get_mut(*i))
                    .ok_or("array assignment index is out of range")?,
            };
        }
        match path.last() {
            None => *cur = value,
            Some(Access::Key(k)) => {
                cur.as_object_mut()
                    .ok_or("assignment target is not an object")?
                    .insert(k.clone(), value);
            }
            Some(Access::Index(i)) => {
                let a = cur
                    .as_array_mut()
                    .ok_or("assignment target is not an array")?;
                if *i >= a.len() {
                    a.resize(*i + 1, Value::Null);
                }
                a[*i] = value;
            }
        }
        Ok(())
    }
    fn lookup_mut(&mut self, n: &str) -> Option<&mut Value> {
        for s in self.scopes.iter_mut().rev() {
            if s.contains_key(n) {
                return s.get_mut(n);
            }
        }
        self.globals.get_mut(n)
    }
}
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}
fn binary(a: &Value, op: &str, b: &Value) -> Result<Value, String> {
    match op {
        "==" => Ok(Value::Bool(a == b)),
        "!=" => Ok(Value::Bool(a != b)),
        "&&" => Ok(Value::Bool(truthy(a) && truthy(b))),
        "||" => Ok(Value::Bool(truthy(a) || truthy(b))),
        "+" if a.is_string() || b.is_string() => {
            Ok(Value::String(format!("{}{}", display(a), display(b))))
        }
        "+" | "-" | "*" | "/" | "%" | ">" | "<" | ">=" | "<=" => {
            let x = a.as_f64().ok_or("left operand must be numeric")?;
            let y = b.as_f64().ok_or("right operand must be numeric")?;
            match op {
                ">" => Ok(Value::Bool(x > y)),
                "<" => Ok(Value::Bool(x < y)),
                ">=" => Ok(Value::Bool(x >= y)),
                "<=" => Ok(Value::Bool(x <= y)),
                "/" if y == 0.0 => Err("division by zero".into()),
                _ => {
                    let n = match op {
                        "+" => x + y,
                        "-" => x - y,
                        "*" => x * y,
                        "/" => x / y,
                        "%" => x % y,
                        _ => unreachable!(),
                    };
                    serde_json::Number::from_f64(n)
                        .map(Value::Number)
                        .ok_or("invalid numeric result".into())
                }
            }
        }
        _ => Err(format!("unsupported operator '{op}'")),
    }
}
fn display(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        _ => v.to_string(),
    }
}
pub fn validate_type(v: &Value, t: &TypeExpr, types: &HashMap<String, TypeExpr>) -> bool {
    match t {
        TypeExpr::Union(ts) => ts.iter().any(|x| validate_type(v, x, types)),
        TypeExpr::Array(t) => v
            .as_array()
            .map(|a| a.iter().all(|x| validate_type(x, t, types)))
            .unwrap_or(false),
        TypeExpr::Object(fields) => v
            .as_object()
            .map(|o| {
                fields.iter().all(|(k, t)| {
                    o.get(k)
                        .map(|v| validate_type(v, t, types))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false),
        TypeExpr::Named(n) => match n.as_str() {
            "string" => v.is_string(),
            "number" => v.is_number(),
            "bool" => v.is_boolean(),
            "null" => v.is_null(),
            "array" => v.is_array(),
            "object" => v.is_object(),
            "any" => true,
            _ => types
                .get(n)
                .map(|t| validate_type(v, t, types))
                .unwrap_or(false),
        },
    }
}
