local VM = "examples/video/player.component.gv"

local function novo()
  return viewmodel_test(VM, {})
end

--- O relógio lê o estado que o `video` publica.
function test_relogio()
  local vm = novo()
  assert_eq(vm:get("tempo"), "0:00 / 0:00")
  local filme = video.state("filme")
  filme.position = 3723
  filme.duration = 7205
  vm:set("filme", filme)
  assert_eq(vm:get("tempo"), "1:02:03 / 2:00:05")
end

--- O erro do motor chega à tela.
function test_erro()
  local vm = novo()
  local filme = video.state("filme")
  filme.status = "error"
  filme.error = "falta a libmpv"
  vm:set("filme", filme)
  vm:call("falhou")
  assert_eq(vm:get("aviso"), "falta a libmpv")
end

--- Em tela cheia só fica o vídeo.
function test_tela_cheia()
  assert_has_text(component(VM, {}), "nenhum arquivo")
  local cheia = component(VM, { glacier_window_fullscreen = true })
  assert_no_text(cheia, "nenhum arquivo")
end
