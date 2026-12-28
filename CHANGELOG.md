# Changelog

## 0.2.11

- Corrige a inicialização de listas globais aninhadas no backend C11, evitando chamadas de função em inicializadores estáticos.
- Adiciona validação de regressão para listas dentro de estruturas globais constantes.
- Amplia o driver de integração Nebula + NML + NSL: compila a lógica Nebula, combina Style-IR v2, gera previews PPM e empacota fontes e artefatos.
- Adiciona timeouts e diagnósticos às etapas de integração.
