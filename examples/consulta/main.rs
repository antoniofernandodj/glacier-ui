//! Consulta assíncrona no ViewModel (`queries`), contra um servidor HTTP **real**: uma thread
//! deste processo (ver `servidor.rs`), que responde mais devagar quanto mais curta é a busca.
//!
//! Digite depressa: a resposta de "c" fica pronta depois da de "caneca", e não a sobrescreve.
//! Busque "erro" para ver a falha e o "Tentar de novo".
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --example consulta`
//! Testar: `GLACIER_TEST=examples/consulta/tests cargo run --example consulta`

mod servidor;

fn main() {
    let porta = servidor::iniciar();
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/consulta/app.gv")
        .main(move |motor| motor.define_data("api", &format!("http://127.0.0.1:{porta}")))
        .run();
}
