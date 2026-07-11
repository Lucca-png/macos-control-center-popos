# Contribuindo

Obrigado por contribuir com o **macOS Control Center for Pop!_OS**. O projeto busca manter uma base pequena, segura e adaptável entre GNOME e COSMIC.

## Fluxo recomendado

Crie uma branch descritiva a partir de `main`, mantenha cada alteração focada em um único objetivo e inclua uma explicação do comportamento anterior e do novo comportamento no pull request. Correções em integrações de sistema devem preservar a degradação segura quando um comando, serviço ou dispositivo não estiver disponível.

```bash
git switch -c fix/descricao-curta
cargo fmt --all
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
bash -n scripts/install.sh scripts/uninstall.sh
```

## Organização do código

| Área | Diretriz |
| --- | --- |
| Interface | Mantenha widgets e callbacks em `src/ui.rs`; evite lógica específica do sistema na camada visual |
| Serviços | Adicione adaptadores pequenos em `src/services/` e retorne `anyhow::Result` para ações falíveis |
| GNOME | Preserve as variantes moderna e legada e teste metadados contra as versões declaradas |
| COSMIC | Use interfaces públicas do COSMIC e mantenha a aplicação GTK independente do painel |
| Segurança | Não aceite comandos arbitrários, não adicione `unsafe` e não solicite privilégios durante a execução normal |

## Relatos de problemas

Inclua a versão do Pop!_OS, o desktop e sua versão, o backend de áudio, os comandos opcionais instalados e a saída relevante do terminal. Remova nomes de redes, dispositivos Bluetooth e outras informações pessoais antes de publicar logs.

## Licença das contribuições

Ao enviar uma contribuição, você concorda que ela seja distribuída sob a mesma licença MIT do projeto.
