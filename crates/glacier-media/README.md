# glacier-media

Toca vídeo e áudio pela libmpv, sem interface nenhuma: quem desenha é quem usa.

- **Sessões**: abrir, tocar, pausar, avançar, escolher faixa, somar legenda. Nenhuma chamada espera.
- **Legendas**: a de dentro, a de um arquivo (texto em qualquer codificação, PGS, VobSub, `.zip`, `.gz`) e a que está ao
  lado do vídeo; estilo, atraso e posição.
- **Quadro em memória**, em RGBX, no tamanho pedido e com a legenda já desenhada. No Linux, a placa o converte e reduz.
- **`Fonte`**: toca de qualquer origem que saiba ler e pular (um torrent, um zip), sem servidor HTTP.
- **Motor falso**, com o relógio na mão do teste.

```rust,no_run
use glacier_media::{Comando, Midia, Sessao, Status, Tamanho, mpv};
use std::time::Duration;

let sessao = Sessao::nova(mpv::motor(), |aviso| println!("{aviso:?}"));
sessao.tamanho(Some(Tamanho::new(1280, 720)));
sessao.abrir(Midia::arquivo("filme.mkv"));
sessao.esperar(Duration::from_secs(10), |e| e.status == Status::Tocando);
sessao.comando(Comando::IrPara(90.0));
let quadro = sessao.tela().atual(); // o mais novo
```

A libmpv **não é linkada**: é procurada quando a primeira sessão abre, e a falta dela é um erro que diz
como instalar. `GLACIER_LIBMPV` aponta para uma em outro lugar.

`GLACIER_HWDEC` escolhe o decodificador da placa (o `hwdec` da mpv); sem ela vale `auto-copy-safe`, e `no` decodifica na
CPU. Use as formas `-copy`, como `vaapi-copy`.

O que entra é arquivo local e `127.0.0.1`. Outro endereço pede `Midia::rede(true)`. Playlist e arquivo que
aponta para outro são recusados. Os detalhes e o que ainda falta estão em
[`docs/PLANO_PLAYER_VIDEO.md`](https://github.com/antoniofernandodj/glacier-ui/blob/main/docs/PLANO_PLAYER_VIDEO.md).

```sh
cargo run -p glacier-media --example media -- filme.mkv
cargo test -p glacier-media          # a matriz de formatos pede libmpv e ffmpeg
```
