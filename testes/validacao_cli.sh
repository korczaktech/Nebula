#!/usr/bin/env bash
set -euo pipefail

compilador="${1:-build/nebula-stage2}"
if [[ "$compilador" != /* ]]; then
    compilador="$(cd "$(dirname "$compilador")" && pwd)/$(basename "$compilador")"
fi

temporario="$(mktemp -d)"
trap 'rm -rf "$temporario"' EXIT
total=0

falhar() {
    printf 'FALHOU: %s\n' "$1" >&2
    exit 1
}

passar() {
    total=$((total + 1))
    printf 'OK: %s\n' "$1"
}

criar_fonte() {
    printf '%s\n' "$2" > "$temporario/$1.nbx"
}

esperar_check_ok() {
    local nome="$1"
    local codigo="$2"
    criar_fonte "$nome" "$codigo"
    timeout 30s "$compilador" check "$temporario/$nome.nbx" >/dev/null 2>&1 || falhar "check deveria aceitar $nome"
    passar "check aceita $nome"
}

esperar_check_erro() {
    local nome="$1"
    local codigo="$2"
    criar_fonte "$nome" "$codigo"
    if timeout 30s "$compilador" check "$temporario/$nome.nbx" >/dev/null 2>&1; then
        falhar "check aceitou codigo invalido: $nome"
    fi
    passar "check rejeita $nome"
}

esperar_run_saida() {
    local nome="$1"
    local codigo="$2"
    local esperado="$3"
    shift 3
    criar_fonte "$nome" "$codigo"
    local saida
    saida="$(timeout 30s "$compilador" run "$temporario/$nome.nbx" "$@" 2>&1)" || falhar "run falhou em $nome: $saida"
    [[ "$saida" == "$esperado" ]] || falhar "saida incorreta em $nome. Esperado [$esperado], recebido [$saida]"
    passar "run executa $nome"
}

esperar_run_erro() {
    local nome="$1"
    local codigo="$2"
    criar_fonte "$nome" "$codigo"
    if timeout 30s "$compilador" run "$temporario/$nome.nbx" >/dev/null 2>&1; then
        falhar "run aceitou execucao invalida: $nome"
    fi
    passar "run detecta $nome"
}

"$compilador" --version >/dev/null || falhar "opcao --version"
passar "CLI --version"

"$compilador" version >/dev/null || falhar "comando version"
passar "CLI version"

esperar_check_ok "sintaxe_basica" 'funcao main(): { exibir("valido"); };'
esperar_check_ok "funcoes_e_tipos" 'funcao somar(a: i32, b: i32) -> i32: { retornar a + b; }; funcao main(): { variavel total: i32 = somar(2, 3); exibir(total); };'
esperar_check_ok "controle_de_fluxo" 'funcao main(): { variavel total: i32 = 0; enquanto (total < 3): { total = total + 1; }; se (total == 3): { exibir("ok"); }; };'
esperar_check_ok "listas_e_iteracao" 'funcao main(): { variavel valores: lista_i32 = [1, 2, 3]; para (valor em valores): { exibir(valor); }; };'
esperar_check_ok "lista_vazia_tipagem_contextual" 'funcao main(): { variavel valores: lista_i32 = []; };'

esperar_check_erro "erro_lexico_texto_aberto" 'funcao main(): { exibir("texto sem fechamento); };'
esperar_check_erro "erro_sintatico_ponto_virgula" 'funcao main(): { exibir("faltou terminador") };'
esperar_check_erro "erro_sintatico_expressao" 'funcao main(): { variavel numero: i32 = 1 + ; };'
esperar_check_erro "erro_semantico_variavel_duplicada" 'funcao main(): { variavel numero: i32 = 1; variavel numero: i32 = 2; };'
esperar_check_erro "erro_semantico_variavel_inexistente" 'funcao main(): { exibir(variavel_inexistente); };'
esperar_check_erro "erro_semantico_constante" 'funcao main(): { constante LIMITE: i32 = 10; LIMITE = 20; };'
esperar_check_erro "erro_semantico_tipo_incompativel" 'funcao main(): { variavel ativo: booleano = 10; };'
esperar_check_erro "erro_semantico_condicao" 'funcao main(): { se (10): { exibir("invalido"); }; };'
esperar_check_erro "erro_semantico_parar_fora_laco" 'funcao main(): { parar; };'
esperar_check_erro "erro_semantico_continuar_fora_laco" 'funcao main(): { continuar; };'
esperar_check_erro "erro_semantico_limite_inteiro" 'funcao main(): { variavel numero: u8 = 256; };'
esperar_check_erro "erro_semantico_retorno" 'funcao valor() -> i32: { retornar "texto"; }; funcao main(): { exibir(valor()); };'
esperar_check_erro "erro_semantico_argumentos" 'funcao somar(a: i32, b: i32) -> i32: { retornar a + b; }; funcao main(): { somar(1); };'
esperar_check_erro "erro_semantico_argumento_tipo" 'funcao duplicar(valor: i32) -> i32: { retornar valor * 2; }; funcao main(): { duplicar("texto"); };'
esperar_check_erro "erro_semantico_funcao_inexistente" 'funcao main(): { funcao_ausente(); };'
esperar_check_erro "erro_semantico_estrutura_inexistente" 'funcao main(): { variavel pessoa: Pessoa = Pessoa(nome = "Ana"); };'
esperar_check_erro "erro_semantico_campo_inexistente" 'estrutura Pessoa: { nome: texto; }; funcao main(): { variavel pessoa: Pessoa = Pessoa(nome = "Ana"); exibir(pessoa.idade); };'
esperar_check_erro "erro_semantico_campo_desconhecido" 'estrutura Pessoa: { nome: texto; }; funcao main(): { variavel pessoa: Pessoa = Pessoa(idade = 20); };'
esperar_check_erro "erro_semantico_tipo_campo" 'estrutura Pessoa: { nome: texto; }; funcao main(): { variavel pessoa: Pessoa = Pessoa(nome = 20); };'
esperar_check_erro "erro_semantico_lista_mista" 'funcao main(): { variavel valores: lista_i32 = [1, "dois"]; };'
esperar_check_erro "erro_semantico_indice_nao_inteiro" 'funcao main(): { variavel valores: lista_i32 = [1, 2]; exibir(valores["um"]); };'
esperar_check_erro "erro_semantico_indice_em_nao_lista" 'funcao main(): { variavel numero: i32 = 10; exibir(numero[0]); };'
esperar_check_erro "erro_semantico_operador_nao" 'funcao main(): { exibir(nao 10); };'
esperar_check_erro "erro_semantico_operador_logico" 'funcao main(): { exibir(verdadeiro e 1); };'
esperar_check_erro "erro_semantico_operacao_aritmetica" 'funcao main(): { variavel total: i32 = 1 + "texto"; };'
esperar_check_erro "erro_semantico_comparacao" 'funcao main(): { exibir(1 == "1"); };'
esperar_check_erro "erro_semantico_modulo_decimal" 'funcao main(): { variavel resto: d32 = 5.0 % 2.0; };'
esperar_check_erro "erro_semantico_negativo_sem_sinal" 'funcao main(): { variavel numero: u32 = -1; };'
esperar_check_erro "erro_semantico_retorno_global" 'retornar; funcao main(): {};'
esperar_check_erro "erro_semantico_enquanto" 'funcao main(): { enquanto (1): {}; };'
esperar_check_erro "erro_semantico_para_nao_iteravel" 'funcao main(): { para (item em 42): { exibir(item); }; };'
esperar_check_ok "ponteiros_e_memoria" 'funcao main(): { variavel valor: i32 = 10; variavel ptr: ponteiro<i32> = &valor; *ptr = 20; exibir(*ptr); variavel memoria: ponteiro<u8> = alocar(1); *memoria = 30; memoria = realocar(memoria, 2); exibir(*memoria); variavel alinhado: ponteiro<i32> = alinhar(ptr, 8); exibir(tamanho_de(valor)); liberar(memoria); };'
esperar_check_erro "ponteiro_desreferencia_nao_ponteiro" 'funcao main(): { variavel valor: i32 = 10; exibir(*valor); };'
esperar_check_erro "ponteiro_endereco_literal" 'funcao main(): { variavel ptr: ponteiro<i32> = &10; };'
esperar_check_erro "memoria_liberar_nao_ponteiro" 'funcao main(): { liberar(10); };'

esperar_run_saida "main_automatico" 'funcao main(): { exibir("main_uma_vez"); };' "main_uma_vez"
esperar_run_saida "principal_automatico" 'funcao principal(): { exibir("principal_uma_vez"); };' "principal_uma_vez"
esperar_run_saida "main_chamado_explicitamente" 'funcao main(): { exibir("oi"); }; main();' "oi"
esperar_run_saida "principal_chamado_explicitamente" 'funcao principal(): { exibir("principal"); }; principal();' "principal"
esperar_run_saida "chamada_global_nao_suprime_main" 'funcao auxiliar(): { exibir("antes"); }; funcao main(): { exibir("main"); }; auxiliar();' $'antes\nmain'
esperar_run_saida "recursao" 'funcao fatorial(n: i32) -> i32: { se (n <= 1): { retornar 1; }; retornar n * fatorial(n - 1); }; funcao main(): { exibir(fatorial(5)); };' "120"
esperar_run_saida "argumentos_cli" 'funcao main(): { variavel args: lista_texto = argumentos_cli(); exibir(args[0]); };' "alpha" alpha

esperar_run_erro "divisao_por_zero" 'funcao main(): { variavel numero: i32 = 1 / 0; };'
esperar_run_erro "indice_fora_dos_limites" 'funcao main(): { variavel valores: lista_i32 = [1, 2]; exibir(valores[5]); };'
esperar_run_erro "ponto_de_entrada_ausente" 'variavel numero: i32 = 10;'

if timeout 30s "$compilador" check "$temporario/nao_existe.nbx" >/dev/null 2>&1; then
    falhar "check aceitou caminho inexistente"
fi
passar "CLI rejeita arquivo inexistente"

if timeout 30s "$compilador" run >/dev/null 2>&1; then
    falhar "run aceitou ausencia de arquivo"
fi
passar "CLI rejeita run sem arquivo"

criar_fonte "memoria_ponteiros_nativo" 'funcao principal(): { variavel valor: i32 = 10; variavel ptr: ponteiro<i32> = &valor; *ptr = 20; exibir(*ptr); variavel memoria: ponteiro<u8> = alocar(1); *memoria = 30; memoria = realocar(memoria, 2); exibir(*memoria); variavel alinhado: ponteiro<i32> = alinhar(ptr, 8); exibir(tamanho_de(valor)); liberar(memoria); };'
if ! timeout 120s "$compilador" emit-c "$temporario/memoria_ponteiros_nativo.nbx" -o "$temporario/memoria_ponteiros_nativo.c" >"$temporario/memoria_ponteiros_nativo.emit.out" 2>"$temporario/memoria_ponteiros_nativo.emit.log"; then
    echo "stdout do emit-c:" >&2
    cat "$temporario/memoria_ponteiros_nativo.emit.out" >&2
    echo "stderr do emit-c:" >&2
    cat "$temporario/memoria_ponteiros_nativo.emit.log" >&2
    falhar "emit-c falhou em memoria_ponteiros_nativo"
fi
cc -std=c11 -O2 "$temporario/memoria_ponteiros_nativo.c" -o "$temporario/memoria_ponteiros_nativo" -lm || falhar "C gerado para memoria_ponteiros_nativo nao compilou"
saida_memoria="$(timeout 30s "$temporario/memoria_ponteiros_nativo")"
[[ "$saida_memoria" == "$(printf '20\n30\n4')" ]] || falhar "saida incorreta em memoria_ponteiros_nativo: [$saida_memoria]"
passar "backend C executa ponteiros, alocacao, realocacao, liberacao, tamanho e alinhamento"

cat > "$temporario/lista_global_aninhada.nbx" <<'NBX'
estrutura DadosGlobais: {
    valores: lista_u64;
};
global constante tabela_global: lista_u64 = [0, 304, 607, 911];
global constante dados_globais: DadosGlobais = DadosGlobais(valores = [10, 20, 30]);
funcao principal(): {
    exibir(tabela_global[2]);
    exibir(dados_globais.valores[1]);
};
NBX
timeout 120s "$compilador" emit-c "$temporario/lista_global_aninhada.nbx" -o "$temporario/lista_global_aninhada.c" >/dev/null 2>&1 || falhar "emit-c falhou em lista_global_aninhada"
cc -std=c11 -O2 "$temporario/lista_global_aninhada.c" -o "$temporario/lista_global_aninhada" -lm || falhar "C gerado para lista_global_aninhada nao compilou"
saida_lista_global="$(timeout 30s "$temporario/lista_global_aninhada")"
[[ "$saida_lista_global" == "$(printf '607\n20')" ]] || falhar "saida incorreta em lista_global_aninhada: [$saida_lista_global]"
passar "backend C inicializa listas globais aninhadas fora de inicializadores estaticos"

printf 'TOTAL_TESTES_OK=%s\n' "$total"
