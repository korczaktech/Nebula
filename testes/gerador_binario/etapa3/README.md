# Gerador Binario — Etapa 3

Os testes desta pasta exercitam os modulos da etapa sem duplicar o codigo-fonte.

## Execucao

Na raiz do repositorio, com o Stage2 em `build/nebula-stage2`:

```sh
sh testes/gerador_binario/etapa3/validar.sh
```

O script copia temporariamente cada harness para o diretorio do modulo que ele importa. Isso respeita a resolucao de imports do Nebula, que e relativa ao arquivo importador. Os arquivos temporarios sao removidos ao final.

## Modulos

- `patch.nbx`: rotulos, fixups e patching Little Endian de 1, 2, 4 e 8 bytes.
- `secoes.nbx`: secoes nomeadas, BSS, alinhamento, offsets e layout virtual.
- `linker.nbx`: resolucao de simbolos, relocacoes absolutas/relativas, entry point e imagem vinculada.
- `formatos/elf64.nbx`: executavel ELF64 x86_64 e AArch64 com cabecalho ELF e segmento PT_LOAD.
- `formatos/pe64.nbx`: executavel PE32+ x86_64 e ARM64 com DOS header, COFF, Optional Header e secao .text.
- `formatos/macho.nbx`: executavel Mach-O 64-bit x86_64 e ARM64 com LC_SEGMENT_64 e LC_MAIN.
- `formatos/wasm.nbx`: modulo WebAssembly com secao de tipo, funcao, exportacao e codigo.
- `debug_info.nbx`: tabela portavel de linhas/funcoes e serializacao do mapa de depuracao.

## Contratos e limites desta entrega

Os modulos de formato recebem bytes ja emitidos e enderecos resolvidos. A representacao intermediaria e `lista_u64`, com cada elemento limitado a 0..255; a escrita fisica no arquivo e a conversao para o buffer definitivo dependem da integracao com o emissor Little Endian da Etapa 2. Eles nao fazem selecao de instrucoes nem codificam opcodes de CPU. O encoder x86_64/ARM64 pertence a Etapa 2.

O linker interno resolve simbolos definidos no conjunto de secoes fornecido. Simbolos externos sem definicao sao rejeitados. As relocacoes suportadas nesta implementacao sao absolutas e relativas, com campos de 1, 2, 4 ou 8 bytes.

O gerador WASM recebe o corpo de uma funcao em opcodes WebAssembly; o corpo deve conter a instrucao final `end`. O exportador inicial desta versao e `_start`.

O mapa de depuracao e um formato textual Nebula versionado; nao e ainda um emissor DWARF ou PDB.
