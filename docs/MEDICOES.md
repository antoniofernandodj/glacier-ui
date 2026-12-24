# Medições (Fase 0 do `PLANO_SUBSTITUIBILIDADE.md`)

O painel de referência tem uma lista, um formulário, um `fetch` e um gráfico de
barras: `examples/painel` (Glacier) e `examples/painel/web/index.html` (o
equivalente em HTML, sem framework). Reproduzir:

```
make medir                     # Glacier: build release + 5 rodadas
scripts/medir_chrome.sh 5      # o mesmo painel numa janela do Chrome, perfil novo
```

Para só **abrir** o painel (sem medir): `WGPU_BACKEND=gl cargo run --example painel`. O `main.rs`
sobe sozinho um servidor local para o `dados.json` (uma thread que morre com o processo; se a
porta 8098 já estiver ocupada — o `make medir` sobe o dele —, usa o que está lá). A versão web
(`web/index.html`) ainda pede um servidor de arquivos: `python3 -m http.server 8098` na pasta do painel.

## Resultado (2026-10-30, mediana de 5 rodadas)

Máquina: Linux 7.0, Intel i5-3470 (Ivy Bridge, iGPU), `WGPU_BACKEND=gl`
(o Vulkan desta iGPU é quebrado). Glacier 0.143.0, Chrome 155.

| | Glacier 0.143.0 (30/10) | Glacier 0.146.1, com i18n (31/10) | Chrome 155 (30/10) | Chrome 155, com os botões de idioma (31/10) |
|---|---|---|---|---|
| Processos | 1 | 1 | 11 | 11 |
| Memória residente (RSS) em repouso | 89,7 MiB | 90,6 MiB | 1252 MiB | 1258,6 MiB (soma, conta compartilhado em dobro) |
| **PSS** em repouso | **38,5 MiB** | **35,2 MiB** | **385,9 MiB** | **397,0 MiB** |
| RSS sob carga (um quadro por vsync, 10 s) | 89,9 MiB | 90,5 MiB | não medido | não medido |
| Binário release | 40,7 MiB | 41,5 MiB | n/a | n/a |
| Binário release, `strip` | 32,0 MiB | 32,7 MiB | n/a | n/a |
| Primeira tela montada | 130 ms | 110 ms | não medido | não medido |

As colunas de 31/10 são o painel **com i18n** (botões Português/English, textos por `{t('…')}`),
medido com `make medir` (Glacier) e `scripts/medir_chrome.sh 5` (Chrome, na tela real da máquina,
perfil novo por rodada). O Chrome ficou igual dentro da variação (PSS 385,9 → 397,0 MiB, +3%; RSS
1252 → 1258,6 MiB): a página só ganhou dois botões e um dicionário em JS. O que mudou no Glacier:

- **Binário: +0,8 MiB** (com e sem `strip`) — é o motor da 0.146 (i18n, ponte de acessibilidade
  e o foco de teclado do botão), não só o painel. As features `audio` e `a11y` não entram neste build.
- **RSS: +0,9 MiB** em repouso e +0,6 MiB sob carga — dentro do que uma rodada varia.
- **PSS e primeira tela vieram MENORES** (35,2 contra 38,5 MiB; 110 contra 130 ms). **Não leia
  isso como ganho**: ninguém otimizou nada nesta rodada, e são medianas de 5 execuções numa máquina
  só, com a mesma variação entre rodadas que já havia. O que se pode dizer é que o i18n **não
  deixou o painel mais pesado de forma mensurável**; não que o deixou mais leve.

**Como ler.** O RSS conta cada biblioteca compartilhada (Mesa/GL, libc…) inteira,
em cada processo que a mapeia; por isso a soma de 11 processos do Chrome é inflada.
**PSS** divide as páginas compartilhadas entre quem as usa — é a comparação justa, e
ela dá ~11× a favor do Glacier neste painel (397,0 contra 35,2 MiB na medição de 31/10; ~10× na de 30/10). O RSS do Glacier (90 MiB) é bem maior
que o PSS dele (38 MiB) pelo mesmo motivo: a maior parte é biblioteca do sistema.

## O painel ganhou i18n depois da primeira medição (2026-10-31)

O painel ganhou **i18n** (Fase 7): os textos vêm de `locales/*.json` por `{t('…')}` e há dois
botões, Português e English, que trocam o idioma ao vivo. O `web/index.html` ganhou os mesmos
botões e as mesmas traduções, para a tela continuar sendo a mesma dos dois lados. A coluna do
Glacier e a do Chrome acima foram **refeitas** com essa versão (31/10).

## Correção (2026-10-30): a primeira medição era de um painel quebrado

A primeira versão deste documento (PSS 35,4 MiB, 120 ms) foi medida sobre um painel que
**não carregava os dados**: o `fetch` do `init` nunca rodava (defeito do motor, corrigido
em `take_init_tasks`) e a lista de serviços saía vazia (`foreach(items = @servicos)` no
lugar de `items = servicos`, erro do próprio painel). Ou seja, medi uma tela sem gráfico e
sem lista — e ninguém tinha olhado a janela. Os números acima são da nova medição, com o
painel completo (lista, formulário, gráfico vindo do `fetch`, "ok (200)"). A diferença foi
pequena (+3 MiB de PSS, +10 ms), mas a primeira medição não valia como medição do painel
descrito.

## Linha de base para o ViewModel com escopo (`PLANO_VIEWMODEL.md`, G0)

Medida em 2026-12-05, na árvore limpa da 0.174.0 (commit `24e638a`), antes de qualquer
mudança do plano. Aparelho: `tests/perf_arvore.rs`, `--release`, a mesma máquina de
acima, `CARGO_TARGET_DIR` separado para não contaminar o `target/` de debug.

```
cargo test --release --features suite-completa --test perf_arvore -- --ignored --nocapture
```

| N linhas | nós | árvore | processo | render | reaval. completa | c/ cache | iced à mão |
|---|---|---|---|---|---|---|---|
| 25 | 179 | 198 KB | 4432 KB | 72,46 µs | 849,885 µs | 55,696 µs | 21,794 µs |
| 100 | 704 | 778 KB | 772 KB | 346,42 µs | 3,232,771 µs | 150,595 µs | 99,174 µs |
| 500 | 3504 | 3799 KB | 4228 KB | 2,573,65 ms | 16,79787 ms | 1,334918 ms | 643,354 µs |
| 2000 | 14004 | 15185 KB | 15388 KB | 11,45140 ms | 68,33905 ms | 6,178428 ms | 3,708145 ms |

`size_of::<UiNode>()` = 592 B, `size_of::<NodeType>()` = 280 B.

O que a G2 compara com isto: a coluna **reaval.** (a passada extra do ViewModel tem de
caber aí — a meta do plano é abaixo de 1 ms com 20 instâncias, contra os 850 µs da tela
de 25 linhas que já é o piso) e a coluna **c/ cache** (uma tela sem ViewModel não pode
mexer nela). A coluna **processo** de 25 linhas é ruído do allocator: o processo já tinha
as primeiras telas; o que vale é a coluna **árvore**.

## Depois do ViewModel com escopo (G2, mesmo ramo `viewmodel`, 2026-12-05)

As mesmas quatro telas do baseline, sem ViewModel nenhum — a comparação é com a
tabela de cima, e o que se procura é **nenhuma regressão**, porque nada do que o
ViewModel faz toca numa árvore que não declarou um:

| N linhas | nós | árvore | render | reaval. completa | c/ cache |
|---|---|---|---|---|---|
| 25 | 179 | 198 KB | 82,18 µs | 775,503 µs | 55,766 µs |
| 100 | 704 | 778 KB | 326,99 µs | 2,902184 ms | 149,852 µs |
| 500 | 3504 | 3799 KB | 2,04013 ms | 14,96193 ms | 783,149 µs |
| 2000 | 14004 | 15185 KB | 9,92224 ms | 64,78020 ms | 5,141424 ms |

Igual ao baseline dentro do ruído da máquina (o `render` de 25 linhas oscila ±10%,
o `reaval.` saiu até mais baixo). **Sem ViewModel, custo zero ✓.**

A passada de montagem, em `tests/perf_arvore.rs::passada_de_viewmodel` — 20
instâncias de um componente com ViewModel na tela, mudança de contexto que não toca
a lista (é a passada que roda, não a reavaliação da lista):

| configuração | por mudança |
|---|---|
| 20 instâncias, só `state` (passada vazia) | 6,9 µs |
| 20 instâncias, 3 `computed` por linha | 720 µs |

Meta da G2: abaixo de 1 ms ✓. A primeira medição deu **2,44 ms** e a causa era do
código novo, não do desenho: o espelho do contexto (`sync_to_luau`/`sync_from_luau`,
que percorrem o mapa inteiro e recodificam cada chave JSON) estava sendo feito **por
instância** — 40 espelhos para 20 linhas, custando mais que os 60 derivados. Subir o
espelho para uma vez por passada (como um turno de ação já faz) levou os 2,44 ms aos
720 µs atuais. Fica a lição: o custo de um espelho do contexto é O(contexto), não
O(1), e um laço por instância paga ele por instância.

## Medir e baratear a avaliação (F5 do `PLANO_TELA_TIPADA_E_AOT.md`, 2026-12-23)

Outra máquina que a das seções de cima (Xeon 2,10 GHz, 4 núcleos, num contêiner): só compare os
números desta seção entre si. A máquina oscila até 1,7× de uma rodada para outra, então há duas
medidas: o **tempo** (mediana de 7 rodadas, antes e depois alternados) e as **instruções**
(`callgrind`), que não oscilam. Quando as duas discordam, vale a segunda.

```
cargo test --release --features suite-completa --test perf_arvore -- --ignored --nocapture custo_da com_folha
```

### Para onde ia o tempo

Reavaliação completa, em instruções. A tela sem `.gss` é a das medições de cima; a com `.gss`
(`com_folha_de_estilo`, nova) é a mesma lista escrita como um app a escreve, com classe em todo nó,
cores em `:root`, `:hover` e um `@media`.

| | sem `.gss` | com `.gss` |
|---|---|---|
| **Resolver o estilo** (regra base e estados) | **48%** | **71%** |
| Interpolar texto e atributo | 5% | 2% |
| Interpretar o JSON da lista | 3% | 2% |
| O resto: montar e descartar a `UiNode`, ler o contexto, alocar | 44% | 25% |

De 40% a 55% do estilo era montar, **a cada nó**, a tabela de variáveis do `:root`.

### O que mudou

1. **O estilo de um nó é guardado** no `EvalCache`, pela tag, classe, id, escopo, ancestrais e
   posição. As linhas de uma lista resolvem uma vez só.
2. **Lista e objeto no `ctx` são guardados como valor**; o texto só é montado se alguém o lê. O
   `each`, os widgets de lista, o Luau e o vínculo num item deixaram de passar por JSON em texto.
3. **A dependência de uma lista é a versão dela**, um número, e não uma cópia do texto.
4. O corpo do `each` não é mais copiado por item.

### Antes e depois

Instruções, até 500 linhas:

| | antes | depois | |
|---|---|---|---|
| Reavaliação completa, sem `.gss` | 2.528 M | 1.009 M | **−60%** |
| Reavaliação completa, com `.gss` | 5.817 M | 1.045 M | **−82%** |
| Com cache, sem `.gss` | 144 M | 111 M | −23% |
| Com cache, com `.gss` | 184 M | 153 M | −17% |

Tempo, com `.gss`. "Uma linha" troca um campo de um item, por três caminhos: o app regrava a lista
inteira como texto, o script altera a tabela, ou um `::value` grava no item.

| N | reaval. completa | com cache | uma linha (texto) | uma linha (Luau) | uma linha (vínculo) |
|---|---|---|---|---|---|
| 25 | 1,2 → 0,26 ms | 57 → 32 µs | 120 → 58 µs | 224 → 106 µs | 147 → 53 µs |
| 100 | 5,6 → 1,2 ms | 210 → 119 µs | 435 → 213 µs | 915 → 441 µs | 591 → 127 µs |
| 500 | 41 → 7,8 ms | 2,1 → 1,1 ms | 3,2 → 1,4 ms | 4,7 → 2,4 ms | 3,4 → 1,1 ms |
| 2000 | 191 → 50 ms | 19 → 12 ms | 26 → 15 ms | 39 → 22 ms | 33 → 8,5 ms |

Tempo, sem `.gss`:

| N | reaval. completa | com cache |
|---|---|---|
| 25 | 0,75 → 0,32 ms | 50 → 34 µs |
| 100 | 2,2 → 1,4 ms | 99 → 117 µs |
| 500 | 17,8 → 8,6 ms | 1,3 → 0,9 ms |
| 2000 | 92 → 57 ms | 9,0 → 9,0 ms |

A linha de 100 "com cache" subiu no relógio e desceu nas instruções: é a oscilação da máquina.

### O que sobrou

Resolver estilo caiu para menos de 10%. O maior custo agora é a própria `UiNode`: descartar a árvore
velha é perto de um quinto da reavaliação, e alocar, outro tanto (as fatias se sobrepõem).
Interpolar é cerca de 15%. É isso, e não o estilo, que o AOT (F6) tem para ganhar.

### Primeira tela

`GLACIER_PRIMEIRA_TELA=1` passou a repartir o total por fase. O painel de referência, mediana de 7
aberturas, desenhando por software (sem GPU, o que infla a última linha):

| | antes | depois |
|---|---|---|
| Registrar os componentes embutidos | 30 ms | **14 ms** |
| Criar a VM do Luau | 5 ms | 6 ms |
| Avaliar as telas | 5 ms | 5 ms |
| Ler e parsear os `.gv` do app | 2 ms | 2 ms |
| Rodar os scripts | 0,3 ms | 0,4 ms |
| Parsear `.gss` | < 0,1 ms | < 0,1 ms |
| Antes do motor | 10 ms | 10 ms |
| Janela, `wgpu` e o resto | 104 ms | 112 ms |
| **Total** | 150 ms | 150 ms |

- **O `.gv` do app não pesa.** O que pesava eram os componentes embutidos: uma função procurava
  `@media` neles alocando um texto por caractere. Sem isso o registro caiu de 626 para 159 milhões de
  instruções. Vale também para cada janela que o app abre.
- **O total não mudou de forma visível**: os 16 ms ganhos somem na variação da janela.
- **Compilar os scripts não pesa**, então o bytecode do Luau embutido (hipótese da F6) não se paga
  neste painel.

## Compilar as telas no release (F6 do mesmo plano, 2026-12-23)

Contra a F5, na mesma máquina. "Interpretado" é a F6 com `GLACIER_AOT=0`: mostra o que veio das
melhorias do motor, que valem nos dois modos. Instruções, até 500 linhas:

| | F5 | interpretado | compilado | compilado × F5 |
|---|---|---|---|---|
| Reavaliação completa, sem `.gss` | 1.010 M | 944 M | 918 M | **−9%** |
| Reavaliação completa, com `.gss` | 1.045 M | 964 M | 946 M | **−10%** |
| Com cache, sem `.gss` | 110 M | 110 M | 110 M | 0 |
| Com cache, com `.gss` | 151 M | 150 M | 150 M | 0 |

**Compilar, sozinho, tira de 2% a 3%.** O perfil da F5 já dizia que seria pouco: o custo é alocar e
copiar a árvore, e não interpretar.

O que mudou mais, nos dois modos:

- **Nó que não lê nada é guardado.** Uma tela de 40 linhas fixas com um contador no topo é
  reavaliada em ~15 µs, contra ~170 µs sem a guarda. Numa lista em que toda linha lê dados, não ajuda.
- **Embutido só é parseado no primeiro uso.** Registrá-los caiu de 11,8 ms para 0,8 ms por processo.

O app do `glacier new --preset dashboard` (4 textos compilados), mediana de 6 aberturas, sem GPU:

| | F5 | interpretado | compilado |
|---|---|---|---|
| Registrar os embutidos | 11,8 ms | 0,9 ms | 0,8 ms |
| Primeira tela | 140 ms | 130 ms | 110 ms |
| Memória (PSS) | 170,6 MB | 170,1 MB | 169,8 MB |
| Binário | 53,94 MB | — | 54,21 MB (+0,5%) |
| `cargo build --release`, motor e app | 96 s | — | 98 s |
| `cargo build --release`, só o app | 1,3 s | — | 1,6 s |

Do total da primeira tela, só os 11 ms do registro são ganho certo. O resto da diferença está em "janela,
`wgpu` e o resto", que o motor não controla e varia dessa ordem entre rodadas.

## O que estas medições NÃO dizem

- **Não é um benchmark de aplicação real.** É um painel pequeno. Uma página com
  centenas de nós ou um framework de verdade muda os dois lados.
- **Tauri não foi medido.** Exige `webkit2gtk-4.1` (dev), que não está instalado
  nesta máquina; instalar pede `sudo`. O plano pedia essa terceira coluna e ela
  continua em aberto.
- **"Primeira tela montada" não é "primeiro pixel".** Conta do início do processo até
  o motor montar a árvore do primeiro `view` (`GLACIER_PRIMEIRA_TELA=1`); não inclui
  o layout e o primeiro desenho do `iced`/`wgpu`. Para o Chrome não há número
  comparável, então a célula está vazia em vez de inventada.
- **Não conferi que a janela do Chrome carregou o painel** (o status de `fetch` na
  tela): o script mede os processos e não olha a página. O servidor local estava de
  pé e o HTML é o mesmo, mas isso é premissa, não verificação.
- **Sob carga o Chrome não foi medido**, e o Glacier ficou igual ao repouso (o painel
  não cresce): não prova nada sobre telas maiores.
- Uma máquina, um backend GL, uma GPU antiga. Os números absolutos mudam em outra.
