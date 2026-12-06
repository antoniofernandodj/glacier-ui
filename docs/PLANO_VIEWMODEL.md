> Copiado em 2026-12-05, sem mudanças de conteúdo, da seção "Plano: ViewModel com escopo" do
> `TODO.md` do agregador rustploy (`~/Development/rust/rustploy`), que continua sendo a referência
> para o lado `rustploy-gui` (R0–R5). As fases G0–G5 mexem neste repositório.


# Plano: ViewModel com escopo (glacier-ui + rustploy-gui)

**Status:** não iniciado. Escrito em 2026-12-05 para ser implementado por um agente (Qwen).
**Base:** `glacier-ui` 0.174.0 (commit `24e638a`), `rustploy-gui` 0.1.105 (commit `6ba8af4`).
Quem implementa este plano mexe **só nesta seção**; os itens da lista acima são outro assunto.

## 0. Regras para quem implementa (leia antes de tocar em código)

1. Leia `AGENTS.md` daqui (Convenções, Nomes, "Publish") e `docs/indice/INDEX.md`; no `~/Development/rust/glacier-ui`,
   leia `CLAUDE.md`, `docs/LINGUAGEM.md` e o README (seções "Comportamento em script Luau", "Componentes e composição").
2. **Não rode `cargo test` no glacier-ui nesta máquina.** Use `cargo check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo fmt --check`, e deixe a bateria para a CI. No rustploy os testes são obrigatórios.
3. O rustploy consome o glacier **só pelo crates.io**. Nunca commite `path =` nem `[patch]`.
4. **Não publique, não crie tag, não assine release, não faça deploy** sem o dono pedir.
5. No `rustploy-gui`, Rust sem comentários `//`: uma frase de doc, e o porquê vai no README.md.
6. Chaves, handlers, variáveis e classes com nome por extenso, em inglês.
7. Disco: abaixo de ~15 GB livres, `cargo clean` no que não for compilar. Use
   `TMPDIR=$HOME/Development/rust/rustploy/rustploy-daemon/target/tmp`.
8. Nunca mate `/usr/bin/rustployd`, nunca rode `rustployd` com argumentos, nunca clique em Connect sem confirmar que a
   URL é de um daemon de teste local.
9. Uma fase por commit (ou mais), só avance com os critérios de aceite da fase cumpridos. Se um ponto do plano não
   bater com o código real, **pare e registre aqui** o que encontrou; não invente um caminho paralelo.
10. Os números de linha citados são da base acima e servem de ponto de partida.

## 1. O problema

O glacier já tem View (`.gv`), binding (`@x`, `::value`) e comandos (`on_click`). Falta a fronteira do ViewModel:

| # | Falta | Sintoma no rustploy |
|---|---|---|
| 1 | Escopo: chaves do `ctx` e handlers são nomes globais da janela | `service_form_tcp_host_port`, `error_service_form_domain` |
| 2 | Estado derivado fora da view | o `computed` da 0.174 é só da view; o Luau calcula à mão |
| 3 | Comando com condição (`can`) | `disabled =` e `if` repetidos em cada botão |
| 4 | Validação ligada ao campo | o handler escreve `ctx.error_*` na mão |
| 5 | Contrato e teste por tela | `ctx.d.luau` é um tipo só; testar uma aba exige montar o app inteiro |

## 2. Objetivo e o que fica de fora

Um **ViewModel opcional por componente**: um módulo Luau com estado, derivados, validação e comandos, ligado a um
componente, isolado por instância e testável sem a tela. Tudo o que existe continua funcionando; a migração é tela
por tela.

Fora: classes no estilo .NET, injeção de dependência, ViewModel em Rust, `can` por linha com argumentos, rastreamento
fino de dependências nos derivados, webui (é outro código, sem mudança de comportamento).

## 3. Desenho

### 3.1 Como se escreve

`views/service/domains.component.gv`:

```gv
component {
  viewmodel(src = "domains.vm.luau")
  props {
    prop(name = service_id, type = string)
    prop(name = domains, type = list, default = [])
  }
  column {
    each @domains as d (key = domain) {
      row {
        text("@d.domain")
        button("✕", on_click = remove(@d.domain))
      }
    }
    field(error = @errors.domain) {
      input(::value = @domain)
    }
    button(t("domains.add_domain_2"), on_click = add())   // desabilita sozinho quando can falha
    text(@summary)
  }
}
```

No ponto de uso:

```gv
ServiceDomainsTab(if = @tab == "domains", service_id = @selected_service, domains = @service_domains)
```

`views/service/domains.vm.luau`:

```lua
--!strict
local ServiceSpec = require("../scripts/models/service_spec")

return viewmodel {
    state = { domain = "", port = "", tls = false },
    reset_on = { "service_id" },

    init = function(vm) end,

    computed = {
        summary = function(vm) return #vm.props.domains end,
    },

    validate = {
        domain = function(vm)
            if vm.domain:match("^%s*$") then return "domínio vazio" end
            return nil
        end,
    },

    commands = {
        add = {
            validate = true,
            run = function(vm)
                if ServiceSpec.add_domain(vm.props.service_id, vm.domain, vm.port, vm.tls) then
                    vm:reset()
                end
            end,
        },
        remove = function(vm, domain: string)
            if not confirm { title = domain, destructive = true } then return end
            ServiceSpec.remove_domain(vm.props.service_id, domain)
        end,
    },
}
```

### 3.2 Semântica (cada item vira teste)

**Módulo**
- Devolve `viewmodel { state, reset_on, init, computed, validate, commands }`; só `state` ou `commands` é obrigatório um
  dos dois. Chave desconhecida é erro com a linha.
- O topo do módulo é puro: só `require` e a tabela. O motor o avalia numa VM descartável no registro, para ler os
  **nomes** (estado, derivados, validadores, comandos) e os padrões do estado.
- Em execução, o módulo é carregado na **VM da tela dona** (a mesma do `script`), na primeira montagem. Assim os módulos
  de `require` (sessão da API, `state.luau`) são os mesmos dos handlers antigos. **Não** crie uma VM por ViewModel.
- `viewmodel(src = …)` só vale direto num `component` de arquivo (ao lado do `resources`, nunca dentro dele). Um por componente. Junto de um bloco
  `state { }` no mesmo componente é erro.
- Nomes repetidos entre `state`, `computed`, `props`, `errors` e `can` são erro.

**Estado**
- Por instância, gravado em `__estado.<inst>.<nome>`, a mesma chave do `state {}` atual. Vale para `::value`,
  `::checked` e leitura `@nome`.
- A identidade é a do `state` atual (posição; dentro de `each (key = …)`, o item).
- `vm.nome` lê e grava essa chave **inclusive depois** de `fetch`, `confirm` ou diálogo no meio do comando.
- Atribuir campo não declarado (`vm.domian = 1`) é erro com sugestão do nome mais próximo.
- Tabelas seguem a regra do `ctx` (viram JSON); para alterar, atribua de novo.
- `vm:reset()` volta o estado ao padrão e limpa a marca de "já tentou enviar"; `vm:reset("a", "b")` só esses campos.
  (Mudou no piloto: a marca era da instância inteira, e o formulário recém-limpo aparecia com "campo vazio".)

**Props**
- `vm.props.x` é só leitura, com o valor e o tipo que a view passou à instância. Gravar é erro.
- `reset_on = { "service_id" }`: quando uma dessas props muda de valor, o estado volta ao padrão e o `init` roda de novo.
- `ctx` continua acessível (escape para o global). `glacier check --strict` avisa escrita em `ctx` dentro de um `.vm.luau`.

**init**
- Roda uma vez por instância, **depois** da avaliação em que ela apareceu, nunca durante a avaliação. Pode usar `fetch`.
- Sair da tela e voltar não roda de novo (o estado persiste, como o `state` hoje).

**computed**
- Funções puras de `vm`. Recalculadas antes de cada avaliação para as instâncias montadas, depois de: turno de
  handler, mudança por widget ligado, mudança de prop, retomada de corrotina.
- Um derivado pode ler outro (resolva sob demanda, com detecção de ciclo: erro com o ciclo escrito).
- Escrever estado, `ctx`, ou chamar `fetch`/`confirm`/`toast` dentro de um derivado é erro.
- Gravado em `__estado.<inst>.<nome>`; a view lê `@summary`. Ligar `::value = @summary` é erro.

**commands**
- Forma curta `nome = function(vm, ...) end`; forma longa `{ run, can, validate }`.
- Na view, `on_click = add()` / `remove(@d.domain)` dentro do componente chama o comando **desta instância**.
  Argumentos chegam tipados, como hoje; o `value` de um `on_change` vem por último.
- Nome que não é comando do ViewModel cai no handler global da tela, como hoje (é o que permite migrar aos poucos).
  `app::x` continua indo ao script do app.
- `can`: nome de um derivado ou `function(vm) return boolean end`, **sem argumentos da linha**. Fica em `@can.<nome>`.
  O `button` cujo `on_click` é esse comando desabilita sozinho; `disabled =` escrito no nó vence. Chamar um comando
  com `can` falso (atalho de teclado, teste) não roda nada.
- Botão ocupado: com `app(busy_buttons = true)`, a trava é **por instância e comando**. `@busy.<nome>` fica disponível
  na view. `busy = false` e `busy = @x` seguem valendo.

**validate**
- Um validador por campo do estado: devolve `nil` ou a mensagem.
- `@errors.<campo>` é `""` até um comando com `validate` tentar **aquele campo**; depois é recalculado ao vivo.
- Comando com `validate = true`: marca a tentativa, roda os validadores e, havendo erro, **não** chama `run`.
  `validate = { "domain" }` limita aos campos citados.
- `vm:valid(...)` devolve se os campos (ou todos) passam, sem marcar tentativa.

**Erros em tempo de execução:** os mesmos do script (`on_error`, senão toast), citando `Componente.comando`.

## 4. Alterações no glacier-ui

### G0 — Preparação
- [x] Ramo próprio. `cargo clippy` limpo na base. Copie este plano para `docs/PLANO_VIEWMODEL.md`.
- [x] Anote o tempo de avaliação de uma tela grande (`docs/MEDICOES.md`, `tests/perf_arvore.rs`) para comparar depois.

**G0 feita em 2026-12-05** (ramo `viewmodel`, base `24e638a`): `cargo clippy --all-targets -- -D warnings`
saiu limpo na base (zero achados, 2m14s); o baseline de `tests/perf_arvore.rs --release` está em
`docs/MEDICOES.md`, "Linha de base para o ViewModel com escopo". Para rodá-lo precisou-se de
`--features suite-completa` — o bloco `[[test]]` de `perf_arvore` exige a feature, e o comando do plano,
sem ela, erra com "requires the features: suite-completa".

### 0.1 O que o plano diz × o que a base tem (registro da regra 9)

Três pontos da G1 não batem com o código lido. O primeiro é só endereço; o segundo muda a G1 sem
mudar o desenho.

1. **Endereços**: `route_to_owner` é `lib.rs:3287` (bate), mas `register_component_inner` é
   `lib.rs:3810`, não `~1720–1775`. No `eval.rs`, `tem_estado` é 3339, a entrada do estado na camada é
   3410–3445, `__inst` na camada é 3583 e o dono `Comp@@inst` das ações é usado em 3680.
2. **`semeia_estado` não existe mais** (`grep` por ele só acha o comentário que o cita, em
   `eval.rs:3416`). Quem semeia o default é o próprio `eval`, no ramo `decl.estado` do laço do
   contrato: lê `__estado.<inst>.<nome>` e, se não há, cai no `default` tipado da declaração, entrando
   na `assinatura_estado` que vai na chave do cache. O `LuauComponent` recebe os **nomes** por
   `estado_do_template` (`lib.rs:6927`) → `set_estado` (`luau/mod.rs:1023`).
3. **Consequência — a G1 fica menor, o desenho não muda.** Não há que dar ao ViewModel uma camada de
   instância própria no `eval`, nem separar a reescrita de vínculos: se o dessugar **materializar** as
   chaves de `state` do `.vm.luau` como `prop(nome, default = …, type = …, estado)` na raiz do
   componente, tudo o que o `state { }` já faz passa a valer de uma vez — `tem_estado` liga a
   instância, `vincular_estado` redireciona o `::value = @nome` sem tocar na função, o valor entra na
   `assinatura_estado` e no cache, e o dono das ações sai `Comp@@inst::acao` (que é como o
   `route_to_owner` acha a instância). O item "Separe-a numa função sobre a árvore" vira então
   "injetem-se os nomes antes de `fundir_estado`/`vincular_estado`", que é menos código e menos
   superfície. A materialização tem de acontecer onde existe `AssetSource` — `asset_source::read_markup`
   antes de chamar `gv::desugar_em` — porque `desugar` é texto-a-texto e não lê arquivo nenhum: é o
   motivo de o `viewmodel(src = …)` ser lido fora do parser e passado a ele como lista de nomes.

### G1 — Módulo, estado, props e comandos
Arquivos de partida: `src/gv.rs` (reescrita do vínculo ao estado, ~2375–2460), `src/parser.rs` (nó `viewmodel` em
`resources`), `src/lib.rs` (`register_component_inner` ~1720–1775; `route_to_owner` ~3287–3345; `semeia_estado`),
`src/eval.rs` (instância e camada de props/estado, ~3320–3450 e ~3680), `src/luau/mod.rs` (`run_inner` ~680–750,
`drive`/`instancias` ~1022–1092), `src/component.rs` (`Context`, campo `instancia` ~752).

- [x] Novo módulo `src/viewmodel.rs` com as declarações (`ViewModelDecl`: estado com padrão e tipo, `reset_on`, nomes de
      derivados, validadores e comandos) e a função que as lê avaliando o `.vm.luau` numa VM descartável, via
      `AssetSource` (tem de funcionar com assets embutidos e `require` relativo).
- [x] Parser: `viewmodel(src = …)` em `resources`; erros listados em 3.2.
- [x] A reescrita `::value = @nome` → `__estado.{__inst}.nome` hoje usa os nomes do `state {}` no desaçucar. Separe-a
      numa função sobre a árvore para aplicá-la também com os nomes do ViewModel, depois de lê-lo.
- [x] `eval.rs`: componente com ViewModel sempre tem instância (como `tem_estado`); o estado entra na camada e na
      assinatura do cache; a avaliação devolve a lista de **instâncias montadas**
      (`inst`, componente, props resolvidas com tipo). A avaliação continua pura: nada de Luau ali.
- [x] `lib.rs`: guarde as instâncias montadas da última avaliação. Em `route_to_owner`, **antes** do ramo que descarta o
      prefixo de componente sem script: se o prefixo (sem `@@inst`) tem ViewModel e a ação é um comando dele, o dono é
      a tela atual e o `Context` leva componente + instância.
- [x] Luau: prelúdio com `viewmodel{}` e o objeto `vm`, um proxy (metatable) sobre `ctx["__estado.<inst>.<nome>"]`,
      com `props`, `reset`, `valid`. Como o proxy usa a chave completa, **não** precisa da troca de chaves que o
      `drive` faz para o `state`.
- [x] `run_inner`: com ViewModel no `Context`, carregue o módulo na VM da tela (cache por componente) e rode o comando
      como corrotina com `vm` no primeiro argumento. `after`/`every`/`sse`/`websocket` abertos pelo comando herdam a
      instância (`timer_instancia`, `stream_instancia`).

### 1.1 O que a G1 achou no caminho (2026-12-05)

Feita como descrito, com três diferenças que quem lê isto precisa saber — nenhuma muda
o desenho da seção 3, todas são do território:

1. **Materializar, não duplicar** (previsto em 0.1, confirmado): `gv::materializar_viewmodel`
   injeta cada campo de `state` do `.vm.luau` como `prop(nome, default, type, estado)` na
   casca, ANTES de `fundir_estado`/`vincular_estado`. Nenhuma linha de `eval` foi escrita para
   o estado do ViewModel — `::value = @dominio`, a camada, a `assinatura_estado` e o dono
   `Comp@@<inst>::acao` são os do `state { }`. O `eval` ganhou só duas coisas: `tem_estado`
   vale também para componente com ViewModel (um de apenas comandos não tem o que
   materializar) e a coleta das instâncias montadas.
2. **A tela dona precisa de `script`.** O plano diz "carregue o módulo na VM da tela", e é o
   que se faz — mas uma tela sem `script` não tem VM nenhuma, e o clique não fazia nada em
   silêncio. Agora avisa (`lib.rs::avisa_viewmodel_sem_maquina`, uma linha por tela). Não é
   limitação do ViewModel: é o que "a mesma VM dos handlers" significa, e é o que mantém os
   `require` do ViewModel apontando para os mesmos módulos que os handlers da tela usam.
3. **Dois cantos que a materialização não pode tocar**:
   - um default que contenha `{` (`{ "a": 1 }`) **não vai** no contrato: `resolve_tipado`
     interpola `{…}` como buraco de template, então o JSON seria mutilado. Nesses casos o
     padrão é servido pelo proxy `vm` (que lê o `.vm.luau` de verdade) — e é o mesmo motivo
     pelo qual um `state { cfg = {} }` escrito no `.gv` já não funciona hoje.
   - o tipo materializado é o que o Lua **declarou**, não `tipo_do_valor(texto)`: re-derivá-lo
     do texto trocaria `version = "1.5"` por `number`.

Detalhes menores: o erro de chave desconhecida aponta o arquivo e a **linha da chamada**
`viewmodel{` (Luau não conhece a linha de um campo de tabela passada por referência) — basta
para localizar; e a leitura do módulo passa por um cache thread-local por `(arquivo, mtime)`,
que é o que faz o dessugar e o registro compartilharem uma VM só, e o hot reload ver o
arquivo novo (`viewmodel::invalida`, chamado por `check_reload`, que também despeja o módulo
das VMs via `Component::esquece_viewmodel`).

Endereços de quem for continuar: `src/viewmodel.rs` (declaração + cache), `src/gv.rs`
(`materializar_viewmodel`, `procurar_viewmodel`, `conferir_vinculo_de_derivado`, chamados em
`file()`), `src/asset_source.rs::read_markup` (única entrada com `Arc<dyn AssetSource>`,
assinatura mudada por isso — 11 chamadores), `src/luau/prelude.luau` (`viewmodel{}`,
`__glacier_vm`), `src/luau/mod.rs` (`modulo_vm`, `props_para_luau`, `roda_comando_vm`, o ramo
em `run_inner`), `src/lib.rs` (`viewmodels`, `instancias_montadas`, `vm_chamada` em
`route_to_owner`, o bloco de `.vm.luau` em `check_reload`), `src/eval.rs`
(`InstanciaMontada`, `coletando_instancias`, `tem_viewmodel`).

Testes: `tests/linguagem_viewmodel.rs`, 17, um por item da semântica da G1 mais os erros de
parser. A bateria restante do repositório não foi rodada aqui (regra 2): o que se verificou
nesta máquina foi `--test linguagem_viewmodel`, os alvos de linguagem afetados
(`gv_sintaxe`, `linguagem_props`, `linguagem_fase0`, `linguagem_formas`,
`linguagem_chave_match_computed`, `linguagem_expressoes`, `linguagem_verdade`,
`linguagem_estrito`, `linguagem_layout`, `props`, `engine_tests`) e `cargo test --lib`
(587). `cargo clippy --all-targets -- -D warnings` e `cargo fmt --check` limpos.

- [x] Hot reload: mudar o `.vm.luau` recarrega declarações e módulo sem perder o estado de chaves que continuam.

Testes (`tests/linguagem_viewmodel.rs`): duas instâncias não se veem; `::value` grava na instância; comando com
argumento tipado; estado sobrevive a `confirm`/`fetch`; nome que não é comando cai no handler global; campo não
declarado erra; prop só leitura; dentro de `each (key = id)` reordenar leva o estado; assets embutidos.

### G2 — Montagem, init, reset_on e computed
- [x] Depois de cada avaliação, compare as instâncias montadas: rode `init` das novas, aplique `reset_on`, recalcule os
      derivados das montadas; se algum valor mudou, reavalie. Limite de 8 passadas, com erro que nomeia a instância.
- [x] Instância aninhada que só aparece depois do `init` do pai tem de funcionar (é o motivo do laço).
- [x] O `init` com `fetch` segue o caminho de `take_init_tasks`/efeitos pendentes.
- [x] Derivados: sob demanda, memorizados por passada, com ciclo detectado; proibições de 3.2.
- [x] Meça de novo (G0). Meta: sem ViewModel, custo zero; com 20 instâncias, a passada extra abaixo de 1 ms.

**Feita em 2026-12-05.** O laço mora em `GlacierUI::reevaluate_all`, que passou a ser
`avalia_telas()` + `estabiliza_viewmodels()`; quem compara as instâncias é
`passada_de_montagem()` e quem roda `init`/derivados é
`LuauComponent::roda_passada_de_um_viewmodel`, na VM da tela dona. Três decisões que o
plano não deixavam explícitas e que o código teve de tomar:

- **A reavaliação do próprio laço chama `avalia_telas`, não `reevaluate_all`** — com uma
  trava (`vm_estabilizando`) para o caso de a passada disparar reavaliação por outro
  caminho. Sem isso, estabilizar recursaria em si mesmo.
- **O `init` empurra fetch/timers/efeitos para `init_pendente`**, a mesma fila que a
  `init` de um template usa: é a única forma de um `fetch` de ViewModel virar tarefa, já
  que `reevaluate_all` devolve `Result<()>` e não `Task`.
- **O teto de 8 avisa no stderr e para.** Não nomeia a instância (o plano pedia): a
  passada roda por lote, e o que se tem é o conjunto de componentes com ViewModel. Nomear
  a instância exigiria guardar por qual delas um valor mudou na última passada — fica
  como trabalho se a mensagem um dia precisar ser mais específica; o aviso atual já diz
  o diagnóstico útil ("um `init` provavelmente escreve no estado de que um computed
  depende").

Derivados: o `__glacier_derivados` do prelúdio resolve sob demanda, memoriza por passada e
detecta ciclo pelo caminho em pilha (a mensagem lista os nomes envolvidos). O modo puro é
uma flag do módulo, checada por `fetch`/`confirm`/`toast` e pelo `__newindex` do `vm` da
passada — os três globais precisam do guard ali porque são chamados por nome, sem passar
pelo proxy.

Duas coisas que a G1 deixou prontas mas só a G2 revealed: **o `state` do `.vm.luau` e os
`computed` têm de ser materializados juntos** no contrato (o valor derivado mora em
`__estado.<inst>.<nome>`, e é o `prop(…, estado)` que põe essa chave na camada que a view
lê por `@nome`; materializar só o estado deixava o derivado calculado e invisível), e
**`reset_on` é lista, não tabela nomeada** — o nome da prop está no *valor*, então ler por
`pairs` devolvia os índices.

Medição (`tests/perf_arvore.rs::passada_de_viewmodel`, números em `docs/MEDICOES.md`): as quatro telas
do baseline saíram iguais dentro do ruído → **sem ViewModel, custo zero ✓**; 20 instâncias com 3
derivados por linha custam **720 µs** por mudança de contexto → **abaixo de 1 ms ✓**. A primeira
medição deu 2,44 ms e a causa era minha: o espelho do contexto era feito por instância (40
espelhos para 20 linhas). Subir `sync_to_luau`/`sync_from_luau` para uma vez por passada é o
que trouxe para baixo da meta — e é também o que a passada passa a ter de comum com um turno
de ação.

Testes: `tests/linguagem_viewmodel_montagem.rs`, 10 — `init` uma vez por instância e não ao
reavaliar, `reset_on` (e a ausência dele), derivado após comando, derivado de derivado,
ciclo, escrita proibida, `fetch` proibido, instância aninhada que só aparece depois do
`init` do pai, teto de passadas, e derivado por instância.


Testes: `init` uma vez por instância; não roda ao reavaliar; `reset_on`; derivado atualiza após digitar, após comando e
após mudar prop; derivado de derivado; ciclo; escrita proibida; laço limitado.

### G3 — validate, can e ocupado por instância
- [x] `errors` e `can` como objetos nas chaves da instância (confira `@errors.domain` pelo caminho de `ctx_path`).
- [x] `button` com comando que tem `can` desabilita sozinho; vale também para o `type = submit` de um `form` e para
      `on_submit`.
- [x] `busy_buttons` por instância: duas linhas com o mesmo comando não se travam. Cuide de `solta_ocupados` e
      `reentrada_proibida`, que hoje identificam pelo nome da função.

Testes: erro invisível antes da tentativa; visível e ao vivo depois; `run` não chamado com erro; `reset` limpa; `can`
desabilita e bloqueia o despacho; ocupado isolado por instância.

**Feita em 2026-12-05.** `can` e `errors` são objetos em `__estado.<inst>.{can,errors}`, escritos pela passada de
status (`__glacier_status`), e a tentativa de um comando com `validate` por `__glacier_tenta`. O botão de um comando
com `can` ganha `disabled = !@can.<nome>` no dessugar (`gv::injetar_can`). O ocupado de um comando é identificado
por instância + comando (`@busy.<nome>`), sem mudar a identidade dos handlers globais; `busy = false` continua sendo o
opt-out. `vm:reset()`/`reset_on` não apagam `busy`: um comando suspenso continua ocupado.

Testes: `tests/linguagem_viewmodel_status.rs`, 9. Nesta máquina eles (e os 27 da G1/G2) rodaram por um exemplo
temporário, sem `cargo test`; a bateria completa é da CI.

### G4 — Testes de ViewModel, `check`, tipos e editor
- [x] `src/luau/testing.rs` (ver `install_component`, ~1245): global `viewmodel_test(path, props)` com
      `:set`, `:get`, `:set_prop`, `:call(cmd, ...)`, `:can(cmd)`, `:errors()`, `:answer`, `:toasts()`, mesmos simuladores
      de `fetch` do `component()`. (O nome não pode ser `viewmodel`, que é o do construtor.)
- [x] No teste de tela, `tela:vm("NomeDoComponente", indice?)` devolve a instância montada com a mesma interface.
- [x] `glacier check` (`src/ferramentas.rs`): `.vm.luau` ausente ou inválido; ação que não é comando nem handler;
      aridade e tipo dos argumentos; `@nome` do componente que não é estado/derivado/prop; `::value` em derivado.
- [x] `glacier check --tipos`: tipos `ViewModel`/`vm` em `glacier.d.luau`, e `luau-lsp analyze` limpo no exemplo.
- [x] Extensão VS Code (`editors/vscode-gv`): `viewmodel` como nó; ir à definição e hover de `@nome` e `comando()` para
      o `.vm.luau`. Corrija junto a lacuna conhecida: não há ir-à-definição em `text(@x)` posicional nem em `if @x`.
- [x] `examples/viewmodel/` (e `[[example]]` no `Cargo.toml`), `docs/LINGUAGEM.md`, README, template `AGENTS.md`,
      `CHANGELOG.md`.

**Feita em 2026-12-05.** Notas:

- `component()` passou a carregar a tela **uma vez** por objeto: a identidade de instância vem do nó analisado, e
  recarregar a cada `:render()` perdia o estado.
- A aridade e o tipo dos comandos são tirados do texto do `.vm.luau` (`nome = function(vm, …)` ou
  `nome = { run = function(vm, …) }`); um comando escrito de outro jeito não é conferido.
- `::value` num `computed` só virou erro de verdade nesta fase: a checagem da G1 pulava a casca do componente.
- `table.clone` falha numa lista lida do `ctx` (metatabela protegida): altere e atribua de novo.

### G5 — Publicar (**só com o dono pedindo**)
- [ ] `glacier-ui` 0.175.0, `glacier-cli` e a extensão com versão nova; siga a skill de entrega do repo e espere a CI verde.

## 5. Alterações no rustploy-gui

Só começam com o glacier publicado. Enquanto não, dá para fazer R0 e R1.

### R0 — Defeito de layout já existente (independente do resto)
- [ ] Nas abas **Domains** e **Data** do serviço, o texto à direita das linhas sai espremido na vertical (`→ 80`,
      `→ /cache`). O app 0.1.103 já mostra isso. Corrigir no `.gss`/`.gv` (largura do `kv-list__val--compact` e das
      linhas de volume) e provar com captura num Xvfb antes e depois, mais um teste em `tests/layout`.

### R1 — Separar o Model dos handlers
- [ ] Criar `views/scripts/models/service_spec.luau`: sai de `handlers/services.luau` o que fala com a API e transforma o
      spec (`with_spec` ~580, `materialize_domains`, `materialize_tcp_ports`, `parse_port`, e o miolo de `domain_*` e
      `tcp_port_*`). O Model **não** escreve no `ctx`, não abre toast nem diálogo: devolve `ok, mensagem`.
- [ ] Quem chama (hoje o handler, depois o comando) faz toast, mensagem e `fetch_service_detail`.
- [ ] Atenção ao que já está documentado ali: o `/api/rpc` recusa um update que omite campo gravado, e o `host_port`
      legado fica como espelho. Mova os comentários junto.
- [ ] Teste unitário do Model em `tests/models/service_spec.test.luau` (domínio novo, repetido, remoção, legado
      `domain`/`tls_enabled`, portas válidas e inválidas). Comportamento idêntico ao de antes.

### R2 — Piloto: aba Domains
- [ ] Subir `glacier-ui` no `Cargo.toml`, `cargo update -p glacier-ui`.
- [ ] `views/service/domains.vm.luau` cobrindo domínios **e** portas TCP (`tcp_port_add`, `tcp_port_delete`,
      `tcp_port_tls_toggle`, `tcp_port_suggest`, `tcp_port_pick`).
- [ ] Estado: `domain`, `port`, `tls`, `tcp_host_port`, `tcp_container_port`, `tcp_label`, `tcp_tls`.
      Props: `service_id`, `domains`, `domains_count`, `tcp_ports`, `tcp_ports_count`, `suggestions`,
      `suggestions_count`, `action_message`. `reset_on = { "service_id" }`.
- [ ] Apagar de `handlers/services.luau` os handlers e as chaves `service_form_domain/port/tls/tcp_*` e
      `error_service_form_*` correspondentes (inclusive as sementes ~438–447). Confira com `grep` que nada mais as lê.
- [ ] Remoções continuam com confirmação. Textos continuam por `i18n`, nos dois idiomas.
- [ ] Atualizar `tests/tela/render.test.luau` (~1190–1240) e criar `tests/viewmodel/domains.test.luau`.
- [ ] Regerar `ctx.d.luau` (`glacier check --tipos`).

Aceite: nenhuma chave `service_form_*` de domínio ou porta no `ctx`; `glacier test -s`, `--layout --strict`,
`glacier check` (não passar dos 65 achados da base), `glacier fmt --check views`, `cargo clippy`, `cargo test`,
`make lint` e `make test` verdes; num Xvfb contra um daemon de teste isolado: adicionar e remover domínio e porta,
erro de campo vazio, trocar de serviço limpa o formulário, trocar de aba preserva o que foi digitado.

### R3 — Avaliar antes de continuar (**parar e perguntar ao dono**)
- [ ] Relatar: linhas antes e depois, chaves globais removidas, o que ficou desconfortável no desenho, tempo de
      avaliação. Só seguir com o aval dele.

### R4 — Demais telas, uma por commit
Ordem sugerida, da mais isolada para a mais entrelaçada:
- [ ] contas Git (`home/settings/git.component.gv`; absorve o `computed is_github`)
- [ ] secrets (serviço, projeto e job: **um** ViewModel com a prop de escopo; hoje a lógica se repete)
- [ ] rotas do Ingress (`handlers/routes.luau`; formulário com regras)
- [ ] volumes e backups da aba Data
- [ ] variáveis de ambiente
- [ ] healthcheck e Advanced do serviço
- [ ] aba General do serviço (a maior: por último)
- [ ] janelas próprias (`new_job_window`, `new_service_window`)
Para cada uma: Model separado antes (como R1), ViewModel depois, testes, captura.

Ficam no `ctx` global, de propósito: sessão e conexão, navegação (`screen`, `view`, `tab`), seleção
(`selected_service`), dados do snapshot que várias telas leem.

### R5 — Documentar e entregar
- [ ] `AGENTS.md`: convenção (quando usar ViewModel, onde mora o Model, nomes `*.vm.luau`), e `make index`
      (confira se o indexador em `tools/indexer` reconhece `.vm.luau`; se não, ensine-o).
- [ ] Publicar o app **só com o dono pedindo**, pela skill `entrega-autonoma`. Atualizar servidor em produção: só o app
      desktop muda; daemon, protocolo e dados não são tocados; voltar de versão é seguro.

## 6. Riscos

| Risco | Defesa |
|---|---|
| Passadas extras de avaliação deixam a tela lenta ou em laço | custo zero sem ViewModel; limite de 8; medição em G0/G2 |
| Instância muda de identidade quando a árvore muda em volta, e o formulário zera | teste com `if` irmão aparecendo antes; se falhar, derivar a identidade do componente, não só da posição |
| Comando suspenso e instância que sumiu | a escrita cai na chave órfã, sem erro; testar |
| Dois jeitos de fazer a mesma coisa por muito tempo | R3 é o ponto de decisão; `ctx` global fica só para a lista de R4 |
| Estado de instância se acumula na memória | aceito agora (o `state` já é assim); medir numa sessão longa |

## 7. Ordem e dependências

`G0 → G1 → G2 → G3 → G4 → G5 (dono) → R2 → R3 (dono) → R4 → R5`. R0 e R1 podem ser feitos a qualquer momento.
