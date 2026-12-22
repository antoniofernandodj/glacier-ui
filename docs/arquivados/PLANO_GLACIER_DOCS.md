# Plano: `glacier docs` e o `AGENTS.md` curto

Status: **concluído** (glacier-cli 0.41.0).

## O problema

O `glacier new` copiava para cada projeto um `AGENTS.md` com o manual inteiro: 5.535
linhas. Um agente de código que o carrega gasta contexto em toda sessão; um que não o
carrega pode pular justo a armadilha que importava. E a cópia congela no dia em que o
projeto é criado, enquanto a lib muda rápido.

## A solução

- O manual virou tópicos em `crates/glacier-cli/referencia/`, embutidos no binário.
- `glacier docs` lista os tópicos, imprime um deles, imprime só a entrada de um widget
  ou função, ou busca um termo.
- O `AGENTS.md` gerado ficou com o que se precisa saber sempre (modelo mental, ciclo de
  verificação, armadilhas silenciosas) e um índice. O `CLAUDE.md` o importa.
- Se o `Cargo.toml` do projeto pede outro `MAJOR.MINOR` do motor, o comando avisa.

Ficaram de fora um RAG e um servidor MCP (para consultar documentação, a CLI basta) e um
ponteiro para o GitHub (dependeria de rede e descreveria o `main`, não a versão do app).

## Compatibilidade

Nada muda no motor. Projetos já criados ficam com o `AGENTS.md` que têm. Os comandos
existentes da CLI não mudaram.

## Para depois

- As mensagens do `glacier check` apontarem o tópico certo do `glacier docs`.
- Um MCP, se for preciso inspecionar o app rodando.
