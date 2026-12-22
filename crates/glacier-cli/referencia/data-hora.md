### Data e hora

**Uma primitiva, três tags** — o que muda é quais seções o campo mostra. A chave
guarda **sempre ISO** (`2026-09-09`, `14:35`, `2026-09-09 14:35`); `format` muda
só a exibição.

| tag | seções |
|---|---|
| `dateedit(::value = @nascimento)` | ano, mês, dia |
| `timeedit(:value = hora)` | hora, minuto (e segundo com `seconds="true"`) |
| `datetimeedit(::value = @quando)` | as duas famílias no mesmo campo |

| atributo | valor |
|---|---|
| `format` | `br`, `dmy` ou `dd/mm/yyyy` exibem dia antes do mês; qualquer outro valor mantém ISO |
| `seconds="true"` | acrescenta a seção de segundos |
| `calendar_popup="true"` | abre a grade de mês ancorada ao campo (ignorado num `timeedit`, que não tem data para escrever) |
| `today` | a data de hoje, **interpolada** (`today="{hoje}"`) |
| `min`, `max` | limites em ISO |

As setas ▴▾ agem na seção ativa, e cada seção **vira dentro de si**: no minuto
59, ▴ vai para 00 sem mexer na hora.

E a grade, que é **outra** primitiva com três tags:

**`calendar(:value = dia)`** — grade 7×6, com drill-up dia → mês → ano ao
clicar no título.

| atributo | default |
|---|---|
| `value` | chave da data escolhida |
| `today` | interpolado; **sem ele nenhum dia é destacado** |
| `min`, `max` | limites em ISO |
| `first_day` | `sunday`; `monday`/`segunda`/`1` começa a semana na segunda |
| `months` | `1` (entre 1 e 4) — quantas grades lado a lado |
| `month` | nome de chave com o mês visível, para controlá-lo de fora |
| `month_names`, `day_names` | listas separadas por vírgula, para trocar o idioma |

**`monthyearpicker(value = competencia)`** — só mês/ano; grava `YYYY-MM`.
Com `mode="year"` grava `YYYY`.

**`daterangepicker(start = de, end = ate, months = 2)`** — intervalo, com
`start` e `end` em chaves separadas.

O motor **não usa crate de data**: `today="{hoje}"` vem de `date.today()` no
Luau, e a aritmética toda está no módulo `date` (ver a seção da camada Luau).
Sem a prop, nenhum dia é destacado — degradação aceitável, não bug.
