use nebula::lexer::Lexer;
use nebula::parser;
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
        Some("parse") => {
            let caminho = argumentos
                .next()
                .ok_or_else(|| "Uso: nebula parse <arquivo.nbx>".to_string())?;

            if argumentos.next().is_some() {
                return Err("Informe apenas um arquivo por execucao.".to_string());
            }

            let codigo = fs::read_to_string(&caminho)
                .map_err(|erro| format!("Nao foi possivel ler '{caminho}': {erro}"))?;

            let programa = parser::analisar(&codigo).map_err(|erro| erro.to_string())?;
            println!("{programa:#?}");
            Ok(())
        }
        Some("run") => {
            let caminho = argumentos.next().ok_or_else(|| "Uso: nebula run <arquivo.nbx> [argumentos...]".to_string())?;
            let codigo = fs::read_to_string(&caminho)
                .map_err(|erro| format!("Nao foi possivel ler '{caminho}': {erro}"))?;
            let programa = parser::analisar(&codigo).map_err(|erro| erro.to_string())?;
            let argumentos = argumentos.collect::<Vec<_>>();
            nebula::interpretador::Interpretador::executar(&programa, argumentos)
                .map_err(|erro| erro.to_string())?;
            Ok(())
        }
        Some("check") => {
            let caminho = argumentos
                .next()
                .ok_or_else(|| "Uso: nebula check <arquivo.nbx>".to_string())?;

            if argumentos.next().is_some() {
                return Err("Informe apenas um arquivo por execucao.".to_string());
            }

            let codigo = fs::read_to_string(&caminho)
                .map_err(|erro| format!("Nao foi possivel ler '{caminho}': {erro}"))?;
            let programa = parser::analisar(&codigo).map_err(|erro| erro.to_string())?;
            let resultado = nebula::semantica::analisar(&programa);

            if resultado.valido() {
                println!("Analise semantica concluida: nenhum erro encontrado.");
                Ok(())
            } else {
                for erro in &resultado.erros {
                    eprintln!("{erro}");
                }
                Err(format!("{} erro(s) semantico(s) encontrado(s).", resultado.erros.len()))
            }
        }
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
            "Uso: nebula tokens <arquivo.nbx> | nebula parse <arquivo.nbx> | nebula check <arquivo.nbx> | nebula run <arquivo.nbx> [argumentos...] | nebula --version"
                .to_string(),
        ),
    }
}
