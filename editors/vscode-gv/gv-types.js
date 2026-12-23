"use strict";
// Os tipos de um `.gv` (`type`, `props` e `state` com `nome: T`) para o hover, o F12 e
// o completar de `@s.campo`. É uma leitura tolerante, como a do `gv-shadow.js`: o que não
// se entende fica sem tipo. Quem acusa é o `glacier check` (`src/gv/tipagem.rs`).

const NOME = /[A-Za-z_]\w*/y;

/** Comentários viram espaço, no mesmo comprimento. */
function semComentarios(src, luau) {
  const re = luau
    ? /--\[(=*)\[[\s\S]*?\]\1\]|--[^\n]*|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'/g
    : /\/\*[\s\S]*?\*\/|\/\/[^\n]*|"""[\s\S]*?"""|"(?:\\.|[^"\\\n])*"/g;
  return src.replace(re, (m) =>
    m[0] === '"' || m[0] === "'" ? m : m.replace(/[^\n]/g, " ")
  );
}

/**
 * Um tipo a partir de `s[i]`: `{ tipo, fim }`, ou `null`. O tipo é
 * `{ k: "nome"|"lista"|"objeto"|"mapa"|"uniao", … , opcional }`.
 */
function lerTipo(s, i) {
  const ws = (p) => {
    while (p < s.length && /\s/.test(s[p])) p++;
    return p;
  };
  const nome = (p) => {
    NOME.lastIndex = p;
    const m = NOME.exec(s);
    return m ? m[0] : null;
  };
  const um = (p) => {
    p = ws(p);
    let tipo;
    if (s[p] === '"') {
      const e = s.indexOf('"', p + 1);
      if (e < 0) return null;
      tipo = { k: "uniao", casos: [s.slice(p + 1, e)] };
      p = e + 1;
    } else if (s[p] === "{") {
      p = ws(p + 1);
      if (s[p] === "[") {
        const e = s.indexOf("]", p);
        const dois = e < 0 ? -1 : ws(e + 1);
        if (dois < 0 || s[dois] !== ":") return null;
        const r = lerTipo(s, dois + 1);
        if (!r) return null;
        tipo = { k: "mapa", item: r.tipo };
        p = ws(r.fim);
      } else {
        const n = nome(p);
        if (s[p] !== "}" && !(n && s[ws(p + n.length)] === ":")) {
          const r = lerTipo(s, p);
          if (!r) return null;
          tipo = { k: "lista", item: r.tipo };
          p = ws(r.fim);
        } else {
          const campos = [];
          while (s[p] !== "}") {
            const c = nome(p);
            const dois = c ? ws(p + c.length) : -1;
            if (!c || s[dois] !== ":") return null;
            const r = lerTipo(s, dois + 1);
            if (!r) return null;
            campos.push({ nome: c, off: p, tipo: r.tipo });
            p = ws(r.fim);
            if (s[p] === "," || s[p] === ";") p = ws(p + 1);
          }
          tipo = { k: "objeto", campos };
        }
      }
      if (s[p] !== "}") return null;
      p++;
    } else {
      const n = nome(p);
      if (!n) return null;
      p += n.length;
      let inteiro = n;
      const depois = s[p] === "." ? nome(p + 1) : null;
      if (depois) {
        inteiro += "." + depois;
        p += depois.length + 1;
      }
      tipo = { k: "nome", nome: inteiro };
    }
    if (s[p] === "?") {
      tipo.opcional = true;
      p++;
    }
    return { tipo, fim: p };
  };
  let r = um(i);
  if (!r) return null;
  const partes = [r.tipo];
  for (;;) {
    const p = ws(r.fim);
    if (s[p] !== "|") break;
    const mais = um(p + 1);
    if (!mais) return null;
    partes.push(mais.tipo);
    r = mais;
  }
  if (partes.length === 1) return r;
  if (!partes.every((t) => t.k === "uniao")) return { tipo: { k: "nome", nome: "any" }, fim: r.fim };
  return { tipo: { k: "uniao", casos: partes.flatMap((t) => t.casos) }, fim: r.fim };
}

/** O tipo por escrito, como no `.gv`. */
function mostra(t) {
  const o = t.opcional ? "?" : "";
  if (t.k === "nome") return t.nome + o;
  if (t.k === "lista") return `{${mostra(t.item)}}${o}`;
  if (t.k === "mapa") return `{ [string]: ${mostra(t.item)} }${o}`;
  if (t.k === "uniao") return t.casos.map((c) => `"${c}"`).join(" | ") + o;
  return `{ ${t.campos.map((c) => `${c.nome}: ${mostra(c.tipo)}`).join(", ")} }${o}`;
}

/** Os `type` de um módulo Luau: nome → `{ off, tipo }`. */
function tiposDoLuau(src) {
  const s = semComentarios(src, true);
  const out = new Map();
  const re = /^[ \t]*(?:export[ \t]+)?type[ \t]+([A-Za-z_]\w*)[ \t]*=/gm;
  let m;
  while ((m = re.exec(s)) !== null) {
    const r = lerTipo(s, re.lastIndex);
    out.set(m[1], { off: m.index + m[0].indexOf(m[1], m[0].indexOf("type") + 4), tipo: r && r.tipo });
  }
  return out;
}

/** Onde fecha a chave aberta em `s[abre]`. */
function fecha(s, abre) {
  let prof = 0;
  for (let i = abre; i < s.length; i++) {
    if (s[i] === '"') {
      const e = s.indexOf('"', i + 1);
      if (e < 0) return s.length;
      i = e;
    } else if (s[i] === "{") prof++;
    else if (s[i] === "}" && --prof === 0) return i;
  }
  return s.length;
}

/** `src` de um `.gv` → os `type`, os nomes de `props`/`state`/ViewModel e os `each`. */
function ler(src) {
  const s = semComentarios(src, false);
  const tipos = new Map();
  const nomes = [];
  let m;
  const type = /^[ \t]*type[ \t]+([A-Za-z_]\w*)[ \t]*(=|from[ \t]*"([^"\n]*)")/gm;
  while ((m = type.exec(s)) !== null) {
    const off = m.index + m[0].indexOf(m[1], m[0].indexOf("type") + 4);
    if (m[3] !== undefined) tipos.set(m[1], { off, de: m[3] });
    else {
      const r = lerTipo(s, type.lastIndex);
      tipos.set(m[1], { off, tipo: r && r.tipo });
    }
  }
  // Os `component` do arquivo: um nome só vale dentro do dele.
  const donos = [];
  const comp = /(?<![\w@.:])component\s*(?:\([^)]*\)\s*)?\{/g;
  while ((m = comp.exec(s)) !== null) {
    const abre = m.index + m[0].length - 1;
    donos.push({ ini: m.index, fim: fecha(s, abre) });
  }
  const dono = (off) => donos.filter((d) => off > d.ini && off < d.fim).pop() || { ini: 0, fim: s.length };
  const bloco = /(?<![\w@.:])(props|state)\s*\{/g;
  while ((m = bloco.exec(s)) !== null) {
    const abre = m.index + m[0].length - 1;
    const fim = fecha(s, abre);
    const { ini: de, fim: ate } = dono(m.index);
    const entrada = /([A-Za-z_]\w*)\s*:(?!:)/y;
    let p = abre + 1;
    while (p < fim) {
      entrada.lastIndex = p;
      const e = /[\w.@:=]/.test(s[p - 1] || "") ? null : entrada.exec(s);
      const r = e && lerTipo(s, entrada.lastIndex);
      if (r) {
        nomes.push({ nome: e[1], off: p, tipo: r.tipo, de, ate });
        p = r.fim;
        // O padrão: pula até a próxima linha ou `,`.
        while (p < fim && s[p] !== "\n" && s[p] !== ",") p++;
      }
      p++;
    }
  }
  const vm = /(?<![\w@.:])viewmodel\s*\{/.exec(s);
  if (vm) {
    // O corpo é Luau: comentário e colchete são outros, então relê do original.
    const corpo = semComentarios(src.slice(vm.index), true);
    const abre = /\bstate\s*=\s*\{/.exec(corpo);
    const fim = abre ? fecha(corpo, abre.index + abre[0].length - 1) : 0;
    const campo = /([A-Za-z_]\w*)\s*=[^=\n][^\n]*?::/g;
    campo.lastIndex = abre ? abre.index + abre[0].length : 0;
    const { ini: de, fim: ate } = dono(vm.index);
    while (abre && (m = campo.exec(corpo)) !== null && m.index < fim) {
      const r = lerTipo(corpo, campo.lastIndex);
      if (!r) continue;
      nomes.push({ nome: m[1], off: vm.index + m.index, tipo: r.tipo, de, ate, luau: true });
      campo.lastIndex = r.fim;
    }
  }
  const each = /@([A-Za-z_][\w.]*)\s+as\s+([A-Za-z_]\w*)/g;
  while ((m = each.exec(s)) !== null) {
    const off = m.index + m[0].length - m[2].length;
    nomes.push({ nome: m[2], off, lista: m[1], de: m.index, ate: dono(m.index).fim });
  }
  return { src, tipos, nomes };
}

/**
 * O que `caminho` (`s.nome`) é, lido em `off` do arquivo `lido`. `modulo(href, tipo)`
 * devolve `{ arquivo, src }` de um caminho relativo ao `.gv` (`require` em Luau).
 * Devolve `{ tipo, arquivo, off, amb }` (`arquivo` ausente = o próprio `.gv`), ou `null`.
 */
function resolve(lido, caminho, off, modulo, fundo = 0) {
  if (fundo > 8) return null;
  const partes = caminho.split(".");
  const cand = lido.nomes.filter((n) => n.nome === partes[0] && off >= n.de && off <= n.ate);
  // O laço mais próximo ganha da declaração; entre declarações, a de dentro.
  const decl = cand.sort((a, b) => (b.lista ? 1 : 0) - (a.lista ? 1 : 0) || b.de - a.de)[0];
  if (!decl) return null;
  const casa = { tipos: lido.tipos, src: lido.src, luau: false };
  let aqui;
  if (decl.lista) {
    const l = resolve(lido, decl.lista, decl.off - decl.nome.length, modulo, fundo + 1);
    const abre = l && l.tipo && abreTipo(l.tipo, l.amb, modulo);
    const item = abre && abre.tipo.k === "lista" ? abre.tipo.item : null;
    aqui = { tipo: item, amb: abre && abre.amb, off: decl.off };
  } else {
    const amb = decl.luau ? { tipos: tiposDoLuau(lido.src), src: lido.src, luau: true } : casa;
    aqui = { tipo: decl.tipo, amb, off: decl.off };
  }
  for (const seg of partes.slice(1)) {
    const a = aqui.tipo && abreTipo(aqui.tipo, aqui.amb, modulo);
    if (!a) return null;
    if (a.tipo.k === "mapa" || (a.tipo.k === "lista" && /^\d+$/.test(seg))) {
      aqui = { tipo: a.tipo.item, amb: a.amb, off: aqui.off, arquivo: aqui.arquivo };
      continue;
    }
    const c = a.tipo.k === "objeto" && a.tipo.campos.find((x) => x.nome === seg);
    if (!c) return null;
    aqui = { tipo: c.tipo, amb: a.amb, off: c.off, arquivo: a.amb.arquivo };
  }
  return aqui;
}

/** Segue os nomes até a forma: `Servico` → `{ id: number, … }`, com o arquivo dela. */
function abreTipo(tipo, amb, modulo) {
  for (let i = 0; i < 16; i++) {
    if (!tipo) return null;
    if (tipo.k !== "nome") return { tipo, amb };
    const d = declaracao(tipo.nome, amb, modulo);
    if (!d || !d.tipo) return null;
    tipo = d.tipo;
    amb = d.amb;
  }
  return null;
}

/** Onde o tipo `nome` foi declarado: `{ tipo, amb, off }`, com `amb.arquivo` se é outro. */
function declaracao(nome, amb, modulo) {
  const [local, membro] = nome.split(".");
  let alvo = nome;
  let href = null;
  if (membro) {
    const re = new RegExp(`\\blocal\\s+${local}\\s*=\\s*require\\s*\\(?\\s*["']([^"']+)["']`);
    const m = amb.luau && re.exec(amb.src);
    if (!m) return null;
    href = m[1];
    alvo = membro;
  } else {
    const d = amb.tipos.get(nome);
    if (!d) return null;
    if (d.de === undefined) return { tipo: d.tipo, amb, off: d.off };
    href = d.de;
  }
  const outro = modulo(href, amb.arquivo);
  if (!outro) return null;
  const novo = { tipos: tiposDoLuau(outro.src), src: outro.src, luau: true, arquivo: outro.arquivo };
  const d = novo.tipos.get(alvo);
  return d ? { tipo: d.tipo, amb: novo, off: d.off } : null;
}

/** Os campos que cabem depois de `@caminho.`, em `off`. */
function campos(lido, caminho, off, modulo) {
  const r = resolve(lido, caminho, off, modulo);
  const a = r && r.tipo && abreTipo(r.tipo, r.amb, modulo);
  return a && a.tipo.k === "objeto" ? a.tipo.campos : [];
}

/** Os nomes que `@` alcança em `off`, sem repetir. */
function nomesEm(lido, off) {
  const out = new Map();
  for (const n of lido.nomes) if (off >= n.de && off <= n.ate) out.set(n.nome, n);
  return [...out.values()];
}

module.exports = { ler, lerTipo, mostra, resolve, abreTipo, declaracao, campos, nomesEm };
