## As convenções que atravessam o catálogo inteiro

**1. `value`/`items` são NOME DE CHAVE, não interpolação.** `value="volume"`,
sem chaves. É o que faz duas instâncias do mesmo widget não colidirem sem estado
por instância. `value="{volume}"` manda o widget procurar uma chave chamada
"42" — e não dá erro.

**2. O par `value` + `active`/`open`/`selected`.** Um é a chave que a ação
escreve, o outro é o valor que o markup lê para destacar. Ver acima.

**3. `on_change` vazio = o widget grava sozinho.** O motor cai em
`chave = valor` quando não existe comando nem função global com aquele nome. Preencha só
para interceptar.

**4. `{prop|default}` dentro de um componente** usa o default quando a prop não
veio. É como um builtin se configura sem semear nada no contexto global — e é a
forma que você usa nos seus próprios componentes.

**5. Conjunto nomeado = uma chave com itens separados por vírgula.** Seleção
múltipla, `accordion`, nós abertos de uma árvore, `rubberband`: todos usam a
mesma ideia, e o teste no markup é `contains`. A escrita normaliza para vírgula;
a leitura aceita vírgula, ponto e vírgula e espaço.

**6. Todo builtin expõe ganchos de classe.** `*_class` em qualquer prop
(`item_class`, `head_class`, `panel_class`) acrescenta classes ao nó interno
correspondente, sem você precisar reescrever o template. É como se estiliza um
builtin sem forkar.

**7. Dado ausente não é erro.** Chave que não existe, JSON inválido, lista
vazia: o widget desenha vazio. Isso é deliberado — uma tela que ainda não
carregou é uma moldura, não um pânico — e é por isso que semear as chaves no
`init` importa.

**8. Acessibilidade: `role`, `aria_label`, `aria_hidden`.** Três atributos universais, em
qualquer tag. `aria_label="Fechar janela"` é o nome que o leitor de tela lê no lugar do texto
do nó — indispensável num botão só com ícone (`text = "✕"`); `role="button"` dá o papel
quando o padrão da tag não serve (um `container(on_click)` que é, na prática, um botão). Os aceitos
são os do ARIA, em minúsculas (`button`, `link`, `heading`, `list`, `listitem`, `navigation`, `main`,
`region`, `tab`, `tablist`, `tabpanel`, `switch`, `searchbox`, `spinbutton`, `tree`, `treeitem`, `none`…);
um desconhecido é ignorado com aviso;
`aria_hidden="true"` tira um nó decorativo da árvore. Com a feature **`a11y`** (só Linux) o
motor publica a árvore da tela no AT-SPI. **Teclado:** o `button` entra na ordem de
**Tab / Shift+Tab**, mostra um anel de foco e **Enter/Espaço** disparam o `on_click`; um
`disabled` fica de fora. Os demais widgets (checkbox, radio, slider, select…) **ainda não**
têm teclado auditado. O `.gss` **avisa no stderr** quando o par `color`/`background` de uma
regra falha no WCAG AA (4,5:1; 3:1 para texto grande) — olhe o terminal ao escrever cores.
Ver `docs/ACESSIBILIDADE.md` do repositório do glacier-ui, com o que não está feito (Orca
não testado, foco e geometria não chegam ao leitor).
