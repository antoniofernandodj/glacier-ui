//! `GET /produtos?q=<termo>`, só com a std. Cada resposta é impressa no terminal: é onde se vê
//! que um pedido cancelado chegou ao servidor e não chegou à tela.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const PRODUTOS: &[(u32, &str, u32)] = &[
    (1, "caneca", 32),
    (2, "caneta", 6),
    (3, "caderno", 24),
    (4, "camiseta", 59),
    (5, "mochila", 180),
    (6, "garrafa", 75),
    (7, "adesivo", 4),
];

/// Sobe o servidor em `127.0.0.1:<porta livre>` e devolve a porta.
pub fn iniciar() -> u16 {
    let ouvinte = TcpListener::bind("127.0.0.1:0").expect("bind");
    let porta = ouvinte.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for conexao in ouvinte.incoming().flatten() {
            std::thread::spawn(move || atender(conexao));
        }
    });
    porta
}

fn atender(mut conexao: TcpStream) {
    let mut buf = [0u8; 2048];
    let Ok(n) = conexao.read(&mut buf) else {
        return;
    };
    let pedido = String::from_utf8_lossy(&buf[..n]);
    let caminho = pedido.split_whitespace().nth(1).unwrap_or("/");
    let termo = caminho.split_once("q=").map_or("", |(_, q)| q);

    // Quanto mais curto o termo, mais demora: a resposta velha chega por último.
    std::thread::sleep(Duration::from_millis(match termo.len() {
        0 | 1 => 1500,
        2 => 900,
        _ => 300,
    }));

    let (status, corpo) = if termo == "erro" {
        ("500 Internal Server Error", "{}".to_string())
    } else {
        ("200 OK", produtos(termo))
    };
    let enviou = write!(
        conexao,
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    println!(
        "[servidor] {caminho} -> {status}{}",
        if enviou.is_ok() {
            ""
        } else {
            " (cliente já saiu)"
        }
    );
}

fn produtos(termo: &str) -> String {
    let itens: Vec<String> = PRODUTOS
        .iter()
        .filter(|(_, nome, _)| nome.contains(termo))
        .map(|(id, nome, preco)| format!(r#"{{"id":{id},"nome":"{nome}","preco":{preco}}}"#))
        .collect();
    format!("[{}]", itens.join(","))
}
