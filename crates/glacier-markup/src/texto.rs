//! Passadas de texto antes do parse: o `script` e as diretivas nuas.

/// Splits a `script...` block out of an XML document, returning the
/// markup with the block removed and the script body (if any).
///
/// The script is stripped *before* XML parsing, so it may sit as a sibling of
/// the root element (it would otherwise make the document multi-rooted). The
/// markup parser ignores the script; its Lua body is interpreted at runtime by
/// `crate::luau::LuauComponent`.
///
/// O bloco é substituído por **tantas quebras de linha quantas ele ocupava**, em
/// vez de simplesmente sumir. Sem isso, todo o markup abaixo de um `script`
/// inline de 30 linhas subiria 30 linhas aos olhos do parser de XML — e um erro
/// na linha 80 sairia reportado como linha 50, que é pior do que não ter linha
/// nenhuma: manda o autor olhar para um trecho inocente.
pub fn strip_script(xml: &str) -> (String, Option<String>) {
    let Some(open_start) = find_script_open(xml) else {
        return (xml.to_string(), None);
    };
    // Find the end of the opening tag (supports `script` and `script(...)`).
    let Some(gt_rel) = xml[open_start..].find('>') else {
        return (xml.to_string(), None);
    };
    let body_start = open_start + gt_rel + 1;
    let lower_tail = xml[body_start..].to_ascii_lowercase();
    let Some(close_rel) = lower_tail.find("</script>") else {
        return (xml.to_string(), None);
    };

    let body_end = body_start + close_rel;
    let close_end = body_end + "</script>".len();
    let script = xml[body_start..body_end].to_string();

    let mut markup = String::with_capacity(xml.len());
    markup.push_str(&xml[..open_start]);
    for _ in 0..xml[open_start..close_end].matches('\n').count() {
        markup.push('\n');
    }
    markup.push_str(&xml[close_end..]);
    (markup, Some(script))
}

/// Índice do `<script` que abre o bloco de script — ignorando um citado dentro
/// de um comentário XML (`<!-- script -->`), que não é um bloco de verdade.
///
/// É a **única** definição de onde o bloco começa, e por isso é `pub(crate)`:
/// além do [`strip_script`] aqui, a camada Luau precisa exatamente da mesma
/// resposta (`crate::luau::extract_script`/`extract_script_src`). Enquanto ela
/// tinha uma varredura própria — um `find("<script")` cru, sem pular
/// comentários —, as duas discordavam: o parser de markup via o bloco certo e o
/// Luau via o do comentário, extraindo como código o texto entre a tag citada e
/// o `` de verdade. O sintoma era um erro de sintaxe Luau na linha 1,
/// sem relação visível com o comentário que o causou.
///
/// O índice vale tanto no texto original quanto no minúsculo: `to_ascii_lowercase`
/// só troca bytes ASCII, então nenhum deslocamento muda.
pub fn find_script_open(xml: &str) -> Option<usize> {
    let lower = xml.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<script").map(|i| from + i) {
        // Dentro de um comentário? Basta olhar para trás: se o `<!--` mais
        // recente ainda não foi fechado por um `-->`, estamos comentados.
        let before = &lower[..i];
        let open = before.rfind("<!--");
        let closed = open.is_none_or(|o| before[o..].contains("-->"));
        if closed {
            return Some(i);
        }
        from = i + 7;
    }
    None
}

/// Lê o atributo `lang="..."` da tag de abertura `script(...)`, se houver, em
/// minúsculas: `None` é Luau (o padrão, sem atributo). Só Luau existe — `"lua"` e
/// `"luau"` são aceitos; qualquer outro valor é recusado com erro claro por
/// [`script_lang_suportada`]. Usa
/// [`find_script_open`] — nunca um `find("<script")` cru —, então um
/// `lang="..."` citado dentro de um comentário XML não conta (mesma razão de
/// [`find_script_open`] existir: ver o doc dela).
pub fn script_lang(markup: &str) -> Option<String> {
    let open = find_script_open(markup)?;
    let lower = markup.to_ascii_lowercase();
    let gt = lower[open..].find('>')? + open;
    let tag = &markup[open..gt];
    let re = regex::Regex::new(r#"(?i)\blang\s*=\s*["']([^"']+)["']"#).ok()?;
    let raw = re
        .captures(tag)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_ascii_lowercase())?;
    Some(raw)
}

/// `Ok` se o `script` de `markup` é Luau (sem `lang`, `"lua"` ou `"luau"`); senão
/// o `lang` recusado. Um `lang="python"` não pode cair em Luau em silêncio: o
/// código rodaria como Luau e falharia de forma obscura.
pub fn script_lang_suportada(markup: &str) -> std::result::Result<(), String> {
    match script_lang(markup).as_deref() {
        None | Some("lua") | Some("luau") => Ok(()),
        Some(outro) => Err(format!(
            "script(lang = \"{outro}\") não é suportado: só Luau (sem `lang`, `lua` ou `luau`)"
        )),
    }
}

/// Normalizes bare directives like `else` (without value) inside XML tags
/// by rewriting them to `else=""` before XML parsing.
pub fn normalize_bare_directives(xml: &str) -> String {
    let mut result = String::with_capacity(xml.len());
    let mut in_tag = false;
    let mut in_comment = false;
    let mut quote_char = None;
    let chars: Vec<char> = xml.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if in_comment {
            // Check for end of comment "-->"
            if i + 2 < chars.len() && chars[i] == '-' && chars[i + 1] == '-' && chars[i + 2] == '>'
            {
                result.push('-');
                result.push('-');
                result.push('>');
                in_comment = false;
                i += 3;
            } else {
                result.push(chars[i]);
                i += 1;
            }
            continue;
        }

        // Check for start of comment "<!--"
        if i + 3 < chars.len()
            && chars[i] == '<'
            && chars[i + 1] == '!'
            && chars[i + 2] == '-'
            && chars[i + 3] == '-'
        {
            result.push_str("<!--");
            in_comment = true;
            i += 4;
            continue;
        }

        let c = chars[i];
        if !in_tag {
            if c == '<' {
                in_tag = true;
                quote_char = None;
            }
            result.push(c);
            i += 1;
        } else {
            // We are inside a tag
            if c == '>' {
                in_tag = false;
                result.push(c);
                i += 1;
            } else if let Some(q) = quote_char {
                if c == q {
                    quote_char = None;
                }
                result.push(c);
                i += 1;
            } else {
                // Not in quotes
                if c == '"' || c == '\'' {
                    quote_char = Some(c);
                    result.push(c);
                    i += 1;
                } else {
                    // Bare directives: an attribute name with no `="…"`
                    // value, rewritten to `name=""` so the XML parser
                    // accepts it. Longest word first so a shorter word that
                    // happens to be a PREFIX of a longer one (there isn't
                    // one today, but keep the invariant) never shadows it.
                    //
                    // `component` é o marcador de
                    // `prop(component, name = vazio)` (ver `PropDecl`).
                    const BARE_WORDS: &[&str] = &["not_empty", "component", "empty", "else"];

                    let mut matched_len = None;
                    let mut replaced_with = None;
                    let remaining_len = chars.len() - i;
                    for word in BARE_WORDS {
                        let len = word.len();
                        if remaining_len >= len {
                            let candidate: String = chars[i..i + len].iter().collect();
                            if candidate.eq_ignore_ascii_case(word) {
                                matched_len = Some(len);
                                replaced_with = Some(*word);
                                break;
                            }
                        }
                    }

                    // A longer attribute name that merely STARTS with one of
                    // `BARE_WORDS` (`else-if`, `not_empty_something`) must be
                    // left alone — only the bare word followed by a
                    // name-boundary char (whitespace, `=`, `>`, `/`) counts.
                    // Without this check, `else-if="…"` got rewritten into
                    // the invalid `else=""-if="…"` (the bug this comment
                    // fixes, found while adding `else-if` — ver
                    // `docs/plano-convergencia-templates-gui-webui.md` Fase 1
                    // item 2 no rustploy).
                    if let (Some(len), Some(_)) = (matched_len, replaced_with)
                        && i + len < chars.len()
                    {
                        let next_char = chars[i + len];
                        if next_char.is_ascii_alphanumeric() || next_char == '-' || next_char == '_'
                        {
                            matched_len = None;
                            replaced_with = None;
                        }
                    }

                    if let (Some(len), Some(word)) = (matched_len, replaced_with) {
                        // Check preceding character (must be whitespace for an attribute)
                        let preceded_ok = i > 0 && chars[i - 1].is_ascii_whitespace();

                        if preceded_ok {
                            // Check succeeding characters to see if it's followed by '='
                            let mut next_idx = i + len;
                            while next_idx < chars.len() && chars[next_idx].is_ascii_whitespace() {
                                next_idx += 1;
                            }
                            let is_followed_by_equals =
                                next_idx < chars.len() && chars[next_idx] == '=';

                            if !is_followed_by_equals {
                                // It is a bare attribute! Replace it.
                                result.push_str(word);
                                result.push_str("=\"\"");
                                i += len;
                                continue;
                            }
                        }
                    }

                    result.push(c);
                    i += 1;
                }
            }
        }
    }
    result
}
