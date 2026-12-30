# Gerador Binario — Etapa 3

A Etapa 3 entrega o enderecamento, a montagem de secoes, a linkagem interna, os formatos executaveis e o mapa de depuracao.

## Execucao

Na raiz do repositorio, com o Stage2 em `build/nebula-stage2`:

```sh
sh testes/gerador_binario/etapa3/validar.sh
```

O runner copia temporariamente os harnesses para os diretorios dos modulos importados. Os testes executam `nebula check`, geram C11 com `nebula emit-c --no-opt`, compilam os programas com `cc -O0` e executam os binarios nativos. `native_stubs.c` fornece apenas os simbolos opcionais de NSL que o modulo `sistema` referencia, mas que nao sao usados pelos testes. Os artefatos sao exportados em hexadecimal para `/tmp` e validados por `validar_formatos.py`. O validador reconstroi os binarios e confere cabecalhos, tabelas de segmentos/secoes, alinhamentos, limites, entry points, relocacoes e estrutura WASM. Quando disponiveis, tambem chama `readelf`, `file` e `wasm-validate`/ `wasm-tools`.

## Modulos

- `patch.nbx`: rotulos, placeholders, fixups e patching Little Endian de 1, 2, 4 e 8 bytes; valida largura, limites, addends, overflow, deslocamento relativo com intervalo assinado e aplicacao atomica em lote.
- `secoes.nbx`: secoes nomeadas, BSS, bytes, alinhamento, offsets de arquivo e memoria virtual, deteccao de duplicidade, overflow e sobreposicao.
- `linker.nbx`: simbolos locais/globais/externos, resolucao de externos por definicao global unica, relocacoes absolutas e PC-relative, layout configuravel por alinhamento minimo (incluindo pagina de 4 KiB), verificacao do entry point executavel e montagem da imagem final.
- `formatos/elf64.nbx`: ELF64 ET_EXEC x86_64/AArch64, com um PT_LOAD por secao, flags de permissao, BSS e entry point.
- `formatos/pe64.nbx`: PE32+ x86_64/ARM64, com DOS/COFF/Optional Header, tabela de secoes, alinhamento de arquivo/memoria, .text/.rodata/.data/.bss e entry point.
- `formatos/macho.nbx`: Mach-O 64-bit x86_64/ARM64, com LC_SEGMENT_64/section_64, segmentos/secoes padrao, LC_LOAD_DYLINKER, LC_BUILD_VERSION e LC_MAIN.
- `formatos/wasm.nbx`: modulos WebAssembly com tipo de funcao sem parametros/retorno, varias funcoes em buffer plano com offsets/tamanhos e exportacao opcional de `_start`.
- `debug_info.nbx`: mapa textual versionado de linhas/funcoes e conversao de offsets de `.text` para enderecos virtuais finais apos a linkagem.

## Contratos

Para integrar linkagem e formato, use `linker_linkar_com_alinhamento`: ELF recebe `elf64_inicio_secoes(quantidade_de_secoes)`, PE recebe `pe64_tamanho_cabecalhos(quantidade_de_secoes)` e Mach-O recebe `macho_inicio_secoes(quantidade_de_secoes)`; os tres usam alinhamento minimo de 4096 bytes. Os enderecos de entrada retornados pelo linker devem ser passados ao empacotador correspondente (no PE, convertidos em RVA subtraindo `ImageBase`).

Os formatos recebem bytes ja emitidos pelo backend anterior. A representacao intermediaria e `lista_u64`, com cada elemento limitado a 0..255. A Etapa 3 nao seleciona nem codifica instrucoes x86_64/ARM64; isso pertence a etapa de codificacao de maquina.

O linker resolve simbolos dentro do conjunto de secoes recebido. Um simbolo externo precisa encontrar exatamente uma definicao global. Simbolos locais com nomes duplicados sao rejeitados para evitar resolucao ambigua. As relocações suportadas sao absolutas e PC-relative, com campos de 1, 2, 4 ou 8 bytes; nao ha GOT/PLT, import libraries ou dynamic linker.

ELF e gerado como ET_EXEC com segmentos PT_LOAD estaticos. PE32+ usa ImageBase fixa e nao inclui tabela de relocacao dinamica nem import table. Mach-O inclui LC_SEGMENT_64/section_64 e LC_MAIN, mas nao inclui assinatura de codigo nem dependencias dinamicas. WASM cobre funcoes sem parametros/retorno; imports, memoria, tabelas, globals e assinaturas arbitrarias ainda nao fazem parte desta interface.

O mapa de depuracao e um formato textual Nebula versionado, nao DWARF nem PDB. O runner valida estruturalmente os artefatos; nao prova execucao em cada sistema operacional/arquitetura. A validacao funcional exige rodar o script com o Stage2 real. Nao declare a etapa concluida enquanto esse runner e o CI da branch nao estiverem verdes.


Validação executada pelo workflow Nebula Stage2.
