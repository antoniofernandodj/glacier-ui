### Rede

#### `fetch(url, opts?) -> { ok, status, body, error }` — **suspende**

```lua
local res = fetch("https://api.exemplo/itens")
if not res.ok then
    toast({ message = `falhou: {res.error}`, kind = "error" })
    return
end
local dados = json.decode(res.body)
```

```lua
-- POST com corpo e cabeçalhos
local res = fetch(url, {
    method = "POST",                                  -- default "GET"
    headers = { ["Content-Type"] = "application/json",
                Authorization = `Bearer {token}` },
    body = json.encode({ nome = "api" }),
    user_agent = "meu-app/1.0",                       -- atalho para o header
})
```

| campo de `opts` | o que é |
|---|---|
| `method` | `"GET"` (default), `"POST"`, … |
| `headers` | tabela `{ [nome] = valor }` |
| `body` | corpo textual |
| `body_base64` | corpo **binário** em base64; vence o `body` |
| `body_file` | caminho de um arquivo: o corpo é o conteúdo **cru** dele, lido pelo motor ao enviar (sem base64, sem passar pelo Lua); vence `body` e `body_base64` |
| `max_redirects` | segue até N redirecionamentos (301/302/303/307/308); padrão `0` devolve o 3xx. Nunca desce de https para http; outro host esquece `Authorization`/`Cookie` |
| `max_bytes` | teto para o corpo da **resposta**; passou, `ok=false` sem encher memória/disco (vale também no `download_file`) |
| `user_agent` | atalho para o header (um `headers` explícito ganha) |
| `timeout` | teto em **milissegundos** para a requisição inteira; estourado, `ok=false`, `status=0`, `error="timeout após …"` |
| `response = "base64"` | só para `file://`: devolve bytes em base64 em vez de texto |
| `cookies` | `false` ignora o jar de cookies neste pedido (ligado por padrão) |
| `signal` | um `abort_controller()`: `ctl:abort()` cancela o pedido |
| `multipart` | `{ fields = {…}, files = {{ name, path, filename?, content_type? }} }` → `multipart/form-data` |

`res.ok` é o que se testa — `status` é o código HTTP e `error` traz a mensagem
quando a requisição nem chegou a responder. **`url` aceita `file://`**, que é
como se lê um arquivo local (a escrita é `write_file`).

**Cookies, `multipart` e cancelamento do `fetch`:**

```lua
-- Cookies: um jar por HOST, em memória. O Set-Cookie é guardado e o Cookie vai sozinho.
fetch("https://api.exemplo/login", { method = "POST", body = creds })   -- guarda a sessão
local perfil = fetch("https://api.exemplo/perfil")                       -- a sessão vai junto
fetch(url, { cookies = false })        -- este pedido ignora o jar
clear_cookies()                        -- esvazia tudo; clear_cookies("api.exemplo") só um host

-- Upload: campos + arquivos do disco, lidos no envio (sem travar a janela).
local up = fetch(url, { method = "POST", multipart = {
    fields = { titulo = "olá" },
    files = { { name = "anexo", path = "relatorio.pdf", content_type = "application/pdf" } },
} })

-- Cancelar: o controle vai em `signal`; abort() pode vir de um botão ou de um timer.
local ctl = abort_controller()
after(5000, function() ctl:abort() end)
local res = fetch(url, { signal = ctl })
if res.error == "cancelado" then … end   -- ok = false, status = 0
```

O cookie só vai para o **host que o definiu** (o `Domain` é ignorado); vale `Path`,
`Secure` (só em `https`) e `Max-Age` (`<= 0` apaga). `Expires`/`SameSite` não são lidos, e o
jar não vai para o disco. Um `Cookie` escrito em `headers` vence o jar. O multipart lê cada
arquivo **inteiro em memória**. `sse` e `websocket` não usam o jar nem o `signal`.
O exemplo `rede_completa` roda tudo isso contra `tools/servidor_rede.py` (que ele mesmo liga e desliga); `rede_progresso` mostra o `on_progress` com uma barra.

#### `http(base_url?, opts?) -> client` — um cliente reutilizável sobre o `fetch`

Quando um script fala com a **mesma API em vários lugares**, criar um `http`
uma vez tira a repetição de base_url, cabeçalhos, timeout e tratamento de erro
de cada chamada. É "orientado a objeto": um construtor, setters encadeáveis,
interceptors e derivação. Todo método de chamada (`:get`, `:post`, …)
**suspende**, como o `fetch` cru.

```lua
-- Um cliente para a API inteira (num módulo, para reusar entre handlers).
local api = http("https://api.exemplo.com/v1", {
    headers = { Accept = "application/json" },
    timeout = 8000,        -- ms, por requisição
    retries = 2,           -- tentativas EXTRAS em falha de rede / 429 / 5xx
})

api:set_header("Authorization", `Bearer {token}`)   -- encadeável (devolve o cliente)
   :on_request(function(req)                         -- roda antes de cada fetch
       req.headers["X-Trace-Id"] = trace_id()
       return req                                    -- devolva a tabela (mutada ou nova)
   end)
   :on_response(function(res) return res end)        -- roda depois, com res.json pronto
   :on_error(function(err)                           -- resultado final não-ok, após os retries
       toast({ message = err.error, kind = "error" })
   end)

local r = api:get("/itens", { query = { page = 1 } })   -- ?page=1, já url-encoded
local r = api:post("/itens", { nome = "x" })            -- body tabela → JSON + Content-Type
if r.ok then usar(r.json) end                           -- r.json = corpo já decodificado
```

**O construtor e o `opts`:**

| campo | o que é |
|---|---|
| `base_url` (1º arg) | prefixo de todo `path`. Um `path` que já é `http(s)://…` **ignora** a base |
| `headers` | cabeçalhos de base; um `headers` na chamada tem prioridade, chave a chave |
| `query` | query params de base; idem, mesclados com os da chamada |
| `timeout` | ms, por requisição — desce para o `fetch` |
| `retries` | tentativas **extras** (0 = uma tentativa). Reenvia enquanto `status == 0`, `429` ou `>= 500` — só métodos idempotentes (`GET/HEAD/OPTIONS/PUT/DELETE/QUERY`); um `POST`/`PATCH` não é refeito sozinho |
| `retry_on` | `function(res) -> boolean` — sobrescreve o critério de retry |
| `cookies` | `false` faz este cliente ignorar o jar (um `cookies` na chamada tem prioridade) |

**Setters (encadeáveis, cada um devolve o cliente):** `set_base_url`,
`set_header(k, v)`, `set_headers(t)`, `remove_header(k)`, `set_query(k, v)`,
`set_timeout(ms)`, `set_retries(n)`, `set_retry_on(fn)`, `set_cookies(bool)`, e
`client:clear_cookies()` (esvazia os cookies do host da `base_url`).

**Interceptors** (rodam na ordem de registro):

- `on_request(fn)` — `fn(req)` recebe `{ method, path, headers, query, body, timeout }`; muta e/ou devolve a tabela.
- `on_response(fn)` — `fn(res)` recebe a resposta já enriquecida (com `res.json`); pode devolver outra.
- `on_error(fn)` — `fn(err)` com `{ status, error, url, method, attempt, body }`, quando o resultado final (depois dos retries) tem `ok == false`.

**Chamadas** — todas suspendem e devolvem a resposta:

| método | |
|---|---|
| `client:get(path, spec?)` / `:delete` / `:head` / `:options` | — |
| `client:query(path, body, spec?)` | o método HTTP `QUERY` (RFC 10008): seguro e idempotente, a consulta no corpo. Sem corpo ou sem `Content-Type` o cliente nem envia (`ok = false`, `status = 0`) |
| `client:post(path, body?, spec?)` / `:put` / `:patch` | `body` tabela → `json.encode` + `Content-Type: application/json` |
| `client:request(spec)` | a forma geral: `{ method, path, url?, headers?, query?, body?, timeout?, cookies?, signal?, multipart? }` |

`on_progress = function(p)` recebe `{ phase = "upload"|"download", done, total?, fraction? }` (também no `fetch`); `signal` (um `abort_controller()`) cancela a chamada — e **não** a repete, mesmo com `retries`.
`multipart` envia `multipart/form-data` pela `base_url` do cliente: `api:post("/upload", nil, { multipart = … })`.

**A resposta** é a do `fetch` (`{ ok, status, body, error }`) mais:

- `res.json` — o corpo decodificado, ou `nil` se não era JSON;
- `res.request` — `{ method, url }` da chamada que a produziu.

**Clientes derivados:** `api:extend("/admin", { headers = { ["X-Role"] = "root" } })`
devolve um cliente novo com a `base_url` estendida, os headers/query/timeout/
retries mesclados e **os interceptors do pai copiados** (o filho acrescenta sem
afetar o pai).

**Em Rust** o mesmo existe em `glacier_ui::net::Client` (`get/post/put/patch/delete/head/options/query` → `.header/.param/.json/.multipart/.abort/.send().await`); ver `docs/REDE.md`.

**O que ele não faz:** cabeçalhos da resposta (o `fetch` não os devolve)
e backoff **entre** retries (os reenvios são imediatos — para
espaçar, componha com `after`).

#### `sse(url, opts?) -> handle` e `websocket(url, opts?) -> handle`

Não suspendem: abrem o stream e devolvem o handle na hora. Os eventos chegam
pelos callbacks.

```lua
local stream = sse("https://api.exemplo/eventos", {
    headers    = { Authorization = `Bearer {token}` },
    on_open    = function() ctx.status = "conectado" end,
    on_message = function(data)
        local ev = json.decode(data)
        ctx.ultimo = ev.texto
    end,
    on_error   = function(msg) ctx.status = `erro: {msg}` end,
    on_close   = function() ctx.status = "desconectado" end,
})

stream:close()
```

`websocket` tem a mesma forma, mais `stream:send("texto")` para escrever na
conexão viva. Guarde o handle (num módulo) se precisar fechar depois.

Por padrão o stream vive até a **janela** fechar, mesmo que o usuário saia da
tela que o abriu. `scope = "screen"` o prende à tela: o motor o fecha ao sair
dela (depois do `on_leave`) e chama o `on_close`. Abra esses streams em
`on_enter` — veja "Ciclo de vida" em Navegação e janelas. `stream:close()`
também dispara o `on_close`.
