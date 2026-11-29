use std::collections::HashMap;
use serde_json::Value;
use crate::utils::rjs::eval::{validate_type, Evaluator};
use crate::utils::rjs::lexer::tokenize;
use crate::utils::rjs::syntax::Syntax;

pub struct Parser { syntax: Syntax, eval: Evaluator, seen_export: bool }
impl Parser {
    pub fn new(source: &str) -> Result<Self, String> {
        Ok(Self { syntax: Syntax::new(tokenize(source)?), eval: Evaluator::new(), seen_export: false })
    }
    pub fn parse<F>(&mut self, load: &mut F) -> Result<HashMap<String, Value>, String>
    where F: FnMut(&str) -> Result<HashMap<String, Value>, String> {
        let mut exports = HashMap::new();
        while !self.syntax.eof() {
            let keyword = self.syntax.ident()?;
            match keyword.as_str() {
                "import" => {
                    if self.seen_export { return Err(self.syntax.err("imports must appear before the first export")); }
                    self.syntax.expect_sym("{")?;
                    let mut names = Vec::new();
                    while !self.syntax.eat_sym("}") {
                        let source = self.syntax.ident()?;
                        let alias = if self.syntax.eat_ident_kw("as") { self.syntax.ident()? } else { source.clone() };
                        names.push((source, alias));
                        if !self.syntax.eat_sym(",") { self.syntax.expect_sym("}")?; break; }
                    }
                    if !self.syntax.eat_ident_kw("from") { return Err(self.syntax.err("expected 'from'")); }
                    let spec = self.syntax.string()?;
                    let imported = load(&spec)?;
                    let is_json = spec.to_ascii_lowercase().ends_with(".json");
                    for (source, alias) in names {
                        if is_json && source != "json" { return Err(self.syntax.err("JSON imports must use the fixed name 'json', for example json as conf")); }
                        if is_json && alias == "json" { return Err(self.syntax.err("JSON imports require an alias, for example json as conf")); }
                        let value = imported.get(&source).cloned().ok_or_else(|| self.syntax.err(format!("module '{spec}' does not export '{source}'")))?;
                        if self.eval.globals.contains_key(&alias) || self.eval.functions.contains_key(&alias) { return Err(self.syntax.err(format!("duplicate imported symbol '{alias}'"))); }
                        self.eval.globals.insert(alias, value);
                    }
                }
                "type" => {
                    let name = self.syntax.ident()?;
                    if self.eval.types.contains_key(&name) { return Err(self.syntax.err(format!("duplicate type '{name}'"))); }
                    self.syntax.expect_sym("=")?;
                    let ty = self.syntax.parse_type()?;
                    if !type_refs_known(&ty, &self.eval.types) { return Err(self.syntax.err(format!("type '{name}' references an unknown or forward type"))); }
                    self.eval.types.insert(name, ty);
                }
                "func" => {
                    let name = self.syntax.ident()?;
                    if self.eval.functions.contains_key(&name) || self.eval.globals.contains_key(&name) { return Err(self.syntax.err(format!("duplicate symbol '{name}'"))); }
                    let function = self.syntax.parse_function()?;
                    if function.params.iter().filter_map(|p|p.ty.as_ref()).any(|t|!type_refs_known(t,&self.eval.types)) { return Err(self.syntax.err(format!("function '{name}' uses an unknown or forward parameter type"))); }
                    self.eval.define_function(name, function);
                }
                "export" => {
                    self.seen_export = true;
                    let name = self.syntax.ident()?;
                    if exports.contains_key(&name) || self.eval.globals.contains_key(&name) || self.eval.functions.contains_key(&name) { return Err(self.syntax.err(format!("duplicate symbol '{name}'"))); }
                    let ty = if self.syntax.eat_sym(":") { Some(self.syntax.parse_type()?) } else { None };
                    let expr = self.syntax.parse_expr(0)?;
                    let value = self.eval.eval(&expr)?;
                    if let Some(ty) = ty {
                        if !validate_type(&value, &ty, &self.eval.types) { return Err(self.syntax.err(format!("export '{name}' does not match its declared type"))); }
                    }
                    if !value.is_object() { return Err(self.syntax.err(format!("export '{name}' must be an object"))); }
                    self.eval.globals.insert(name.clone(), value.clone());
                    exports.insert(name, value);
                }
                _ => {
                    // A top-level declaration without `export` is private to this module.
                    let name = keyword;
                    if self.eval.globals.contains_key(&name) || self.eval.functions.contains_key(&name) { return Err(self.syntax.err(format!("duplicate symbol '{name}'"))); }
                    let ty = if self.syntax.eat_sym(":") { Some(self.syntax.parse_type()?) } else { None };
                    self.syntax.expect_sym("=")?;
                    let expr = self.syntax.parse_expr(0)?;
                    let value = self.eval.eval(&expr)?;
                    if let Some(ty) = ty {
                        if !validate_type(&value, &ty, &self.eval.types) { return Err(self.syntax.err(format!("private value '{name}' does not match its declared type"))); }
                    }
                    self.eval.globals.insert(name, value);
                }
            }
            self.syntax.eat_sym(";");
        }
        Ok(exports)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(source: &str) -> HashMap<String, Value> {
        let mut p = Parser::new(source).unwrap();
        p.parse(&mut |_| Err("unexpected import".into())).unwrap()
    }
    #[test]
    fn private_top_level_values_are_not_exported_but_are_visible_locally() {
        let exports = parse("secret = { value = 42 } export main { answer = secret.value }");
        assert_eq!(exports["main"]["answer"], 42);
        assert_eq!(exports.len(), 1);
    }
    #[test]
    fn typed_objects_and_union_types_are_validated() {
        let exports = parse("type Item = { name:string, age:number } type Result = { introduction:string | null, content:Item[] } export main:Result { introduction = null, content = [{ name = \"A\", age = 18 }] }");
        assert_eq!(exports["main"]["content"][0]["age"], 18);
    }
    #[test]
    fn functions_if_else_and_return_work() {
        let exports = parse("func adult(age:number) { if (age > 18) { return true } else { return false } } export main { yes = adult(20), no = adult(16) }");
        assert_eq!(exports["main"]["yes"], true);
        assert_eq!(exports["main"]["no"], false);
    }
    #[test]
    fn loops_can_build_arrays_and_return_early() {
        let exports = parse("func values() { temp = [] for (i=0,i < 3,i++) { temp[i] = i } return temp } export main { values = values() }");
        assert_eq!(exports["main"]["values"], serde_json::json!([0,1,2]));
    }
    #[test]
    fn json_import_alias_binds_fixed_json_name() {
        let mut p=Parser::new("import { json as conf } from \"settings.json\" export main { region = conf.region }").unwrap();
        let exports=p.parse(&mut |s| { assert_eq!(s,"settings.json"); Ok(HashMap::from([("json".into(),serde_json::json!({"region":"JP"}))])) }).unwrap();
        assert_eq!(exports["main"]["region"],"JP");
    }
    #[test]
    fn functions_resolve_names_at_the_call_site_without_forward_references() {
        let exports = parse("func read() { return later } later = 9 export main { value = read() }");
        assert_eq!(exports["main"]["value"], 9);
        let mut p=Parser::new("func read() { return later } export main { value = read() } later = 9").unwrap();
        assert!(p.parse(&mut |_| Err("unexpected import".into())).is_err());
    }
    #[test]
    fn immediate_lambda_return_does_not_return_from_the_outer_function() {
        let exports = parse("func build() { flag = () => { if (true) { return true } else { return false } } return { flag = flag } } export main { value = build() }");
        assert_eq!(exports["main"]["value"]["flag"], true);
    }

    #[test]
    fn typed_and_variadic_function_parameters_are_checked() {
        let exports=parse("func collect(first:number,...rest:string) { return rest } export main { values = collect(1, \"a\", \"b\") }");
        assert_eq!(exports["main"]["values"],serde_json::json!(["a","b"]));
        let mut p=Parser::new("func collect(first:number) { return first } export main { value = collect(\"bad\") }").unwrap();
        assert!(p.parse(&mut |_| Err("unexpected import".into())).is_err());
    }
    #[test]
    fn functions_can_mutate_accessible_outer_objects() {
        let mut p=Parser::new("conf = { region = \"US\" } func set_region() { conf.region = \"JP\" return conf.region } export main { region = set_region(), final = conf.region }").unwrap();
        let exports=p.parse(&mut |_| Err("unexpected import".into())).unwrap();
        assert_eq!(exports["main"]["region"],"JP");
        assert_eq!(exports["main"]["final"],"JP");
    }
    #[test]
    fn else_if_chains_and_len_are_supported() {
        let exports=parse("func classify(n:number, items:array) { if (n > 10) { return items.len() } else if (n > 5) { return 2 } else { return 1 } } export main { large = classify(11,[1,2,3]), medium = classify(7,[]), small = classify(1,[]) }");
        assert_eq!(exports["main"]["large"],3);
        assert_eq!(exports["main"]["medium"],2);
        assert_eq!(exports["main"]["small"],1);
    }

    #[test]
    fn if_chain_requires_final_else() {
        let mut p=Parser::new("func f(x:number) { if (x > 1) { return true } } export main { x = 1 }").unwrap();
        assert!(p.parse(&mut |_| Err("unexpected import".into())).is_err());
    }
}

fn type_refs_known(ty: &crate::utils::rjs::ast::TypeExpr, known: &HashMap<String, crate::utils::rjs::ast::TypeExpr>) -> bool {
    use crate::utils::rjs::ast::TypeExpr;
    match ty {
        TypeExpr::Named(name) => matches!(name.as_str(), "string" | "number" | "bool" | "null" | "array" | "object" | "any") || known.contains_key(name),
        TypeExpr::Array(inner) => type_refs_known(inner, known),
        TypeExpr::Union(items) => items.iter().all(|item| type_refs_known(item, known)),
        TypeExpr::Object(fields) => fields.iter().all(|(_, item)| type_refs_known(item, known)),
    }
}
