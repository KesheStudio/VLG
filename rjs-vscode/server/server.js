'use strict';
const {
  createConnection, TextDocuments, ProposedFeatures, DiagnosticSeverity,
  CompletionItemKind, MarkupKind, SymbolKind, Location, Range
} = require('vscode-languageserver/node');
const { TextDocument } = require('vscode-languageserver-textdocument');
const fs = require('fs');
const path = require('path');
const connection = createConnection(ProposedFeatures.all);
const documents = new TextDocuments(TextDocument);

const KEYWORDS = ['import','from','as','export','type','func','if','else','for','return','true','false','null','string','number','bool','array','object','any'];
const DOCS = {
  import:'导入 RJS 导出符号或 JSON。JSON 模块的默认符号名固定为 `json`，建议使用 `as` 设置别名。',
  export:'声明模块公开值。入口模块必须导出对象 `main`。不带 export 的顶层赋值为模块私有数据。',
  type:'声明结构类型。支持对象字段、联合类型（`string | null`）和数组类型（`Item[]`）。',
  func:'声明函数。支持位置参数、末尾可变参数 `...args`、return、if/else 和三段式 for。',
  if:'函数体内的条件分支。if 链必须以 else 结束。',
  else:'if 分支的后续分支，支持 else if。',
  for:'函数体内的三段式循环，例如 `for (i=0,i < 10,i++)`。',
  return:'立即结束当前函数并返回值。', array:'任意元素数组类型；`Type[]` 表示指定元素类型的数组。',
  string:'字符串类型。', number:'数值类型。', bool:'布尔类型。', object:'对象类型。', any:'任意类型，常用于非定类数组。'
};

function lex(text) {
  const tokens = [], errors = []; let i = 0;
  const add = (type, value, start, end) => tokens.push({ type, value, start, end });
  while (i < text.length) {
    const start = i, c = text[i], n = text[i + 1];
    if (/\s/.test(c)) { i++; continue; }
    if (c === '/' && n === '/') { i += 2; while (i < text.length && text[i] !== '\n') i++; continue; }
    if (c === '/' && n === '*') { i += 2; const end = text.indexOf('*/', i); if (end < 0) { errors.push([start, text.length, '未闭合的块注释']); break; } i = end + 2; continue; }
    if (c === '"') {
      i++; let closed = false;
      while (i < text.length) { if (text[i] === '\\') { i += 2; continue; } if (text[i++] === '"') { closed = true; break; } }
      if (!closed) errors.push([start, text.length, '未闭合的字符串']);
      add('string', text.slice(start, i), start, i); continue;
    }
    if (/[A-Za-z_$]/.test(c)) { i++; while (i < text.length && /[A-Za-z0-9_$-]/.test(text[i])) i++; add('id', text.slice(start, i), start, i); continue; }
    if (/[0-9]/.test(c)) {
      i++; while (i < text.length && /[0-9]/.test(text[i])) i++;
      if (text[i] === '.') { i++; while (i < text.length && /[0-9]/.test(text[i])) i++; }
      if (text[i] === 'e' || text[i] === 'E') { i++; if (text[i] === '+' || text[i] === '-') i++; while (i < text.length && /[0-9]/.test(text[i])) i++; }
      add('number', text.slice(start, i), start, i); continue;
    }
    const op = ['===','!==','==','!=','>=','<=','++','--','=>','&&','||','+=','-=','*=','/=','...'].find(x => text.startsWith(x, i));
    if (op) { i += op.length; add('op', op, start, i); continue; }
    if ('{}[](),.:;+-*/%><=!|'.includes(c)) { i++; add('punct', c, start, i); continue; }
    errors.push([i, i + 1, `无法识别的字符 '${c}'`]); i++;
  }
  tokens.push({ type: 'eof', value: '', start: text.length, end: text.length });
  return { tokens, errors };
}

function matchingDelimiter(tokens, start, open, close) {
  let depth = 0;
  for (let i = start; i < tokens.length; i++) {
    if (tokens[i].value === open) depth++;
    else if (tokens[i].value === close && --depth === 0) return i;
  }
  return -1;
}
function ifChainHasFinalElse(tokens, index) {
  let cursor = index + 1;
  if (tokens[cursor]?.value === '(') {
    const conditionEnd = matchingDelimiter(tokens, cursor, '(', ')');
    if (conditionEnd < 0) return false;
    cursor = conditionEnd + 1;
  }
  if (tokens[cursor]?.value !== '{') return false;
  let blockEnd = matchingDelimiter(tokens, cursor, '{', '}');
  if (blockEnd < 0) return false;
  cursor = blockEnd + 1;
  while (tokens[cursor]?.value === 'else') {
    cursor++;
    if (tokens[cursor]?.value === 'if') {
      cursor++;
      if (tokens[cursor]?.value === '(') {
        const conditionEnd = matchingDelimiter(tokens, cursor, '(', ')');
        if (conditionEnd < 0) return false;
        cursor = conditionEnd + 1;
      }
      if (tokens[cursor]?.value !== '{') return false;
      blockEnd = matchingDelimiter(tokens, cursor, '{', '}');
      if (blockEnd < 0) return false;
      cursor = blockEnd + 1;
      continue;
    }
    return tokens[cursor]?.value === '{' && matchingDelimiter(tokens, cursor, '{', '}') >= 0;
  }
  return false;
}

function validate(doc) {
  const source = doc.getText(), { tokens, errors } = lex(source), diagnostics = [];
  const diag = (a, b, message, severity = DiagnosticSeverity.Error) => diagnostics.push({
    range: { start: doc.positionAt(a), end: doc.positionAt(Math.max(a + 1, b)) }, message, severity, source: 'RJS'
  });
  errors.forEach(e => diag(...e));
  const pairs = { ')': '(', ']': '[', '}': '{' }, stack = [];
  for (const t of tokens) {
    if (['(', '[', '{'].includes(t.value)) stack.push(t);
    else if (pairs[t.value]) { const p = stack.pop(); if (!p || p.value !== pairs[t.value]) diag(t.start, t.end, `多余或不匹配的 '${t.value}'`); }
  }
  for (const t of stack) diag(t.start, t.end, `缺少 '${({ '(':')', '[':']', '{':'}' })[t.value]}'`);

  let brace = 0, paren = 0, seenExport = false;
  const imports = [], top = [];
  for (let i = 0; i < tokens.length - 1; i++) {
    const t = tokens[i];
    if (brace === 0 && paren === 0 && t.type === 'id') {
      if (t.value === 'import') {
        if (seenExport) diag(t.start, t.end, 'import 必须位于首个 export 之前');
        let j = i + 1; const names = [];
        if (tokens[j]?.value === '{') {
          j++;
          while (j < tokens.length && tokens[j].value !== '}') {
            if (tokens[j].type !== 'id') break;
            const imported = tokens[j++].value; let alias = imported;
            if (tokens[j]?.value === 'as') { j++; if (tokens[j]?.type !== 'id') break; alias = tokens[j++].value; }
            names.push({ imported, alias });
            if (tokens[j]?.value === ',') j++; else if (tokens[j]?.value !== '}') break;
          }
          if (tokens[j]?.value !== '}' || tokens[j + 1]?.value !== 'from' || tokens[j + 2]?.type !== 'string') {
            diag(t.start, (tokens[j + 2] || t).end, '导入语法：import { name [as alias] } from "path"');
          } else {
            const spec = tokens[j + 2].value.slice(1, -1);
            if (spec.endsWith('.json') && names.some(n => n.imported !== 'json')) diag(t.start, tokens[j + 2].end, 'JSON 文件只能导入默认符号 json，可使用 json as alias');
            if (spec.endsWith('.json') && names.some(n => n.alias === 'json')) diag(t.start, tokens[j + 2].end, 'JSON 导入必须使用别名，例如 json as conf');
            imports.push({ spec, names, start: t.start, end: tokens[j + 2].end });
          }
        } else diag(t.start, t.end, '导入语法：import { name [as alias] } from "path"');
      } else if (t.value === 'export') {
        seenExport = true;
        if (tokens[i + 1]?.type !== 'id') diag(t.start, t.end, 'export 后需要声明名称');
        else {
          top.push({ name: tokens[i + 1].value, kind: 'export', token: tokens[i + 1] });
          i++; // The exported name is part of this declaration, not a second top-level assignment.
        }
      } else if (['type', 'func'].includes(t.value)) {
        if (tokens[i + 1]?.type !== 'id') diag(t.start, t.end, `${t.value} 后需要声明名称`);
        else {
          top.push({ name: tokens[i + 1].value, kind: t.value, token: tokens[i + 1] });
          i++; // Prevent `type Name = ...` from being reclassified as private `Name = ...`.
          if (t.value === 'func' && tokens[i + 1]?.value === '(') {
            let j = i + 2;
            while (j < tokens.length && tokens[j].value !== ')') {
              if (tokens[j].value === '...') {
                const nextComma = tokens.slice(j + 1).findIndex(x => x.value === ',');
                const closeParen = tokens.slice(j + 1).findIndex(x => x.value === ')');
                if (nextComma >= 0 && (closeParen < 0 || nextComma < closeParen)) diag(tokens[j].start, tokens[j].end, '可变参数必须放在最后');
              }
              j++;
            }
          }
        }
      } else if (tokens[i + 1]?.value === '=') {
        top.push({ name: t.value, kind: 'private', token: t });
      }
    }
    if (t.value === '{') brace++; else if (t.value === '}') brace = Math.max(0, brace - 1);
    if (t.value === '(') paren++; else if (t.value === ')') paren = Math.max(0, paren - 1);
  }
  const seen = new Map();
  for (const item of top) {
    if (seen.has(item.name)) diag(item.token.start, item.token.end, `重复声明 '${item.name}'`);
    seen.set(item.name, item);
  }
  if (!top.some(x => x.kind === 'export' && x.name === 'main')) diag(0, Math.min(source.length, 1), '入口 RJS 文件必须 export main');
  for (const imp of imports) {
    const aliases = new Set();
    for (const n of imp.names) { if (aliases.has(n.alias)) diag(imp.start, imp.end, `导入别名 '${n.alias}' 重复`); aliases.add(n.alias); }
  }

  // Every if-chain must end in a final else branch.
  for (let i = 0; i < tokens.length - 1; i++) {
    if (tokens[i].value === 'if' && !ifChainHasFinalElse(tokens, i)) {
      diag(tokens[i].start, tokens[i].end, 'if 分支链必须包含最终 else 兜底', DiagnosticSeverity.Warning);
    }
  }
  return diagnostics;
}
function declarations(doc) {
  const { tokens } = lex(doc.getText()), result = []; let brace = 0, paren = 0;
  for (let i = 0; i < tokens.length - 1; i++) {
    const t = tokens[i];
    if (brace === 0 && paren === 0) {
      let item = null;
      if (['export','type','func'].includes(t.value) && tokens[i + 1]?.type === 'id') {
        const name = tokens[i + 1]; item = { name: name.value, token: name, kind: t.value === 'type' ? SymbolKind.Struct : t.value === 'func' ? SymbolKind.Function : SymbolKind.Object, category: t.value };
        i++; // The declaration name must not also appear as a private variable.
      } else if (t.type === 'id' && tokens[i + 1]?.value === '=') item = { name: t.value, token: t, kind: SymbolKind.Variable, category: 'private' };
      if (item) result.push({ ...item, range: { start: doc.positionAt(t.start), end: doc.positionAt(item.token.end) }, selectionRange: { start: doc.positionAt(item.token.start), end: doc.positionAt(item.token.end) } });
    }
    if (t.value === '{') brace++; else if (t.value === '}') brace = Math.max(0, brace - 1);
    if (t.value === '(') paren++; else if (t.value === ')') paren = Math.max(0, paren - 1);
  }
  return result;
}
function wordAt(doc, pos) {
  const text = doc.getText(), offset = doc.offsetAt(pos); let a = offset, b = offset;
  while (a > 0 && /[\w$-]/.test(text[a - 1])) a--;
  while (b < text.length && /[\w$-]/.test(text[b])) b++;
  return a === b ? null : { start: doc.positionAt(a), end: doc.positionAt(b) };
}
function importedDefinitions(doc) {
  const { tokens } = lex(doc.getText()), defs = [];
  for (let i = 0; i < tokens.length - 1; i++) if (tokens[i].value === 'import' && tokens[i + 1]?.value === '{') {
    let j = i + 2; const names = [];
    while (j < tokens.length && tokens[j].value !== '}') {
      if (tokens[j].type !== 'id') break;
      const imported = tokens[j++].value; let alias = imported;
      if (tokens[j]?.value === 'as') { j++; alias = tokens[j++]?.value; }
      names.push({ imported, alias }); if (tokens[j]?.value === ',') j++; else break;
    }
    const spec = tokens[j + 2]?.value;
    if (typeof spec === 'string') defs.push({ names, spec: spec.slice(1, -1) });
  }
  return defs;
}
function findDefinition(doc, word) {
  const local = declarations(doc).find(x => x.name === word && x.category !== 'private');
  if (local) return Location.create(doc.uri, local.selectionRange);
  const base = doc.uri.startsWith('file:') ? require('url').fileURLToPath(doc.uri) : null;
  if (!base) return null;
  for (const imp of importedDefinitions(doc)) {
    const binding = imp.names.find(x => x.alias === word); if (!binding) continue;
    const target = path.resolve(path.dirname(base), imp.spec);
    try {
      const text = fs.readFileSync(target, 'utf8');
      const td = TextDocument.create(require('url').pathToFileURL(target).toString(), 'rjs', 1, text);
      const decl = declarations(td).find(x => x.name === binding.imported && x.category === 'export');
      if (decl) return Location.create(td.uri, decl.selectionRange);
    } catch (_) { return null; }
  }
  return null;
}
connection.onInitialize(() => ({ capabilities: {
  textDocumentSync: 1,
  completionProvider: { triggerCharacters: ['.','{',' ','|',':'] },
  hoverProvider: true, documentSymbolProvider: true, definitionProvider: true
} }));
documents.onDidOpen(({ document }) => connection.sendDiagnostics({ uri: document.uri, diagnostics: validate(document) }));
documents.onDidChangeContent(({ document }) => connection.sendDiagnostics({ uri: document.uri, diagnostics: validate(document) }));
connection.onCompletion(({ textDocument }) => {
  const d = documents.get(textDocument.uri); if (!d) return [];
  const items = KEYWORDS.map(k => ({ label: k, kind: CompletionItemKind.Keyword, detail: DOCS[k] || 'RJS 关键字' }));
  for (const x of declarations(d)) items.push({ label: x.name, kind: x.kind, detail: x.category === 'private' ? '模块私有数据' : `当前文件 ${x.category} 声明` });
  for (const imp of importedDefinitions(d)) for (const n of imp.names) items.push({ label: n.alias, kind: CompletionItemKind.Reference, detail: `导入自 ${imp.spec}` });
  return items;
});
connection.onHover(({ textDocument, position }) => {
  const d = documents.get(textDocument.uri), r = d && wordAt(d, position); if (!r) return null;
  const word = d.getText(r), decl = declarations(d).find(x => x.name === word);
  if (DOCS[word]) return { contents: { kind: MarkupKind.Markdown, value: `**${word}**\n\n${DOCS[word]}` } };
  if (decl) return { contents: { kind: MarkupKind.Markdown, value: `**${word}**\n\n${decl.category === 'private' ? '模块私有数据' : `模块 ${decl.category} 声明`}` } };
  return null;
});
connection.onDocumentSymbol(({ textDocument }) => {
  const d = documents.get(textDocument.uri); if (!d) return [];
  return declarations(d).map(x => ({ name: x.name, kind: x.kind, range: x.range, selectionRange: x.selectionRange }));
});
connection.onDefinition(({ textDocument, position }) => {
  const d = documents.get(textDocument.uri), r = d && wordAt(d, position); if (!r) return null;
  const word = d.getText(r); const local = declarations(d).find(x => x.name === word);
  if (local) return Location.create(d.uri, local.selectionRange);
  return findDefinition(d, word);
});
connection.onRequest('rjs/validate', ({ uri }) => { const d = documents.get(uri); if (d) connection.sendDiagnostics({ uri, diagnostics: validate(d) }); return true; });
documents.listen(connection); connection.listen();
