//! Carregamento e composição de projetos Nebula com módulos externos.

use crate::ast::{Declaracao, Importacao, Item, Modulo, Programa};
use crate::parser;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

const LIMITE_MODULOS: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroProjeto {
    pub mensagem: String,
    pub caminho: Option<PathBuf>,
}

impl fmt::Display for ErroProjeto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(caminho) = &self.caminho {
            write!(f, "{}: {}", caminho.display(), self.mensagem)
        } else {
            f.write_str(&self.mensagem)
        }
    }
}

impl std::error::Error for ErroProjeto {}

#[derive(Clone, Debug)]
pub struct Projeto {
    pub entrada: PathBuf,
    pub programa: Programa,
    pub arquivos: Vec<PathBuf>,
}

#[derive(Default)]
struct Carregador {
    carregados: HashMap<PathBuf, Modulo>,
    em_carregamento: Vec<PathBuf>,
    arquivos: Vec<PathBuf>,
    nomes: HashMap<String, PathBuf>,
}

impl Projeto {
    /// Carrega o arquivo de entrada e todos os módulos importados recursivamente.
    pub fn carregar(caminho: impl AsRef<Path>) -> Result<Self, ErroProjeto> {
        let entrada = caminho
            .as_ref()
            .canonicalize()
            .map_err(|erro| ErroProjeto {
                mensagem: format!("Nao foi possivel localizar o arquivo de entrada: {erro}"),
                caminho: Some(caminho.as_ref().to_path_buf()),
            })?;
        if !entrada.is_file() {
            return Err(ErroProjeto {
                mensagem: "O caminho de entrada nao e um arquivo regular.".into(),
                caminho: Some(entrada),
            });
        }

        let codigo = fs::read_to_string(&entrada).map_err(|erro| ErroProjeto {
            mensagem: format!("Nao foi possivel ler o arquivo: {erro}"),
            caminho: Some(entrada.clone()),
        })?;
        let mut programa = parser::analisar(&codigo).map_err(|erro| ErroProjeto {
            mensagem: erro.to_string(),
            caminho: Some(entrada.clone()),
        })?;

        let mut carregador = Carregador::default();
        let imports = imports_diretos(&programa.itens);
        let mut modulos = Vec::new();
        for importacao in imports {
            let modulo = carregador.carregar_modulo(&entrada, &importacao)?;
            modulos.push(Item::Declaracao(Declaracao::Modulo(modulo)));
        }

        modulos.append(&mut programa.itens);
        programa.itens = modulos;
        Ok(Self {
            entrada,
            programa,
            arquivos: carregador.arquivos,
        })
    }
}

impl Carregador {
    fn carregar_modulo(
        &mut self,
        importador: &Path,
        importacao: &Importacao,
    ) -> Result<Modulo, ErroProjeto> {
        let caminho = resolver_caminho(importador, &importacao.biblioteca)?;
        if self.em_carregamento.contains(&caminho) {
            let mut ciclo = self
                .em_carregamento
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>();
            ciclo.push(caminho.display().to_string());
            return Err(ErroProjeto {
                mensagem: format!("Ciclo de importacao detectado: {}", ciclo.join(" -> ")),
                caminho: Some(caminho),
            });
        }
        if let Some(modulo) = self.carregados.get(&caminho) {
            return Ok(modulo.clone());
        }
        if self.carregados.len() >= LIMITE_MODULOS {
            return Err(ErroProjeto {
                mensagem: format!("Limite de {LIMITE_MODULOS} modulos por projeto excedido."),
                caminho: Some(caminho),
            });
        }
        if let Some(caminho_existente) = self.nomes.get(&importacao.biblioteca) {
            if caminho_existente != &caminho {
                return Err(ErroProjeto {
                    mensagem: format!(
                        "O nome de modulo '{}' resolve para mais de um arquivo no mesmo projeto.",
                        importacao.biblioteca
                    ),
                    caminho: Some(caminho),
                });
            }
        } else {
            self.nomes
                .insert(importacao.biblioteca.clone(), caminho.clone());
        }

        self.em_carregamento.push(caminho.clone());
        let codigo = fs::read_to_string(&caminho).map_err(|erro| ErroProjeto {
            mensagem: format!("Falha ao ler modulo '{}': {erro}", importacao.biblioteca),
            caminho: Some(caminho.clone()),
        })?;
        let mut programa = parser::analisar(&codigo).map_err(|erro| ErroProjeto {
            mensagem: format!(
                "Erro ao analisar modulo '{}': {erro}",
                importacao.biblioteca
            ),
            caminho: Some(caminho.clone()),
        })?;

        let imports = imports_diretos(&programa.itens);
        let mut dependencias = Vec::new();
        for dependencia in imports {
            let modulo = self.carregar_modulo(&caminho, &dependencia)?;
            dependencias.push(Item::Declaracao(Declaracao::Modulo(modulo)));
        }
        dependencias.append(&mut programa.itens);
        programa.itens = dependencias;

        let nome = importacao.biblioteca.clone();
        let modulo = Modulo {
            nome,
            modificadores: Default::default(),
            itens: programa.itens,
            intervalo: programa.intervalo,
        };
        self.em_carregamento.pop();
        self.arquivos.push(caminho.clone());
        self.carregados.insert(caminho, modulo.clone());
        Ok(modulo)
    }
}

fn imports_diretos(itens: &[Item]) -> Vec<Importacao> {
    let mut nomes = HashSet::new();
    itens
        .iter()
        .filter_map(|item| match item {
            Item::Declaracao(Declaracao::Importacao(importacao))
                if nomes.insert(importacao.biblioteca.clone()) =>
            {
                Some(importacao.clone())
            }
            _ => None,
        })
        .collect()
}

fn resolver_caminho(importador: &Path, nome: &str) -> Result<PathBuf, ErroProjeto> {
    let identificador_valido = !nome.is_empty()
        && nome.chars().all(|c| c.is_alphanumeric() || c == '_')
        && !nome.contains("..");
    if !identificador_valido {
        return Err(ErroProjeto {
            mensagem: format!("Nome de modulo invalido: '{nome}'."),
            caminho: Some(importador.to_path_buf()),
        });
    }

    let diretorio = importador.parent().unwrap_or_else(|| Path::new("."));
    let raiz_diretorio = diretorio.canonicalize().unwrap_or_else(|_| diretorio.to_path_buf());
    let raiz_source = diretorio.join("..").join("source").canonicalize().ok();
    let mut candidatos = vec![
        diretorio.join(format!("{nome}.nbx")),
        diretorio.join(nome).join("main.nbx"),
        diretorio.join(nome).join("mod.nbx"),
        diretorio.join(nome).join(format!("{nome}.nbx")),
    ];
    if let Some(source) = &raiz_source {
        candidatos.extend([
            source.join(format!("{nome}.nbx")),
            source.join(nome).join("main.nbx"),
            source.join(nome).join("mod.nbx"),
            source.join(nome).join(format!("{nome}.nbx")),
        ]);
    }
    for candidato in candidatos {
        if candidato.is_file() {
            let caminho = candidato.canonicalize().map_err(|erro| ErroProjeto {
                mensagem: format!("Nao foi possivel resolver o caminho do modulo: {erro}"),
                caminho: Some(candidato.clone()),
            })?;
            let dentro_do_diretorio = caminho.starts_with(&raiz_diretorio);
            let dentro_de_source = raiz_source
                .as_ref()
                .is_some_and(|raiz| caminho.starts_with(raiz));
            if !dentro_do_diretorio && !dentro_de_source {
                return Err(ErroProjeto {
                    mensagem: "O modulo resolvido esta fora da arvore do projeto.".into(),
                    caminho: Some(caminho),
                });
            }
            return Ok(caminho);
        }
    }
    Err(ErroProjeto {
        mensagem: format!(
            "Modulo '{nome}' nao encontrado. Caminhos aceitos: '{nome}.nbx', '{nome}/main.nbx', '{nome}/mod.nbx' ou '{nome}/{nome}.nbx'."
        ),
        caminho: Some(diretorio.to_path_buf()),
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct DiretorioTemporario(PathBuf);

    impl DiretorioTemporario {
        fn novo() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let caminho = std::env::temp_dir().join(format!("nebula-projeto-{nonce}"));
            fs::create_dir_all(&caminho).unwrap();
            Self(caminho)
        }

        fn escrever(&self, nome: &str, codigo: &str) {
            let caminho = self.0.join(nome);
            if let Some(pai) = caminho.parent() {
                fs::create_dir_all(pai).unwrap();
            }
            fs::write(caminho, codigo).unwrap();
        }
    }

    impl Drop for DiretorioTemporario {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn carrega_modulo_externo_e_preserva_importacao() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar token(gerar); funcao principal() -> vazio: { gerar(); };",
        );
        dir.escrever(
            "token.nbx",
            "publico funcao gerar() -> vazio: { exibir(\"ok\"); };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        assert_eq!(projeto.arquivos.len(), 1);
        assert!(projeto.programa.itens.iter().any(|item| matches!(
            item,
            Item::Declaracao(Declaracao::Modulo(modulo)) if modulo.nome == "token"
        )));
    }

    #[test]
    fn carrega_dependencias_recursivas() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar alpha(iniciar); funcao principal() -> vazio: { iniciar(); };",
        );
        dir.escrever(
            "alpha.nbx",
            "importar beta(ajudar); publico funcao iniciar() -> vazio: { ajudar(); };",
        );
        dir.escrever(
            "beta.nbx",
            "publico funcao ajudar() -> vazio: { exibir(\"ok\"); };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        assert_eq!(projeto.arquivos.len(), 2);
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "ok\n");
    }

    #[test]
    fn rejeita_modulo_inexistente() {
        let dir = DiretorioTemporario::novo();
        dir.escrever("main.nbx", "importar ausente(recurso);");
        let erro = Projeto::carregar(dir.0.join("main.nbx")).unwrap_err();
        assert!(erro.to_string().contains("nao encontrado"));
    }

    #[test]
    fn detecta_ciclo_de_importacao() {
        let dir = DiretorioTemporario::novo();
        dir.escrever("main.nbx", "importar alpha(iniciar);");
        dir.escrever("alpha.nbx", "importar beta(ajudar);");
        dir.escrever("beta.nbx", "importar alpha(iniciar);");
        let erro = Projeto::carregar(dir.0.join("main.nbx")).unwrap_err();
        assert!(erro.to_string().contains("Ciclo de importacao"));
    }

    #[test]
    fn aceita_modulo_em_diretorio_com_main() {
        let dir = DiretorioTemporario::novo();
        dir.escrever("main.nbx", "importar token(gerar);");
        dir.escrever(
            "token/main.nbx",
            "publico funcao gerar() -> vazio: { exibir(\"ok\"); };",
        );
        assert_eq!(
            Projeto::carregar(dir.0.join("main.nbx"))
                .unwrap()
                .arquivos
                .len(),
            1
        );
    }

    #[test]
    fn executa_funcao_importada_e_chamada_privada_do_mesmo_modulo() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar token(gerar); funcao principal() -> vazio: { gerar(); };",
        );
        dir.escrever(
            "token.nbx",
            "publico funcao gerar() -> vazio: { auxiliar(); }; funcao auxiliar() -> vazio: { exibir(\"ok\"); };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "ok\n");
    }

    #[test]
    fn executa_inicializacao_no_escopo_do_modulo() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar token(gerar); funcao principal() -> vazio: { gerar(); };",
        );
        dir.escrever(
            "token.nbx",
            "exibir(\"inicializado\"); publico funcao gerar() -> vazio: { exibir(\"executado\"); };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "inicializado\nexecutado\n");
    }

    #[test]
    fn importa_e_instancia_estruturas_e_enumeracoes_publicas() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar tipos(Pessoa); importar tipos(Estado); funcao principal() -> vazio: { variavel pessoa: Pessoa = Pessoa(nome = \"Ana\", idade = 1); exibir(pessoa.nome); exibir(Estado.Ativo); };",
        );
        dir.escrever(
            "tipos.nbx",
            "publico estrutura Pessoa: { nome: texto, idade: i32; }; publico sin Estado: { Ativo, Inativo };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "Ana\ntipos.Estado.Ativo\n");
    }

    #[test]
    fn inicializa_e_acessa_variaveis_privadas_do_modulo() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar dados(obter); funcao principal() -> vazio: { exibir(obter()); };",
        );
        dir.escrever(
            "dados.nbx",
            "variavel base: i32 = 4; variavel dobro: i32 = base * 2; publico funcao obter() -> i32: { retornar dobro; };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "8\n");
    }

    #[test]
    fn modulos_isolam_funcoes_privadas_com_nomes_iguais() {
        let dir = DiretorioTemporario::novo();
        dir.escrever(
            "main.nbx",
            "importar alpha(iniciar); importar beta(iniciar_beta); funcao principal() -> vazio: { iniciar(); iniciar_beta(); };",
        );
        dir.escrever(
            "alpha.nbx",
            "publico funcao iniciar() -> vazio: { auxiliar(); }; funcao auxiliar() -> vazio: { exibir(\"a\"); };",
        );
        dir.escrever(
            "beta.nbx",
            "publico funcao iniciar_beta() -> vazio: { auxiliar(); }; funcao auxiliar() -> vazio: { exibir(\"b\"); };",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        let resultado =
            crate::interpretador::Interpretador::executar(&projeto.programa, Vec::new()).unwrap();
        assert_eq!(resultado.saida, "a\nb\n");
    }

    #[test]
    fn importacoes_repetidas_nao_duplicam_o_modulo_carregado() {
        let dir = DiretorioTemporario::novo();
        dir.escrever("main.nbx", "importar token(gerar); importar token(outro);");
        dir.escrever(
            "token.nbx",
            "publico funcao gerar() -> vazio: {}; publico funcao outro() -> vazio: {};",
        );
        let projeto = Projeto::carregar(dir.0.join("main.nbx")).unwrap();
        assert_eq!(
            projeto
                .programa
                .itens
                .iter()
                .filter(|item| matches!(
                    item,
                    Item::Declaracao(Declaracao::Modulo(modulo)) if modulo.nome == "token"
                ))
                .count(),
            1
        );
    }
}
