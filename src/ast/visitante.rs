use crate::ast::*;

pub trait Visitante {
    fn visitar_programa(&mut self, no: &Programa) {
        caminhar_programa(self, no);
    }
    fn visitar_item(&mut self, no: &Item) {
        caminhar_item(self, no);
    }
    fn visitar_importacao(&mut self, no: &Importacao) {
        caminhar_importacao(self, no);
    }
    fn visitar_campo(&mut self, no: &Campo) {
        caminhar_campo(self, no);
    }
    fn visitar_variante(&mut self, no: &VarianteEnumeracao) {
        caminhar_variante(self, no);
    }
    fn visitar_parametro(&mut self, no: &Parametro) {
        caminhar_parametro(self, no);
    }
    fn visitar_atribuicao(&mut self, no: &Atribuicao) {
        caminhar_atribuicao(self, no);
    }
    fn visitar_retorno(&mut self, no: &Retorno) {
        caminhar_retorno(self, no);
    }
    fn visitar_exibicao(&mut self, no: &Exibicao) {
        caminhar_exibicao(self, no);
    }
    fn visitar_escrita_arquivo(&mut self, no: &EscritaArquivo) {
        caminhar_escrita_arquivo(self, no);
    }
    fn visitar_caso(&mut self, no: &Caso) {
        caminhar_caso(self, no);
    }
    fn visitar_valor_campo(&mut self, no: &ValorCampo) {
        caminhar_valor_campo(self, no);
    }
    fn visitar_literal(&mut self, _no: &Literal) {}
    fn visitar_declaracao(&mut self, no: &Declaracao) {
        caminhar_declaracao(self, no);
    }
    fn visitar_instrucao(&mut self, no: &Instrucao) {
        caminhar_instrucao(self, no);
    }
    fn visitar_expressao(&mut self, no: &Expressao) {
        caminhar_expressao(self, no);
    }
    fn visitar_tipo(&mut self, no: &Tipo) {
        caminhar_tipo(self, no);
    }
    fn visitar_bloco(&mut self, no: &Bloco) {
        caminhar_bloco(self, no);
    }
    fn visitar_funcao(&mut self, no: &Funcao) {
        caminhar_funcao(self, no);
    }
    fn visitar_modulo(&mut self, no: &Modulo) {
        caminhar_modulo(self, no);
    }
    fn visitar_variavel(&mut self, no: &Variavel) {
        caminhar_variavel(self, no);
    }
    fn visitar_constante(&mut self, no: &Constante) {
        caminhar_constante(self, no);
    }
    fn visitar_estrutura(&mut self, no: &Estrutura) {
        caminhar_estrutura(self, no);
    }
    fn visitar_enumeracao(&mut self, no: &Enumeracao) {
        caminhar_enumeracao(self, no);
    }
    fn visitar_condicional(&mut self, no: &Condicional) {
        caminhar_condicional(self, no);
    }
    fn visitar_enquanto(&mut self, no: &Enquanto) {
        caminhar_enquanto(self, no);
    }
    fn visitar_para(&mut self, no: &Para) {
        caminhar_para(self, no);
    }
    fn visitar_combinar(&mut self, no: &Combinar) {
        caminhar_combinar(self, no);
    }
}

pub fn visitar<V: Visitante + ?Sized>(visitante: &mut V, programa: &Programa) {
    visitante.visitar_programa(programa);
}

pub fn caminhar_programa<V: Visitante + ?Sized>(v: &mut V, n: &Programa) {
    for item in &n.itens {
        v.visitar_item(item);
    }
}
pub fn caminhar_item<V: Visitante + ?Sized>(v: &mut V, n: &Item) {
    match n {
        Item::Declaracao(d) => v.visitar_declaracao(d),
        Item::Instrucao(i) => v.visitar_instrucao(i),
    }
}
pub fn caminhar_declaracao<V: Visitante + ?Sized>(v: &mut V, n: &Declaracao) {
    match n {
        Declaracao::Importacao(x) => v.visitar_importacao(x),
        Declaracao::Modulo(x) => v.visitar_modulo(x),
        Declaracao::Variavel(x) => v.visitar_variavel(x),
        Declaracao::Constante(x) => v.visitar_constante(x),
        Declaracao::Estrutura(x) => v.visitar_estrutura(x),
        Declaracao::Enumeracao(x) => v.visitar_enumeracao(x),
        Declaracao::Funcao(x) => v.visitar_funcao(x),
    }
}
pub fn caminhar_importacao<V: Visitante + ?Sized>(_v: &mut V, _n: &Importacao) {}
pub fn caminhar_campo<V: Visitante + ?Sized>(v: &mut V, n: &Campo) {
    v.visitar_tipo(&n.tipo);
}
pub fn caminhar_variante<V: Visitante + ?Sized>(_v: &mut V, _n: &VarianteEnumeracao) {}
pub fn caminhar_parametro<V: Visitante + ?Sized>(v: &mut V, n: &Parametro) {
    v.visitar_tipo(&n.tipo);
}
pub fn caminhar_atribuicao<V: Visitante + ?Sized>(v: &mut V, n: &Atribuicao) {
    v.visitar_expressao(&n.alvo);
    v.visitar_expressao(&n.valor);
}
pub fn caminhar_retorno<V: Visitante + ?Sized>(v: &mut V, n: &Retorno) {
    if let Some(e) = &n.valor {
        v.visitar_expressao(e);
    }
}
pub fn caminhar_exibicao<V: Visitante + ?Sized>(v: &mut V, n: &Exibicao) {
    v.visitar_expressao(&n.valor);
}
pub fn caminhar_escrita_arquivo<V: Visitante + ?Sized>(v: &mut V, n: &EscritaArquivo) {
    v.visitar_expressao(&n.caminho);
    v.visitar_expressao(&n.conteudo);
}
pub fn caminhar_caso<V: Visitante + ?Sized>(v: &mut V, n: &Caso) {
    v.visitar_expressao(&n.valor);
    v.visitar_bloco(&n.corpo);
}
pub fn caminhar_valor_campo<V: Visitante + ?Sized>(v: &mut V, n: &ValorCampo) {
    v.visitar_expressao(&n.valor);
}

pub fn caminhar_modulo<V: Visitante + ?Sized>(v: &mut V, n: &Modulo) {
    for item in &n.itens {
        v.visitar_item(item);
    }
}
pub fn caminhar_variavel<V: Visitante + ?Sized>(v: &mut V, n: &Variavel) {
    v.visitar_tipo(&n.tipo);
    v.visitar_expressao(&n.inicializador);
}
pub fn caminhar_constante<V: Visitante + ?Sized>(v: &mut V, n: &Constante) {
    v.visitar_tipo(&n.tipo);
    v.visitar_expressao(&n.valor);
}
pub fn caminhar_estrutura<V: Visitante + ?Sized>(v: &mut V, n: &Estrutura) {
    for campo in &n.campos {
        v.visitar_campo(campo);
    }
}
pub fn caminhar_enumeracao<V: Visitante + ?Sized>(v: &mut V, n: &Enumeracao) {
    for variante in &n.variantes {
        v.visitar_variante(variante);
    }
}
pub fn caminhar_funcao<V: Visitante + ?Sized>(v: &mut V, n: &Funcao) {
    for parametro in &n.parametros {
        v.visitar_parametro(parametro);
    }
    if let Some(tipo) = &n.retorno {
        v.visitar_tipo(tipo);
    }
    v.visitar_bloco(&n.corpo);
}
pub fn caminhar_tipo<V: Visitante + ?Sized>(_v: &mut V, _n: &Tipo) {}
pub fn caminhar_bloco<V: Visitante + ?Sized>(v: &mut V, n: &Bloco) {
    for instrucao in &n.instrucoes {
        v.visitar_instrucao(instrucao);
    }
}
pub fn caminhar_instrucao<V: Visitante + ?Sized>(v: &mut V, n: &Instrucao) {
    match n {
        Instrucao::Declaracao(d) => v.visitar_declaracao(d),
        Instrucao::Atribuicao(a) => v.visitar_atribuicao(a),
        Instrucao::Retorno(r) => v.visitar_retorno(r),
        Instrucao::Exibicao(e) => v.visitar_exibicao(e),
        Instrucao::EscritaArquivo(e) => v.visitar_escrita_arquivo(e),
        Instrucao::Condicional(x) => v.visitar_condicional(x),
        Instrucao::Enquanto(x) => v.visitar_enquanto(x),
        Instrucao::Para(x) => v.visitar_para(x),
        Instrucao::Combinar(x) => v.visitar_combinar(x),
        Instrucao::Parar(_) | Instrucao::Continuar(_) => {}
        Instrucao::Bloco(b) => v.visitar_bloco(b),
        Instrucao::Expressao(e) => v.visitar_expressao(e),
    }
}
pub fn caminhar_condicional<V: Visitante + ?Sized>(v: &mut V, n: &Condicional) {
    v.visitar_expressao(&n.condicao);
    v.visitar_bloco(&n.corpo);
    if let Some(b) = &n.alternativa {
        v.visitar_bloco(b);
    }
}
pub fn caminhar_enquanto<V: Visitante + ?Sized>(v: &mut V, n: &Enquanto) {
    v.visitar_expressao(&n.condicao);
    v.visitar_bloco(&n.corpo);
}
pub fn caminhar_para<V: Visitante + ?Sized>(v: &mut V, n: &Para) {
    v.visitar_expressao(&n.iteravel);
    v.visitar_bloco(&n.corpo);
}
pub fn caminhar_combinar<V: Visitante + ?Sized>(v: &mut V, n: &Combinar) {
    v.visitar_expressao(&n.valor);
    for caso in &n.casos {
        v.visitar_caso(caso);
    }
    if let Some(b) = &n.padrao {
        v.visitar_bloco(b);
    }
}
pub fn caminhar_expressao<V: Visitante + ?Sized>(v: &mut V, n: &Expressao) {
    match &n.tipo {
        ExpressaoTipo::Literal(literal) => v.visitar_literal(literal),
        ExpressaoTipo::Identificador(_) | ExpressaoTipo::ArgumentosCli => {}
        ExpressaoTipo::Unaria { operando, .. } | ExpressaoTipo::Agrupada(operando) => {
            v.visitar_expressao(operando)
        }
        ExpressaoTipo::Binaria {
            esquerda, direita, ..
        } => {
            v.visitar_expressao(esquerda);
            v.visitar_expressao(direita);
        }
        ExpressaoTipo::Chamada {
            chamada,
            argumentos,
        } => {
            v.visitar_expressao(chamada);
            for argumento in argumentos {
                v.visitar_expressao(argumento);
            }
        }
        ExpressaoTipo::AcessoMembro { objeto, .. } => v.visitar_expressao(objeto),
        ExpressaoTipo::AcessoIndice { objeto, indice } => {
            v.visitar_expressao(objeto);
            v.visitar_expressao(indice);
        }
        ExpressaoTipo::Lista(itens) => {
            for item in itens {
                v.visitar_expressao(item);
            }
        }
        ExpressaoTipo::ConstrutorEstrutura { campos, .. } => {
            for campo in campos {
                v.visitar_valor_campo(campo);
            }
        }
        ExpressaoTipo::LeituraArquivo { caminho } => v.visitar_expressao(caminho),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[derive(Default)]
    struct Contador {
        expressoes: usize,
        instrucoes: usize,
        tipos: usize,
    }
    impl Visitante for Contador {
        fn visitar_expressao(&mut self, n: &Expressao) {
            self.expressoes += 1;
            caminhar_expressao(self, n);
        }
        fn visitar_instrucao(&mut self, n: &Instrucao) {
            self.instrucoes += 1;
            caminhar_instrucao(self, n);
        }
        fn visitar_tipo(&mut self, n: &Tipo) {
            self.tipos += 1;
            caminhar_tipo(self, n);
        }
    }

    #[test]
    fn percorre_recursivamente_todos_os_ramos_de_expressao() {
        let p = Posicao::nova(1, 1, 0);
        let i = Intervalo::vazio(p);
        let ident = Expressao::identificador("f", i);
        let arg = Expressao::literal(Literal::Inteiro(2), i);
        let chamada = Expressao::nova(
            ExpressaoTipo::Chamada {
                chamada: Box::new(ident),
                argumentos: vec![arg.clone()],
            },
            i,
        );
        let soma = Expressao::binaria(chamada, OperadorBinario::Soma, arg, i);
        let programa = Programa::novo(vec![Item::Instrucao(Instrucao::Expressao(soma))], i);
        let mut contador = Contador::default();
        visitar(&mut contador, &programa);
        assert_eq!(contador.expressoes, 5);
        assert_eq!(contador.instrucoes, 1);
    }

    #[test]
    fn percorre_tipos_de_parametros_e_retorno() {
        let p = Posicao::nova(1, 1, 0);
        let i = Intervalo::vazio(p);
        let f = Funcao {
            nome: "f".into(),
            parametros: vec![Parametro {
                nome: "x".into(),
                tipo: Tipo::Booleano,
                intervalo: i,
            }],
            retorno: Some(Tipo::Texto),
            corpo: Bloco::novo(vec![], i),
            modificadores: Modificadores::default(),
            intervalo: i,
        };
        let programa = Programa::novo(vec![Item::Declaracao(Declaracao::Funcao(f))], i);
        let mut contador = Contador::default();
        visitar(&mut contador, &programa);
        assert_eq!(contador.tipos, 2);
    }
}
