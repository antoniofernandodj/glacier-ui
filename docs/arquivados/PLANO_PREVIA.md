# Plano: prévia de tela e de componente (`glacier preview`)

**Estado:** concluído (0.194.0, CLI 0.43.0, extensão 0.43.0). Escrito em 2026-12-23.

## 1. O problema

Para ver um componente hoje é preciso abrir o app, chegar até a tela onde ele aparece e
deixá-lo no estado certo. Um cartão de uma biblioteca de UI nem isso: só dá para vê-lo
dentro de um app que o importe. Quem escreve um `.gv` trabalha às cegas e descobre no fim
que o texto cortou ou que a cor não chegou.

O motor já sabe desenhar sem janela (`GlacierUI::screenshot`, com o renderizador de
software). Falta levar isso até quem está escrevendo: um comando e um botão no editor.

## 2. O que se escreve

```
glacier preview views/components/stat_card.gv
glacier preview views/components/stat_card.gv --prop titulo="Requisições" --prop valor=42
glacier preview views/app.gv --screen login --size 1280x820
```

O PNG vai para `target/glacier-preview/<arquivo>.png`, ou para onde o `-o` disser.

| Opção | Para quê |
|---|---|
| `-o, --output <png>` | onde gravar |
| `--size <LxA>` | tamanho da janela, em pixels lógicos |
| `--scale <n>` | densidade (2 para uma tela de alta resolução) |
| `--cursor <X,Y>` | onde está o mouse, para ver um `:hover` |
| `--screen <nome>` | a tela, quando o arquivo é um `app(...)` |
| `--prop <nome>=<valor>` | uma prop do componente |
| `--ctx <chave>=<valor>` | uma chave do contexto global |
| `--state <campo>=<valor>` | um campo do `state` ou do ViewModel |
| `--theme <light\|dark>`, `--locale <l>` | aparência do sistema e idioma |
| `--run` | roda o código do app (ver 4) |
| `-F`, `--release`, `-c` | como no `glacier test` |

**Os dados de exemplo podem morar ao lado do arquivo**, em `stat_card.preview.json`:

```json
{
  "size": [360, 240],
  "props": { "titulo": "Requisições", "valor": "1.234.567" },
  "ctx": { "carregando": false },
  "state": { "aberto": true }
}
```

O comando e o editor leem esse arquivo sozinhos; a linha de comando vence. É o que faz a
prévia ser a mesma para todo mundo do projeto. Campo desconhecido é erro, como no
`glacier.jsonc`.

No VS Code: o botão **Abrir prévia** na barra do editor de um `.gv` abre a imagem ao
lado, e ela é refeita quando um `.gv`, `.gss`, `.luau` ou `.json` do projeto é salvo.

## 3. Como a CLI chega ao motor

Esta era a dúvida do plano. Três caminhos:

1. **A CLI depender do `glacier-ui`.** Descartado: ela existe para instalar em segundos e
   não tem dependências de fora. Também desenharia com a versão do motor *dela*, e não a do
   projeto.
2. **Um binário separado com o motor dentro.** Mesmo problema de versão, e ele não teria
   as fontes nem os componentes Rust do app.
3. **O próprio app, com uma variável de ambiente.** É o que `test`, `check` e `fmt` já
   fazem: `cargo run` com `GLACIER_…`, e o `GlacierDaemon::run` atende em vez de abrir
   janela. **Este.**

O custo de recompilar não existe na prática: um `.gv`, um `.gss` ou um `.luau` é lido do
disco em debug, então salvar um deles não invalida a build. O `cargo run` só confere que
está tudo em dia e executa. Compila de verdade na primeira vez e quando muda o Rust.

**Um projeto com motor antigo** não conhece a variável e abriria o app de verdade. Por
isso a CLI lê a versão do `glacier-ui` no `Cargo.lock` antes e recusa abaixo da 0.194,
dizendo o que fazer.

## 4. O código do app não roda, a não ser que se peça

Uma prévia refeita a cada salvamento não pode conectar num servidor, gravar arquivo ou
rodar um comando do `init` de um script. Então o padrão é **só o desenho**: folhas, tema,
imports, traduções e fontes do app valem; `script`, `init` e comandos de ViewModel não
rodam. Os campos de um ViewModel aparecem com o valor padrão, e o `state` do arquivo de
prévia preenche os outros, inclusive os derivados.

Com `--run`, roda o `.main(…)` do daemon, o `script` do app e o do arquivo. O `storage` vai
para uma pasta temporária, como no `glacier test`, e nenhuma tarefa assíncrona (`fetch`,
`after`, streams) é disparada. O que o script faz na hora (gravar arquivo, `exec`) acontece.

No editor, uma caixa no painel liga o `--run`, desligada a cada painel aberto: sem ela, uma
tela que o script monta inteira sairia vazia e não haveria como saber por quê.

No editor, a prévia compila e executa o projeto; por isso ela só funciona numa pasta em que
o usuário confia (*Workspace Trust*), e o caminho da CLI não pode vir das configurações da
própria pasta.

## 5. Como o motor monta

1. Lê o template principal do app. Se for um `app(...)`, carrega só as declarações globais
   (`resources`), sem registrar tela nenhuma.
2. Registra o arquivo pedido. Raiz `app`: a tela do `--screen`, ou a inicial. Raiz `screen`:
   ela mesma. Raiz `component`: uma tela de uma linha que o usa com as props dadas, passando
   pela mesma conferência de contrato (prop desconhecida, obrigatória, tipo).
3. Semeia contexto e estado, avalia, desenha e grava. O PNG é escrito num temporário e
   renomeado, para o editor nunca ler metade.

O tamanho sai, nesta ordem, da linha de comando, do arquivo de prévia, do `size` da tela ou
do `app`, ou é 800×600.

## 6. Compatibilidade

- Nada muda para quem não define a variável: o gancho novo devolve cedo, como os outros.
- `GlacierUI::screenshot` é API nova. Nenhuma tag, atributo ou propriedade muda.
- A extensão ganha um comando e um botão; sem a CLI instalada ela diz isso no painel, e o
  resto continua igual.
- wasm e Android: a captura não existe lá (`cfg`), e a prévia só roda na máquina de quem
  desenvolve.
- MicroPython: a prévia não roda script por padrão; com `--run`, segue o que o motor fizer.

## 7. O que fica de fora, de propósito

- **Clicar na prévia.** É uma imagem. Para interagir, `glacier serve desktop`.
- **Animação.** Sai um quadro só, o primeiro: um `reveal` que nasce fechado aparece fechado.
- **Menus, diálogos e toasts abertos.** Eles moram na janela do daemon, não na tela.
- **O renderizador da GPU.** Texto e sombra podem diferir em detalhe do app de verdade; a
  prévia não dispensa olhar a janela.
- Vários cenários por arquivo, comparação com imagem de referência e tamanho automático
  pelo conteúdo: cabem depois, sem mudar o formato (um `"cenarios"` novo no JSON).

## 8. Verificação

- `src/previa.rs`: por pixel, a cor do `.gss` global do app chega ao componente, a prop
  muda o desenho, o script não roda sem `--run`, e o contrato de props é conferido.
- CLI: leitura das opções e da versão no `Cargo.lock`.
- À mão: um projeto do `glacier new`, com o comando de verdade. Com a build em dia, uma prévia
  leva 1,2 s na máquina de desenvolvimento (0,3 s do `cargo`, 0,9 s do app em debug).
