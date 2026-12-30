--- Cada aba veste o mesmo filme com outro player.
function test_troca_de_player()
  local tela = new("examples/players/app.gv")
  assert_true(tela:has("player"), "abre no pronto")
  tela:click({ text = "Cinema" })
  assert_true(tela:has("palco"), "cinema")
  assert_false(tela:has("player"), "o pronto saiu")
  tela:click({ text = "Mesa" })
  assert_has_button(tela, "Rápido")
  tela:click({ text = "Vertical" })
  assert_true(tela:has("vertical"), "vertical")
end

--- Sem arquivo, a tela diz.
function test_sem_arquivo()
  assert_has_text(new("examples/players/app.gv"), "nenhum arquivo")
end
