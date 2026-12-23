"use strict";
// `.gv` → o XML interno equivalente, com um mapa de volta para o texto de origem.
//
// A extensão inteira (links, F12, diagnósticos) sabe ler XML. Em vez de ensinar
// cada provedor a ler o markup de blocos, o `.gv` é dessugarado aqui para o XML
// que ele significa — o mesmo que `src/gv.rs` entrega ao motor — e cada
// caractere do XML guarda o deslocamento do caractere do `.gv` de que veio. Um
// provedor que acha `salvar` em `on_click="salvar"` devolve um deslocamento do
// XML; `map[deslocamento]` é onde isso está no arquivo que a pessoa vê.
//
// É uma leitura **tolerante**, ao contrário da do motor: o arquivo está sendo
// digitado, quase sempre incompleto, e um `{` aberto ou um `nome =` sem valor não
// pode apagar os links do resto da tela. O que não se entende é pulado até a
// próxima linha. Quem manda no que é erro é o motor (`src/gv.rs`).

const { lerTipo } = require("./gv-types");

const IDENT = /[\p{L}\p{N}_-]/u;
const isIdent = (c) => c !== undefined && IDENT.test(c);
const isWs = (c) => c === " " || c === "\t" || c === "\n" || c === "\r";

class Parser {
  constructor(s) {
    this.s = s;
    this.i = 0;
    this.root = { tag: "", attrs: [], text: null, children: [] };
  }

  peek(n = 0) {
    return this.s[this.i + n];
  }

  starts(str) {
    return this.s.startsWith(str, this.i);
  }

  skipWs() {
    for (;;) {
      const c = this.peek();
      if (c === undefined) return;
      if (isWs(c)) this.i++;
      else if (this.starts("//")) {
        while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
      } else if (this.starts("/*")) {
        const e = this.s.indexOf("*/", this.i + 2);
        this.i = e < 0 ? this.s.length : e + 2;
      } else return;
    }
  }

  ident() {
    const off = this.i;
    while (isIdent(this.peek())) this.i++;
    return { text: this.s.slice(off, this.i), off };
  }

  skipInline() {
    while (this.peek() === " " || this.peek() === "\t") this.i++;
  }

  wordIs(w) {
    return this.starts(w) && !isIdent(this.s[this.i + w.length]);
  }

  /** `"…"` ou `"""…"""` → { raw, off (do 1º caractere do conteúdo), triple }. */
  string() {
    if (this.starts('"""')) {
      this.i += 3;
      const off = this.i;
      const e = this.s.indexOf('"""', off);
      const end = e < 0 ? this.s.length : e;
      this.i = e < 0 ? end : end + 3;
      return { raw: this.s.slice(off, end), off, triple: true };
    }
    this.i++;
    const off = this.i;
    while (this.i < this.s.length) {
      const c = this.s[this.i];
      if (c === "\\" && (this.s[this.i + 1] === '"' || this.s[this.i + 1] === "\\")) {
        this.i += 2;
        continue;
      }
      if (c === '"') break;
      this.i++;
    }
    const raw = this.s.slice(off, this.i);
    if (this.s[this.i] === '"') this.i++;
    return { raw, off, triple: false };
  }

  /** O `{ … }` de um `style` → o CSS; chaves em comentário ou string não contam. */
  cssBlock() {
    this.i++; // `{`
    const off = this.i;
    let depth = 0;
    while (this.i < this.s.length) {
      const c = this.s[this.i];
      if (this.starts("/*")) {
        const e = this.s.indexOf("*/", this.i + 2);
        this.i = e < 0 ? this.s.length : e + 2;
        continue;
      }
      if (this.starts("//")) {
        while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
        continue;
      }
      if (c === '"' || c === "'") {
        this.i++;
        while (this.i < this.s.length && this.s[this.i] !== c && this.s[this.i] !== "\n") {
          if (this.s[this.i] === "\\") this.i++;
          this.i++;
        }
      } else if (c === "{") depth++;
      else if (c === "}") {
        if (depth === 0) break;
        depth--;
      }
      this.i++;
    }
    const raw = this.s.slice(off, this.i);
    if (this.s[this.i] === "}") this.i++;
    return { raw, off, triple: true };
  }

  /** O `{ … }` de um `viewmodel` → o Luau; chaves em comentário, string ou colchete longo não contam. */
  luauBlock() {
    this.i++; // `{`
    const off = this.i;
    let depth = 0;
    const longo = (at) => {
      const m = /^\[(=*)\[/.exec(this.s.slice(at, at + 40));
      return m ? m[1].length : -1;
    };
    const fechaLongo = (from, n) => {
      const e = this.s.indexOf("]" + "=".repeat(n) + "]", from);
      return e < 0 ? this.s.length : e + n + 2;
    };
    while (this.i < this.s.length) {
      const c = this.s[this.i];
      if (this.starts("--")) {
        const n = longo(this.i + 2);
        if (n >= 0) {
          this.i = fechaLongo(this.i + 4 + n, n);
        } else {
          while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
        }
        continue;
      }
      if (c === "[" && longo(this.i) >= 0) {
        const n = longo(this.i);
        this.i = fechaLongo(this.i + 2 + n, n);
        continue;
      }
      if (c === '"' || c === "'" || c === "`") {
        this.i++;
        while (this.i < this.s.length && this.s[this.i] !== c) {
          if (this.s[this.i] === "\\") this.i++;
          this.i++;
        }
      } else if (c === "{") depth++;
      else if (c === "}") {
        if (depth === 0) break;
        depth--;
      }
      this.i++;
    }
    const raw = this.s.slice(off, this.i);
    if (this.s[this.i] === "}") this.i++;
    return { raw, off, triple: true };
  }

  /** O valor de um `nome =`: entre aspas, ou nu até o espaço, a `,` ou o `)`. */
  value() {
    const c = this.peek();
    if (c === '"') return { kind: "src", ...this.string() };
    // `l"""…"""`: o bloco de linhas; o `l` não faz parte do conteúdo.
    if (c === "l" && this.starts('l"""')) {
      this.i++;
      return { kind: "src", ...this.string() };
    }
    if (c === undefined || c === "," || c === ")") throw new Error("valor");
    // Nu: uma palavra (`salvar`, `fill`) ou uma expressão da 0.169
    // (`@a && !@b`, `f(@id, true)`, `@x ? "a" : "b"`, `@xs as s`). Vai até a
    // `,` ou o `)` de fora, pulando o que está entre aspas, `(…)` e `[…]`.
    const off = this.i;
    const end = this.exprEnd((d, depth) => depth === 0 && (d === "," || d === ")"));
    let fim = end;
    while (fim > off && isWs(this.s[fim - 1])) fim--;
    this.i = fim;
    return { kind: "src", raw: this.s.slice(off, fim), off, triple: true };
  }

  /**
   * Avança sobre uma expressão até `stop(caractere, profundidade)` dizer que
   * acabou, ou até o fim da linha fora de parênteses (a leitura é tolerante: um
   * parêntese por fechar não engole o arquivo). Devolve o índice do fim.
   */
  exprEnd(stop) {
    let depth = 0;
    while (this.i < this.s.length) {
      const d = this.s[this.i];
      if (depth === 0 && (d === "\n" || this.starts("//"))) break;
      if (stop(d, depth)) break;
      if (d === '"' || d === "'") {
        const q = d;
        this.i++;
        while (this.i < this.s.length && this.s[this.i] !== q && this.s[this.i] !== "\n") {
          if (this.s[this.i] === "\\") this.i++;
          this.i++;
        }
        if (this.s[this.i] === q) this.i++;
        continue;
      }
      if (d === "(" || d === "[") depth++;
      else if ((d === ")" || d === "]") && depth > 0) depth--;
      this.i++;
    }
    return this.i;
  }

  refName() {
    const off = this.i;
    for (;;) {
      const c = this.peek();
      const n = this.peek(1);
      if (c !== undefined && (/[\p{L}\p{N}_]/u.test(c) || (c === "." && n !== undefined && /[\p{L}\p{N}_]/u.test(n)))) this.i++;
      else break;
    }
    return { name: this.s.slice(off, this.i), off };
  }

  operand() {
    const c = this.peek();
    if (c === "@") {
      const at = this.i++;
      const braced = this.peek() === "{";
      if (braced) this.i++;
      const r = this.refName();
      if (braced && this.peek() === "}") this.i++;
      if (!r.name) throw new Error("ref");
      return { kind: "ref", name: r.name, off: r.off, at };
    }
    if (c === '"') return { kind: "src", ...this.string() };
    if (isIdent(c)) {
      const id = this.ident();
      return { kind: "src", raw: id.text, off: id.off, triple: true };
    }
    throw new Error("operando");
  }

  /** Atributos de um ramo `if`, já como { name, nameOff, v }. */
  condition(key, at) {
    const mk = (name, v) => ({ name, nameOff: at, v });
    const first = this.operand();
    this.skipInline();
    const asRef = (o) => {
      if (o.kind !== "ref") throw new Error("esquerda");
      return o;
    };
    if (this.wordIs("in")) {
      this.i += 2;
      this.skipInline();
      const target = asRef(this.operand());
      return [mk(key, target), mk("contains", first)];
    }
    if (this.wordIs("is")) {
      this.i += 2;
      this.skipInline();
      if (this.wordIs("empty")) this.i += 5;
      return [mk(key, asRef(first)), mk("empty", { kind: "lit", text: "true", off: at })];
    }
    const op = this.starts("==") ? "equals" : this.starts("!=") ? "not_equals" : null;
    if (op) {
      this.i += 2;
      this.skipInline();
      return [mk(key, asRef(first)), mk(op, this.operand())];
    }
    return [mk(key, asRef(first))];
  }

  /** Os atributos de `( nome = valor, … )` em `node` (o `(` sob o cursor). Tolerante: para no `)` ou numa linha que não se entende. */
  attrs(node) {
    this.i++; // `(`
    for (;;) {
      this.skipWs();
      const c = this.peek();
      if (c === undefined) return;
      if (c === ")") {
        this.i++;
        return;
      }
      if (c === ",") {
        this.i++;
        continue;
      }
      // Texto sem nome, primeiro da lista: `span("Olá, ")`, `a("o site", href = x)`.
      // O motor lê como `content = "…"` (src/gv.rs, `posicional`); sem isto o
      // leitor pulava a linha inteira e só o primeiro elemento dela existia.
      if (c === '"' || this.starts('l"""')) {
        const at = this.i;
        try {
          node.attrs.push({ name: "content", nameOff: at, v: this.value() });
        } catch (_) {
          // texto ainda por fechar: fica de fora
        }
        continue;
      }
      // Texto sem nome que é expressão: `text(@nome)`, `text(t("k"))`,
      // `text(!@x ? "a" : "b")`. O motor lê como `content = expr`.
      const call = isIdent(c) && /^[\p{L}_][\p{L}\p{N}_]*\(/u.test(this.s.slice(this.i, this.i + 40));
      if (c === "@" || c === "!" || c === "[" || c === "(" || call) {
        const at = this.i;
        try {
          node.attrs.push({ name: "content", nameOff: at, v: this.value() });
        } catch (_) {
          while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
        }
        continue;
      }
      if (!isIdent(c) && c !== ":") {
        // o que está sendo digitado: pula a linha e segue (um `{` ou `}` encerra)
        if (c === "{" || c === "}") return;
        while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
        continue;
      }
      // `:nome` é uma ligação: o `:` entra no nome, e o XML gerado o leva junto.
      const bound = c === ":";
      if (bound) this.i++;
      const w = this.ident();
      if (bound) {
        w.text = ":" + w.text;
        w.off -= 1;
      } else if (this.peek() === ":" && isIdent(this.peek(1))) {
        // `class:nome = expr` (classe condicional): o `:nome` faz parte do nome.
        this.i++;
        w.text += ":" + this.ident().text;
      }
      // `:class.ativa = expr`: a classe condicional da 0.170.
      if (w.text === ":class" && this.peek() === "." && isIdent(this.peek(1))) {
        this.i++;
        w.text += "." + this.ident().text;
      }
      this.skipWs();
      // um marcador (`else`, `component`): sem `= valor`, o mesmo que `nome=""`
      if (this.peek() === "," || this.peek() === ")") {
        node.attrs.push({ name: w.text, nameOff: w.off, v: { kind: "lit", text: "", off: w.off } });
        continue;
      }
      if (this.peek() !== "=") continue;
      this.i++;
      this.skipWs();
      try {
        const v = this.value();
        if (/^(?:class|[a-z_]+_class)$/.test(w.text) && v.raw.startsWith("[")) v.raw = listaDeClasses(v.raw);
        node.attrs.push({ name: w.text, nameOff: w.off, v });
      } catch (_) {
        // `nome =` sem valor ainda: o atributo fica de fora
      }
    }
  }

  /** O conteúdo de um bloco: os filhos de `node`, até o `}` (não consumido). */
  items(node, inBlock) {
    for (;;) {
      this.skipWs();
      const c = this.peek();
      if (c === undefined) return;
      if (c === "}") {
        if (inBlock) return;
        this.i++;
        continue;
      }
      const before = this.i;
      try {
        this.item(node);
      } catch (_) {
        // pula o resto da linha: o que está sendo digitado não entra
        while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
      }
      if (this.i === before) this.i++;
    }
  }

  block(node) {
    // `{` já visto
    this.i++;
    this.items(node, true);
    node.closeOff = this.i;
    if (this.peek() === "}") this.i++;
  }

  item(parent) {
    if (!isIdent(this.peek())) throw new Error("item");
    const w = this.ident();
    if (w.text === "type" && parent === this.root && this.tipo()) return;
    if ((parent.tag === "props" || parent.tag === "state") && this.anotada(parent, w)) return;
    if (this.peek() === ":") throw new Error("atributo fora dos parênteses");
    if (w.text === "if") return this.ifChain(parent, w.off);
    if (w.text === "each") return this.each(parent, w.off);
    if (w.text === "else") throw new Error("else");
    if (w.text === "match" || w.text === "computed") {
      const save = this.i;
      this.skipWs();
      if (w.text === "match" && this.peek() === "@") return this.matchChain(parent, w.off);
      if (w.text === "computed" && this.peek() === "{") return this.computed(parent, w.off);
      this.i = save;
    }
    this.element(parent, w);
  }

  /** `type X = T` e `type X from "…"`: o motor apaga, e aqui também. */
  tipo() {
    const m = /^[ \t]+[A-Za-z_]\w*[ \t]*(=|from\b[^\n]*)/.exec(this.s.slice(this.i, this.i + 400));
    if (!m) return false;
    this.i += m[0].length;
    if (m[1] === "=") {
      const r = lerTipo(this.s, this.i);
      if (r) this.i = r.fim;
      else while (this.i < this.s.length && this.s[this.i] !== "\n") this.i++;
    }
    return true;
  }

  /** `nome: T = padrão` em `props` e `state`: o `prop` que o motor gera. */
  anotada(parent, w) {
    const m = /^\s*:(?!:)/.exec(this.s.slice(this.i, this.i + 40));
    const r = m && lerTipo(this.s, this.i + m[0].length);
    if (!r) return false;
    this.i = r.fim;
    const lit = (name, text, off, map) => ({ name, nameOff: w.off, v: { kind: "lit", text, off, map } });
    const node = {
      tag: "prop",
      tagOff: w.off,
      attrs: [lit("name", w.text, w.off, true)],
      text: null,
      children: [],
      closeOff: this.i,
    };
    if (r.tipo.k === "nome" && /^(?:action|component)$/.test(r.tipo.nome)) {
      node.attrs.push(lit(r.tipo.nome === "component" ? "component" : "type", r.tipo.nome, w.off));
    }
    const save = this.i;
    this.skipWs();
    if (this.peek() === "=") {
      this.i++;
      this.skipWs();
      const off = this.i;
      const end = this.exprEnd((d, depth) => depth === 0 && (d === "," || d === "}"));
      const raw = this.s.slice(off, end).trimEnd();
      const aspas = /^"([^"]*)"$/.exec(raw);
      const v = { kind: "src", raw: aspas ? aspas[1] : raw, off: aspas ? off + 1 : off, triple: true };
      node.attrs.push({ name: "default", nameOff: w.off, v });
    } else {
      this.i = save;
      if (r.tipo.opcional) node.attrs.push(lit("default", "null", w.off));
    }
    node.closeOff = this.i;
    parent.children.push(node);
    this.skipInline();
    if (this.peek() === ",") this.i++;
    return true;
  }

  // `match @x { "a" { … } else { … } }`: a mesma cadeia de `template` do `if` —
  // o primeiro ramo carrega o sujeito, os seguintes o padrão.
  matchChain(parent, at) {
    const trecho = (fim) => {
      const start = this.i;
      const end = this.exprEnd(fim);
      let e = end;
      while (e > start && isWs(this.s[e - 1])) e--;
      this.i = end;
      return { kind: "src", raw: this.s.slice(start, e), off: start, triple: true };
    };
    const subject = trecho((d, depth) => depth === 0 && d === "{");
    if (this.peek() !== "{") return;
    this.i++;
    let first = true;
    for (;;) {
      this.skipWs();
      const c = this.peek();
      if (c === undefined) return;
      if (c === "}") {
        this.i++;
        return;
      }
      const l = this.i;
      let attr;
      if (this.wordIs("else")) {
        this.i += 4;
        attr = { name: "else", nameOff: l, v: { kind: "lit", text: "", off: l } };
      } else {
        const pattern = trecho((d, depth) => depth === 0 && (d === "{" || d === "}"));
        attr = { name: first ? "if" : "else_if", nameOff: l, v: first ? subject : pattern };
      }
      first = false;
      const node = { tag: "template", tagOff: l, attrs: [attr], text: null, children: [], closeOff: l };
      parent.children.push(node);
      this.skipWs();
      if (this.peek() === "{") this.block(node);
      if (this.i === l) this.i++;
    }
  }

  // `computed { nome = expr }`: cada entrada vira um `prop` dentro de `computed`.
  computed(parent, at) {
    const node = { tag: "computed", tagOff: at, attrs: [], text: null, children: [], closeOff: at };
    parent.children.push(node);
    this.i++;
    for (;;) {
      this.skipWs();
      const c = this.peek();
      if (c === undefined) return;
      if (c === "}") {
        node.closeOff = this.i;
        this.i++;
        return;
      }
      if (c === ",") {
        this.i++;
        continue;
      }
      if (!isIdent(c)) {
        this.i++;
        continue;
      }
      const id = this.ident();
      this.skipWs();
      if (this.peek() !== "=") continue;
      this.i++;
      this.skipWs();
      const start = this.i;
      const end = this.exprEnd((d, depth) => depth === 0 && (d === "," || d === "}"));
      let e = end;
      while (e > start && isWs(this.s[e - 1])) e--;
      this.i = end;
      node.children.push({
        tag: "prop",
        tagOff: id.off,
        attrs: [
          { name: "name", nameOff: id.off, v: { kind: "lit", text: id.text, off: id.off, map: true } },
          { name: "value", nameOff: id.off, v: { kind: "src", raw: this.s.slice(start, e), off: start, triple: true } },
        ],
        text: null,
        children: [],
        closeOff: e,
      });
    }
  }

  element(parent, w) {
    const node = {
      tag: w.text,
      tagOff: w.off,
      attrs: [],
      text: null,
      children: [],
      closeOff: this.i,
      rawTag: w.text === "script" || w.text === "style",
    };
    parent.children.push(node);
    let save = this.i;
    this.skipWs();
    if (this.peek() === "(") {
      this.attrs(node);
      node.closeOff = this.i;
      save = this.i;
      this.skipWs();
    }
    // `viewmodel { … }`: Luau normal num bloco, lido cru (`viewmodel(src = …)` é um elemento comum).
    if (w.text === "viewmodel" && node.attrs.length === 0 && this.peek() === "{") {
      node.rawTag = true;
      node.text = { ...this.luauBlock(), raw_body: true };
      node.closeOff = this.i;
      return;
    }
    // `style { … }`: o CSS vai num bloco, lido cru.
    if (w.text === "style" && this.peek() === "{") {
      node.text = { ...this.cssBlock(), raw_body: true };
      node.closeOff = this.i;
      return;
    }
    if (this.peek() === '"') {
      node.text = { ...this.string(), raw_body: node.rawTag };
      node.closeOff = this.i;
      save = this.i;
      this.skipWs();
    }
    if (this.peek() === "{") this.block(node);
    else this.i = save;
  }

  branch(parent, key, at) {
    const node = { tag: "template", tagOff: at, attrs: [], text: null, children: [], closeOff: at };
    parent.children.push(node);
    this.skipWs();
    // A forma simples (`@x`, `@x == "y"`, `"a" in @x`, `@x is empty`) vira os
    // atributos de sempre, que os provedores já sabem ligar. Qualquer outra
    // expressão (`@a && !@b`, `len(@x) > 2`) vai crua para o `if`.
    const start = this.i;
    let simple = null;
    try {
      simple = this.condition(key, at);
      this.skipWs();
      if (this.peek() !== "{") simple = null;
    } catch (_) {
      simple = null;
    }
    if (simple) node.attrs.push(...simple);
    else {
      this.i = start;
      const end = this.exprEnd((d, depth) => depth === 0 && d === "{");
      let fim = end;
      while (fim > start && isWs(this.s[fim - 1])) fim--;
      node.attrs.push({ name: key, nameOff: at, v: { kind: "src", raw: this.s.slice(start, fim), off: start, triple: true } });
      this.i = end;
    }
    this.skipWs();
    if (this.peek() === "{") this.block(node);
    return node;
  }

  ifChain(parent, at) {
    this.branch(parent, "if", at);
    for (;;) {
      const save = this.i;
      this.skipWs();
      if (!this.wordIs("else")) {
        this.i = save;
        return;
      }
      const l = this.i;
      this.i += 4;
      this.skipWs();
      if (this.wordIs("if")) {
        this.i += 2;
        this.branch(parent, "else_if", l);
        continue;
      }
      const node = { tag: "template", tagOff: l, attrs: [{ name: "else", nameOff: l, v: { kind: "lit", text: "", off: l } }], text: null, children: [], closeOff: l };
      parent.children.push(node);
      if (this.peek() === "{") this.block(node);
      return;
    }
  }

  each(parent, at) {
    this.skipWs();
    const items = this.operand();
    if (items.kind !== "ref") throw new Error("each");
    this.skipWs();
    if (!this.wordIs("as")) throw new Error("as");
    this.i += 2;
    this.skipWs();
    const v = this.ident();
    const node = {
      tag: "foreach",
      tagOff: at,
      attrs: [
        { name: "items", nameOff: at, v: { kind: "lit", text: items.name, off: items.off, map: true } },
        { name: "var", nameOff: at, v: { kind: "lit", text: v.text, off: v.off, map: true } },
      ],
      text: null,
      children: [],
      closeOff: at,
    };
    parent.children.push(node);
    this.skipWs();
    if (this.peek() === "(") {
      this.attrs(node);
      this.skipWs();
    }
    if (this.peek() === "{") this.block(node);
  }
}

/**
 * `[a, "b", @c]` → as palavras separadas por espaço, como o motor entrega
 * (`lista_de_itens`, src/gv.rs). A pontuação e os comentários viram espaço no
 * lugar, sem mudar o comprimento: cada nome continua no seu deslocamento.
 */
function listaDeClasses(raw) {
  return raw.replace(/\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|[\[\],"]/g, (m) => m.replace(/[^\n]/g, " "));
}

/**
 * O caminho que o motor lê na carga, antes de haver contexto: ali o `@` é o prefixo
 * de uma biblioteca de UI (`"@ui-kit/card.gv"`), não uma chave. Espelha
 * `caminho_de_carga` (src/gv.rs); o `src` de um `image` fica de fora, esse interpola.
 */
function caminhoDeCarga(tag, attr) {
  if (tag === "screen") return attr === "src";
  if (tag === "import" && attr === "path") return true;
  return /^(?:link|import|lazy_import|style)$/.test(tag) && /^(?:href|src|from)$/.test(attr);
}

// ── emissão ──────────────────────────────────────────────────────────────

class Out {
  constructor() {
    this.xml = [];
    this.map = [];
  }

  /** Cada caractere de `str` aponta para `off` (um ponto só). */
  at(str, off) {
    for (let i = 0; i < str.length; i++) {
      this.xml.push(str[i]);
      this.map.push(off);
    }
  }

  /** Cada caractere de `str` aponta para `off + posição` (1:1 com a fonte). */
  seq(str, off) {
    for (let k = 0; k < str.length; k++) {
      this.xml.push(str[k]);
      this.map.push(off + k);
    }
  }

  esc(ch, off, attr) {
    const e = ch === "&" ? "&amp;" : ch === "<" ? "&lt;" : ch === ">" ? "&gt;" : ch === '"' && attr ? "&quot;" : null;
    this.at(e || ch, off);
  }

  /**
   * O conteúdo de `src` (string do `.gv`), com `@x` → `{x}` e o escape de XML.
   * `literal` mantém o `@` como está (ver `caminhoDeCarga`).
   */
  src(v, attr, raw, literal) {
    const s = v.raw;
    for (let i = 0; i < s.length; i++) {
      const off = v.off + i;
      const c = s[i];
      if (raw) {
        this.at(c, off);
        continue;
      }
      if (c === "\\" && !v.triple && (s[i + 1] === '"' || s[i + 1] === "\\")) {
        i++;
        this.esc(s[i], v.off + i, attr);
        continue;
      }
      if (c !== "@" || literal) {
        this.esc(c, off, attr);
        continue;
      }
      const n = s[i + 1];
      if (n === "@") {
        this.at("@", off);
        i++;
      } else if (n === "{") {
        const e = s.indexOf("}", i + 2);
        if (e < 0) {
          this.at("@", off);
          continue;
        }
        this.at("{", off);
        for (let j = i + 2; j < e; j++) this.esc(s[j], v.off + j, attr);
        this.at("}", v.off + e);
        i = e;
      } else if (n !== undefined && /[\p{L}\p{N}_]/u.test(n)) {
        let j = i + 1;
        while (j < s.length && (/[\p{L}\p{N}_]/u.test(s[j]) || (s[j] === "." && j + 1 < s.length && /[\p{L}\p{N}_]/u.test(s[j + 1])))) j++;
        this.at("{", off);
        this.seq(s.slice(i + 1, j), v.off + i + 1);
        this.at("}", v.off + j);
        i = j - 1;
      } else this.at("@", off);
    }
  }

  attr(a, prevEnd, tag) {
    // o espaço aponta para o fim do que veio antes (o nome da tag, o valor
    // anterior): é aí que um provedor que mede `nameStart + nome.length` termina
    this.at(" ", prevEnd);
    this.seq(a.name, a.nameOff);
    // `="` aponta para onde o valor começa, para um provedor que mede
    // `attr.start - nome.length - 2` cair no início do nome
    const v = a.v;
    const startOff = v.off !== undefined ? v.off : a.nameOff;
    this.at('="', startOff);
    if (v.kind === "ref") {
      this.at("{", v.at);
      this.seq(v.name, v.off);
      this.at("}", v.off + v.name.length);
    } else if (v.kind === "lit") {
      if (v.map) this.seq(v.text, v.off);
      else this.at(v.text, v.off);
    } else this.src(v, true, false, !v.triple && caminhoDeCarga(tag, a.name));
    const endOff = v.kind === "src" ? v.off + v.raw.length : v.kind === "ref" ? v.off + v.name.length : (v.off || 0) + (v.text || "").length;
    this.at('"', endOff);
  }

  node(n) {
    this.at("<", n.tagOff);
    this.seq(n.tag, n.tagOff);
    let prevEnd = n.tagOff + n.tag.length;
    for (const a of n.attrs) {
      this.attr(a, prevEnd, n.tag);
      const v = a.v;
      prevEnd = v.kind === "src" ? v.off + v.raw.length : v.kind === "ref" ? v.off + v.name.length : (v.off || 0) + (v.text || "").length;
    }
    const rawTag = n.rawTag;
    if (!n.text && n.children.length === 0 && !rawTag) {
      this.at("/>", n.closeOff);
      return;
    }
    this.at(">", n.tagOff);
    if (n.text) this.src(n.text, false, rawTag);
    for (const c of n.children) this.node(c);
    this.at("</", n.closeOff);
    this.seq(n.tag, n.tagOff);
    this.at(">", n.closeOff);
  }
}

/**
 * `src` (um `.gv`) → `{ xml, map }`, com `map[i]` o deslocamento em `src` do
 * caractere `i` do `xml` (e `map[xml.length]` o fim de `src`).
 */
function toXml(src) {
  const p = new Parser(src);
  p.items(p.root, false);
  const out = new Out();
  for (const n of p.root.children) out.node(n);
  const map = Int32Array.from(out.map.concat([src.length]));
  return { xml: out.xml.join(""), map };
}

module.exports = { toXml };
