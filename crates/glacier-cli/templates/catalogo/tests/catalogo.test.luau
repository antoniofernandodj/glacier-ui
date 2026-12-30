--!strict
--!nolint FunctionUnused
-- Abre cada categoria do catálogo sem janela: `glacier test`. O que mais importa
-- aqui é que nenhum demo leia um valor que ninguém publica — o widget apareceria
-- VAZIO, sem aviso.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

--- O catálogo abre na página de botões, com a gaveta aberta.
function test_abre_em_botoes_com_a_gaveta_aberta()
    local tela = new()
    assert_has_text(tela, "Botões e ações")
    assert_eq(tela:count("nav"), 12)
end

--- O ☰ fecha a gaveta.
function test_o_menu_fecha_a_gaveta()
    local tela = new()
    tela:click("menu_btn")
    assert_false(tela:vm("Janela"):get("menu"))
end

--- Cada item da barra lateral abre a sua categoria, e tudo o que ela lê existe.
function test_cada_categoria_abre_completa()
    local categorias = {
        { "Entradas de texto", "Entradas de texto" },
        { "Numéricas e valor", "Numéricas e de valor" },
        { "Seleção e listas", "Seleção, listas e árvores" },
        { "Data e hora", "Data e hora" },
        { "Displays", "Displays e indicadores" },
        { "Containers", "Containers e agrupadores" },
        { "Navegação", "Navegação" },
        { "Janela e barras", "Janela principal e barras" },
        { "Overlays e dicas", "Overlays, dicas e utilitários" },
        { "Gráficos", "Gráficos e visualização" },
        { "Diálogos", "Diálogos" },
        { "Botões e ações", "Botões e ações" },
    }
    local tela = new()
    each(categorias, function(item: string, titulo: string)
        tela:click({ class = "nav", text = item })
        assert_has_text(tela, titulo)
        assert_complete(tela)
    end)
end

--- Um botão de demonstração mostra o que diz.
function test_dizer_vira_toast()
    local tela = new()
    tela:click({ text = "Primário" })
    assert_eq(tela:toasts()[1].message, "cliquei em Primário")
end

--- O × tira a etiqueta da lista.
function test_tirar_uma_tag()
    local vm = viewmodel_test("views/categorias/displays.gv")
    vm:call("tirar_tag", "api")
    assert_eq(vm:get("di_tags"), { "web", "urgente" })
end

--- O diálogo devolve a escolha e os campos ao comando que o abriu.
function test_salvar_o_dialogo()
    local vm = viewmodel_test("views/categorias/dialogos.gv")
    vm:call("editar")
    vm:answer("salvar", { nome = "fila", replicas = 3 })
    assert_eq(vm:get("ultimo"), "fila · 3 réplica(s)")
end

--- O formulário só envia quando as regras passam, e a mensagem aparece ao lado.
function test_o_formulario_valida_no_envio()
    local vm = viewmodel_test("views/categorias/texto.gv")
    vm:call("fm_erro", json.encode({ "nome", "cpf" }))
    assert_eq(vm:toasts()[1].message, "2 campo(s) a corrigir")
    vm:set("fm_nome", "Ana")
    vm:call("fm_limpar")
    assert_eq(vm:get("fm_nome"), "")
end
