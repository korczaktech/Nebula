use crate::ast::visitante::{self, Visitante};
use crate::ast::*;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroAst {
    pub codigo: &'static str,
    pub mensagem: String,
    pub intervalo: Intervalo,
}

impl ErroAst {
    fn novo(codigo: &'static str, mensagem: impl Into<String>, intervalo: Intervalo) -> Self {
        Self {
            codigo,
            mensagem: mensagem.into(),
            intervalo,
        }
    }
}

pub fn validar(programa: &Programa) -> Vec<ErroAst> {
    let mut auditor = Auditor::default();
    if !programa.intervalo.valido() {
        auditor.erros.push(ErroAst::novo(
            "AST001",
            "Intervalo do programa invertido.",
            programa.intervalo,
        ));
    }
    visitante::visitar(&mut auditor, programa);
    auditor.erros
}

#[derive(Default)]
struct Auditor {
    erros: Vec<ErroAst>,
}

impl Auditor {
    fn intervalo(&mut self, intervalo: Intervalo, contexto: &str) {
        if !intervalo.valido() {
            self.erros.push(ErroAst::novo(
                "AST001",
                format!("Intervalo invalido em {contexto}."),
                intervalo,
            ));
        }
    }

    fn nome(&mut self, nome: &str, contexto: &str, intervalo: Intervalo) {
        if nome.trim().is_empty() {
            self.erros.push(ErroAst::novo(
                "AST002",
                format!("Nome vazio em {contexto}."),
                intervalo,
            ));
        }
    }

    fn duplicados<'a>(
        &mut self,
        nomes: impl IntoIterator<Item = &'a str>,
        contexto: &str,
        intervalo: Intervalo,
    ) {
        let mut vistos = HashSet::new();
        for nome in nomes {
            if !vistos.insert(nome) {
                self.erros.push(ErroAst::novo(
                    "AST003",
                    format!("Nome duplicado '{nome}' em {contexto}."),
                    intervalo,
                ));
            }
        }
    }
}

impl Visitante for Auditor {
    fn visitar_item(&mut self, no: &Item) {
        visitante::caminhar_item(self, no);
    }

    fn visitar_declaracao(&mut self, no: &Declaracao) {
        match no {
            Declaracao::Importacao(x) => {
                self.nome(&x.biblioteca, "importacao", x.intervalo);
                self.nome(&x.recurso, "importacao", x.intervalo);
                self.intervalo(x.intervalo, "importacao");
            }
            Declaracao::Modulo(x) => self.visitar_modulo(x),
            Declaracao::Variavel(x) => self.visitar_variavel(x),
            Declaracao::Constante(x) => self.visitar_constante(x),
            Declaracao::Estrutura(x) => self.visitar_estrutura(x),
            Declaracao::Enumeracao(x) => self.visitar_enumeracao(x),
            Declaracao::Funcao(x) => self.visitar_funcao(x),
        }
    }

    fn visitar_modulo(&mut self, no: &Modulo) {
        self.nome(&no.nome, "modulo", no.intervalo);
        self.intervalo(no.intervalo, "modulo");
        visitante::caminhar_modulo(self, no);
    }

    fn visitar_variavel(&mut self, no: &Variavel) {
        self.nome(&no.nome, "variavel", no.intervalo);
        self.intervalo(no.intervalo, "variavel");
        self.intervalo(no.inicializador.intervalo, "inicializador");
        visitante::caminhar_variavel(self, no);
    }

    fn visitar_constante(&mut self, no: &Constante) {
        self.nome(&no.nome, "constante", no.intervalo);
        self.intervalo(no.intervalo, "constante");
        self.intervalo(no.valor.intervalo, "valor da constante");
        visitante::caminhar_constante(self, no);
    }

    fn visitar_estrutura(&mut self, no: &Estrutura) {
        self.nome(&no.nome, "estrutura", no.intervalo);
        self.intervalo(no.intervalo, "estrutura");
        self.duplicados(
            no.campos.iter().map(|x| x.nome.as_str()),
            "estrutura",
            no.intervalo,
        );
        for campo in &no.campos {
            self.nome(&campo.nome, "campo", campo.intervalo);
            self.intervalo(campo.intervalo, "campo");
        }
        visitante::caminhar_estrutura(self, no);
    }

    fn visitar_enumeracao(&mut self, no: &Enumeracao) {
        self.nome(&no.nome, "enumeracao", no.intervalo);
        self.intervalo(no.intervalo, "enumeracao");
        self.duplicados(
            no.variantes.iter().map(|x| x.nome.as_str()),
            "enumeracao",
            no.intervalo,
        );
        for variante in &no.variantes {
            self.nome(&variante.nome, "variante", variante.intervalo);
            self.intervalo(variante.intervalo, "variante");
        }
        visitante::caminhar_enumeracao(self, no);
    }

    fn visitar_funcao(&mut self, no: &Funcao) {
        self.nome(&no.nome, "funcao", no.intervalo);
        self.intervalo(no.intervalo, "funcao");
        self.duplicados(
            no.parametros.iter().map(|x| x.nome.as_str()),
            "parametros da funcao",
            no.intervalo,
        );
        for parametro in &no.parametros {
            self.nome(&parametro.nome, "parametro", parametro.intervalo);
            self.intervalo(parametro.intervalo, "parametro");
        }
        visitante::caminhar_funcao(self, no);
    }

    fn visitar_bloco(&mut self, no: &Bloco) {
        self.intervalo(no.intervalo, "bloco");
        visitante::caminhar_bloco(self, no);
    }

    fn visitar_instrucao(&mut self, no: &Instrucao) {
        match no {
            Instrucao::Atribuicao(x) => {
                self.nome(&x.nome, "atribuicao", x.intervalo);
                self.intervalo(x.intervalo, "atribuicao");
            }
            Instrucao::Retorno(x) => self.intervalo(x.intervalo, "retorno"),
            Instrucao::Exibicao(x) => self.intervalo(x.intervalo, "exibicao"),
            Instrucao::EscritaArquivo(x) => self.intervalo(x.intervalo, "escrita de arquivo"),
            Instrucao::Parar(x) | Instrucao::Continuar(x) => self.intervalo(*x, "controle de laco"),
            _ => {}
        }
        visitante::caminhar_instrucao(self, no);
    }

    fn visitar_condicional(&mut self, no: &Condicional) {
        self.intervalo(no.intervalo, "condicional");
        self.intervalo(no.condicao.intervalo, "condicao");
        visitante::caminhar_condicional(self, no);
    }

    fn visitar_enquanto(&mut self, no: &Enquanto) {
        self.intervalo(no.intervalo, "enquanto");
        self.intervalo(no.condicao.intervalo, "condicao do enquanto");
        visitante::caminhar_enquanto(self, no);
    }

    fn visitar_para(&mut self, no: &Para) {
        self.nome(&no.variavel, "variavel de iteracao", no.intervalo);
        self.intervalo(no.intervalo, "para");
        visitante::caminhar_para(self, no);
    }

    fn visitar_combinar(&mut self, no: &Combinar) {
        self.intervalo(no.intervalo, "combinar");
        for caso in &no.casos {
            self.intervalo(caso.intervalo, "caso");
            self.intervalo(caso.valor.intervalo, "valor do caso");
        }
        visitante::caminhar_combinar(self, no);
    }

    fn visitar_expressao(&mut self, no: &Expressao) {
        self.intervalo(no.intervalo, "expressao");
        match &no.tipo {
            ExpressaoTipo::Identificador(nome) => self.nome(nome, "identificador", no.intervalo),
            ExpressaoTipo::ConstrutorEstrutura { nome, campos } => {
                self.nome(nome, "construtor de estrutura", no.intervalo);
                self.duplicados(
                    campos.iter().map(|x| x.nome.as_str()),
                    "campos do construtor",
                    no.intervalo,
                );
                for campo in campos {
                    self.nome(&campo.nome, "campo do construtor", campo.intervalo);
                    self.intervalo(campo.intervalo, "campo do construtor");
                }
            }
            ExpressaoTipo::AcessoMembro { membro, .. } => self.nome(membro, "membro", no.intervalo),
            _ => {}
        }
        visitante::caminhar_expressao(self, no);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn intervalo() -> Intervalo {
        let p = Posicao::nova(1, 1, 0);
        Intervalo::vazio(p)
    }

    #[test]
    fn aceita_programa_vazio_com_intervalo_valido() {
        let programa = Programa::novo(vec![], intervalo());
        assert!(validar(&programa).is_empty());
    }

    #[test]
    fn detecta_nome_vazio_e_campos_duplicados() {
        let i = intervalo();
        let estrutura = Estrutura {
            nome: "Pessoa".into(),
            campos: vec![
                Campo {
                    nome: "nome".into(),
                    tipo: Tipo::Texto,
                    intervalo: i,
                },
                Campo {
                    nome: "nome".into(),
                    tipo: Tipo::Texto,
                    intervalo: i,
                },
                Campo {
                    nome: "".into(),
                    tipo: Tipo::Texto,
                    intervalo: i,
                },
            ],
            modificadores: Modificadores::default(),
            intervalo: i,
        };
        let programa = Programa::novo(vec![Item::Declaracao(Declaracao::Estrutura(estrutura))], i);
        let erros = validar(&programa);
        assert!(erros.iter().any(|x| x.codigo == "AST002"));
        assert!(erros.iter().any(|x| x.codigo == "AST003"));
    }

    #[test]
    fn detecta_parametros_repetidos() {
        let i = intervalo();
        let funcao = Funcao {
            nome: "somar".into(),
            parametros: vec![
                Parametro {
                    nome: "x".into(),
                    tipo: Tipo::Inteiro {
                        sinalizado: true,
                        largura: LarguraInteiro::Bits32,
                    },
                    intervalo: i,
                },
                Parametro {
                    nome: "x".into(),
                    tipo: Tipo::Inteiro {
                        sinalizado: true,
                        largura: LarguraInteiro::Bits32,
                    },
                    intervalo: i,
                },
            ],
            retorno: None,
            corpo: Bloco::novo(vec![], i),
            modificadores: Modificadores::default(),
            intervalo: i,
        };
        let programa = Programa::novo(vec![Item::Declaracao(Declaracao::Funcao(funcao))], i);
        assert!(validar(&programa).iter().any(|x| x.codigo == "AST003"));
    }
}
