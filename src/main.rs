use nebula::interpretador::Valor;
use nebula::lexer::Lexer;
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
            let projeto = nebula::projeto::Projeto::carregar(&caminho)
                .map_err(|erro| erro.to_string())?;
            println!("{:#?}", projeto.programa);
            println!(
                "Projeto analisado: {} arquivo(s), incluindo a entrada.",
                projeto.arquivos.len() + 1
            );
            Ok(())
        }
        Some("run") => {
            let caminho = argumentos
                .next()
                .ok_or_else(|| "Uso: nebula run <arquivo.nbx> [argumentos...]".to_string())?;
            let argumentos = argumentos.collect::<Vec<_>>();
            let projeto = nebula::projeto::Projeto::carregar(&caminho)
                .map_err(|erro| erro.to_string())?;
            let resultado =
                nebula::interpretador::Interpretador::executar(&projeto.programa, argumentos)
                    .map_err(|erro| erro.to_string())?;
            validar_resultado_programa(&resultado.valor)
        }
        Some("check") => {
            let caminho = argumentos
                .next()
                .ok_or_else(|| "Uso: nebula check <arquivo.nbx>".to_string())?;
            if argumentos.next().is_some() {
                return Err("Informe apenas um arquivo por execucao.".to_string());
            }
            let projeto = nebula::projeto::Projeto::carregar(&caminho)
                .map_err(|erro| erro.to_string())?;
            let resultado = nebula::semantica::analisar(&projeto.programa);
            if resultado.valido() {
                println!(
                    "Analise semantica concluida: nenhum erro encontrado em {} arquivo(s).",
                    projeto.arquivos.len() + 1
                );
                Ok(())
            } else {
                for erro in &resultado.erros {
                    eprintln!("{erro}");
                }
                Err(format!(
                    "{} erro(s) semantico(s) encontrado(s).",
                    resultado.erros.len()
                ))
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
            if argumentos.next().is_some() {
                return Err("O comando --version nao recebe argumentos.".to_string());
            }
            println!("Nebula Compiler 0.1.0");
            Ok(())
        }
        Some("--help") | Some("-h") => {
            if argumentos.next().is_some() {
                return Err("O comando --help nao recebe argumentos.".to_string());
            }
            println!(
                "Nebula Compiler 0.1.0\n\nUso:\n  nebula tokens <arquivo.nbx>\n  nebula parse <arquivo.nbx>\n  nebula check <arquivo.nbx>\n  nebula emit-c <arquivo.nbx> [-o arquivo.c]\n  nebula build <arquivo.nbx> [-o executavel]\n  nebula run <arquivo.nbx> [argumentos...]\n  nebula --version | -V\n  nebula --help | -h"
            );
            Ok(())
        }
        _ => Err(
            "Uso: nebula tokens <arquivo.nbx> | nebula parse <arquivo.nbx> | nebula check <arquivo.nbx> | nebula run <arquivo.nbx> [argumentos...] | nebula --version | nebula --help"
                .to_string(),
        ),
    }
}

fn validar_resultado_programa(valor: &Valor) -> Result<(), String> {
    let Valor::Estrutura { tipo, campos } = valor else {
        return Ok(());
    };

    if tipo != "ResultadoExecucao" && !tipo.ends_with(".ResultadoExecucao") {
        return Ok(());
    }

    match campos.get("ok") {
        Some(Valor::Booleano(true)) => Ok(()),
        Some(Valor::Booleano(false)) => {
            let mensagem = campos
                .get("mensagem")
                .map(ToString::to_string)
                .unwrap_or_default();
            if mensagem.is_empty() {
                Err("O programa terminou com um resultado de erro.".to_string())
            } else {
                Err(mensagem)
            }
        }
        _ => Err("ResultadoExecucao possui o campo 'ok' ausente ou invalido.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::validar_resultado_programa;
    use nebula::interpretador::Valor;
    use std::collections::HashMap;

    fn resultado(ok: bool, mensagem: &str) -> Valor {
        Valor::Estrutura {
            tipo: "sistema.ResultadoExecucao".to_string(),
            campos: HashMap::from([
                ("ok".to_string(), Valor::Booleano(ok)),
                ("mensagem".to_string(), Valor::Texto(mensagem.to_string())),
            ]),
        }
    }

    #[test]
    fn resultado_de_sucesso_preserva_codigo_zero() {
        assert!(validar_resultado_programa(&resultado(true, "")).is_ok());
    }

    #[test]
    fn resultado_de_erro_propagado_ao_processo() {
        assert_eq!(
            validar_resultado_programa(&resultado(false, "falha esperada")),
            Err("falha esperada".to_string())
        );
    }

    #[test]
    fn resultado_sem_campo_ok_e_rejeitado() {
        let valor = Valor::Estrutura {
            tipo: "ResultadoExecucao".to_string(),
            campos: HashMap::from([("mensagem".to_string(), Valor::Texto("falha".to_string()))]),
        };
        assert!(validar_resultado_programa(&valor).is_err());
    }

    #[test]
    fn outras_estruturas_nao_alteram_o_codigo_de_saida() {
        let valor = Valor::Estrutura {
            tipo: "OutroResultado".to_string(),
            campos: HashMap::new(),
        };
        assert!(validar_resultado_programa(&valor).is_ok());
    }
}
