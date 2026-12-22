# glacier-deps

O que há por trás do `glacier add` e do `glacier_build::sync_deps()`: lê a chave
`deps` do `glacier.jsonc`, baixa cada biblioteca do GitHub com o `git` da máquina,
copia o markup para `.glacier/libs/<nome>/` e fixa o commit em `.glacier/glacier.lock`.

Você não precisa depender dele diretamente. O formato de uma biblioteca está em
[`docs/PLANO_EXTENSIBILIDADE.md`](https://github.com/antoniofernandodj/glacier-ui/blob/main/docs/PLANO_EXTENSIBILIDADE.md).
