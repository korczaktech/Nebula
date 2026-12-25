mod ast;
mod lexer;
mod token;

use lexer::Lexer;
use std::{env, fs, process};

fn main() {
    if let Err(erro) = executar() {
        eprintln!("Erro: {erro}");
        process::exit(1);
    }
}

fn executar() -> Result<(), String> {
    let mut argumentos = env::args().skip(1);
    let comando = argumentos.next();

    match comando.as_deref() {
        Some("tokens") => {
            let caminho = argumentos
                .next()
                .ok_or_else(|| "Uso: nebula tokens <arquivo.nbx>".to_string())?;

            if argumentos.next().is_some() {
                return Err("Informe apenas um arquivo por execucao.".to_string());
            }

            let codigo = fs::read_to_string(&caminho)
                .map_err(|erro| format!("Nao foi possivel ler '{caminho}': {erro}"))?;

            let tokens = Lexer::novo(&codigo)
                .tokenizar()
                .map_err(|erro| erro.to_string())?;

            for token in tokens {
                println!(
                    "{}:{}  {:?}  {:?}",
                    token.linha, token.coluna, token.tipo, token.valor
                );
            }

            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("Nebula Compiler 0.1.0");
            Ok(())
        }
        _ => Err(
            "Uso: nebula tokens <arquivo.nbx> | nebula --version".to_string()
        ),
    }
}
