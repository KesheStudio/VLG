#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind { Ident(String), String(String), Number(String), Symbol(String), End }
#[derive(Debug, Clone)]
pub struct Token { pub kind: TokenKind, pub offset: usize }

pub fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let b = source.as_bytes(); let mut i = 0usize; let mut out = Vec::new();
    while i < b.len() {
        if b[i].is_ascii_whitespace() { i += 1; continue; }
        if i + 1 < b.len() && b[i] == b'/' && b[i+1] == b'/' { i += 2; while i < b.len() && b[i] != b'\n' { i += 1; } continue; }
        if i + 1 < b.len() && b[i] == b'/' && b[i+1] == b'*' {
            let start=i; i+=2; let mut closed=false;
            while i+1 < b.len() { if b[i]==b'*' && b[i+1]==b'/' { i+=2; closed=true; break; } i+=1; }
            if !closed { return Err(format!("RJS parse error at byte {start}: unterminated block comment")); } continue;
        }
        let start=i; let c=b[i];
        if c==b'"' {
            i+=1; let mut s=String::new(); let mut closed=false;
            while i<b.len() { let x=b[i]; i+=1; match x {
                b'"' => {closed=true; break}, b'\\' => { if i>=b.len(){break} let e=b[i]; i+=1; match e { b'"'=>s.push('"'),b'\\'=>s.push('\\'),b'n'=>s.push('\n'),b'r'=>s.push('\r'),b't'=>s.push('\t'),b'0'=>s.push('\0'),_=>return Err(format!("RJS parse error at byte {}: unsupported string escape",i-1)) } },
                0..=127 => s.push(x as char), _ => { let tail=std::str::from_utf8(&b[i-1..]).map_err(|e|format!("invalid UTF-8 string: {e}"))?; let ch=tail.chars().next().ok_or("invalid UTF-8")?; i=i-1+ch.len_utf8(); s.push(ch); }
            }}
            if !closed { return Err(format!("RJS parse error at byte {start}: unterminated string")); }
            out.push(Token{kind:TokenKind::String(s),offset:start}); continue;
        }
        if c.is_ascii_digit() {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() { i += 1; }
            if i < b.len() && b[i] == b'.' { i += 1; while i < b.len() && b[i].is_ascii_digit() { i += 1; } }
            if i < b.len() && matches!(b[i], b'e' | b'E') { i += 1; if i < b.len() && matches!(b[i], b'+' | b'-') { i += 1; } let exp=i; while i < b.len() && b[i].is_ascii_digit() { i += 1; } if exp == i { return Err(format!("RJS parse error at byte {start}: invalid number exponent")); } }
            let n=&source[start..i]; let _:serde_json::Number=serde_json::from_str(n).map_err(|_|format!("RJS parse error at byte {start}: invalid number '{n}'"))?;
            out.push(Token{kind:TokenKind::Number(n.to_string()),offset:start}); continue;
        }
        if c.is_ascii_alphabetic() || c==b'_' || c==b'$' {
            i+=1; while i<b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i],b'_'|b'$'|b'-')) { i+=1; }
            out.push(Token{kind:TokenKind::Ident(source[start..i].to_string()),offset:start}); continue;
        }
        let rest=&source[i..]; let op=["...","=>","==","!=",">=","<=","&&","||","++","--","+=","-=","*=","/=","**"] .iter().find(|x|rest.starts_with(**x));
        if let Some(op)=op { i+=op.len(); out.push(Token{kind:TokenKind::Symbol(op.to_string()),offset:start}); continue; }
        if b"{}[](),.:;=+-*/%!<>|".contains(&c) { i+=1; out.push(Token{kind:TokenKind::Symbol((c as char).to_string()),offset:start}); continue; }
        return Err(format!("RJS parse error at byte {start}: unexpected character '{}'",c as char));
    }
    out.push(Token{kind:TokenKind::End,offset:source.len()}); Ok(out)
}
