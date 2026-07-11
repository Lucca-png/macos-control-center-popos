# macOS Control Center for Pop!_OS

![Ícone do macOS Control Center for Pop!_OS](assets/io.github.macoscontrolcenter.popos-512.png)

**macOS Control Center for Pop!_OS** é uma central de controle nativa e compacta para **Pop!_OS, GNOME e COSMIC**, inspirada na organização visual do macOS sem copiar marcas ou recursos proprietários. O núcleo é um aplicativo funcional escrito em **Rust**, **GTK4** e **Libadwaita**; os controles utilizam interfaces padrão do Linux e degradam com segurança quando uma dependência opcional não está disponível. O uso de `gtk-rs` segue a integração oficial do GTK com Rust.[1]

> O projeto é software livre sob a licença MIT e não possui afiliação com Apple, System76, GNOME Foundation ou os respectivos projetos.

![Visão geral da central de controle](assets/screenshots/overview.png)

## Funcionalidades

A interface detecta automaticamente o ambiente gráfico e reúne controles comuns em cards responsivos, com tema claro/escuro herdado do sistema e um modo visual compacto adequado a janelas estreitas.

| Área | Implementação funcional | Degradação segura |
| --- | --- | --- |
| Wi-Fi | Estado, rede ativa, ligar/desligar e abrir configurações via NetworkManager/`nmcli` | Card desabilitado quando o NetworkManager não está disponível |
| Bluetooth | Estado, dispositivos conectados, ligar/desligar via `bluetoothctl` e abrir configurações | Card desabilitado sem BlueZ |
| Áudio | Volume, mudo e compatibilidade com PipeWire ou PulseAudio por `wpctl`/`pactl` | Slider desabilitado se nenhum backend for detectado |
| Tela | Brilho por `brightnessctl` e modo noturno por GSettings | Controle desabilitado em desktop ou hardware incompatível |
| Mídia | Título, artista, estado, anterior, reproduzir/pausar e próxima via MPRIS/`playerctl` | Card inativo quando nenhum player é detectado |
| Sistema | Distribuição, kernel, desktop, bateria e estado de carregamento | Exibe “Desktop” quando não há bateria |
| Sessão | Bloquear, suspender, reiniciar e desligar | Erros são registrados sem travar a interface |
| Preferências | Abrir configurações do desktop e ativar inicialização automática XDG | Seleciona GNOME ou COSMIC automaticamente |

## Integração ao painel

No **GNOME 45 ou posterior**, a extensão usa a API moderna de Quick Settings documentada pelo projeto GNOME, registrando um indicador externo no painel.[2] Uma variante legada acompanha o repositório para GNOME 42–44, faixa comum em versões anteriores do Pop!_OS.

No **COSMIC**, o instalador registra uma entrada de applet compatível com o host `cosmic-panel-button`. Essa solução preserva o aplicativo GTK4 como núcleo e usa a infraestrutura do próprio painel para oferecer um botão de abertura. O COSMIC também permite applets independentes baseados em `libcosmic`, executados como processos e registrados por entradas `.desktop`.[3] [4]

![Integração demonstrativa com o painel](assets/screenshots/panel-integration.png)

| Ambiente | Ponto de entrada | Comportamento |
| --- | --- | --- |
| GNOME 45+ | Indicador em Quick Settings | Abre ou traz a janela principal para frente |
| GNOME 42–44 | Indicador legado no painel | Abre ou traz a janela principal para frente |
| COSMIC | Applet hospedado por `cosmic-panel-button` | Adicionável em Configurações > Desktop > Painel > Applets |
| Outros desktops | Menu de aplicativos ou terminal | O aplicativo principal continua utilizável |

## Instalação rápida

O instalador trabalha no escopo do usuário em `~/.local`, compila uma versão otimizada, registra o aplicativo, instala o ícone e seleciona automaticamente a extensão GNOME adequada. Em distribuições baseadas em APT, ele também pode instalar as dependências.

```bash
git clone https://github.com/Lucca-png/macos-control-center-popos.git
cd macos-control-center-popos
./scripts/install.sh --install-deps
```

Depois da instalação, abra **macOS Control Center for Pop!_OS** pelo menu. No GNOME, pode ser necessário encerrar e iniciar a sessão para que a extensão recém-instalada seja carregada. No COSMIC, adicione **Control Center** nas configurações do painel.

Para compilar sem instalar dependências automaticamente:

```bash
sudo apt install build-essential pkg-config rustup \
  libgtk-4-dev libadwaita-1-dev libglib2.0-dev
rustup toolchain install stable
cargo build --release
./target/release/macos-control-center-popos
```

As integrações funcionais opcionais são habilitadas conforme os seguintes pacotes estejam presentes:

```bash
sudo apt install network-manager bluez brightnessctl playerctl wireplumber
```

## Desinstalação

O desinstalador remove apenas os arquivos gerenciados pelo projeto em `~/.local`, a extensão GNOME e a entrada de inicialização automática criada pelo aplicativo.

```bash
./scripts/uninstall.sh
```

## Aparência responsiva

O layout usa widgets GTK4 e Libadwaita, CSS com cores semânticas e cards que permanecem utilizáveis em temas claros e escuros. Controles indisponíveis são exibidos como indisponíveis em vez de executar comandos inexistentes.

![Layout claro e estreito](assets/screenshots/responsive-light.png)

> As três imagens acima são **prévias visuais demonstrativas** do projeto. A aparência exata pode variar conforme o tema GTK, a versão do desktop e os dispositivos detectados.

## Arquitetura

A separação entre interface e serviços reduz o acoplamento a um desktop específico. O aplicativo principal coleta um `SystemState`, monta a janela e delega ações a módulos pequenos, sem executar comandos fornecidos pelo usuário e sem usar blocos `unsafe`.

| Caminho | Responsabilidade |
| --- | --- |
| `src/main.rs` | Inicialização do `adw::Application` e ciclo de vida |
| `src/ui.rs` | Janela, cards, sliders, mídia e ações de energia |
| `src/services/` | Detecção e adaptação a NetworkManager, BlueZ, PipeWire, PulseAudio, sysfs, GSettings, MPRIS e logind |
| `assets/style.css` | Tema responsivo claro/escuro |
| `integration/gnome-shell/` | Extensões moderna e legada do GNOME Shell |
| `integration/cosmic/` | Entrada de applet para `cosmic-panel-button` |
| `data/` | Arquivos Desktop Entry e AppStream |
| `scripts/` | Instalação, desinstalação e preparação do ícone |

## Desenvolvimento e qualidade

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
bash -n scripts/install.sh scripts/uninstall.sh
```

A compilação de release usa LTO fino, uma unidade de geração de código e remoção de símbolos. O manifesto proíbe `unsafe_code`, e o projeto não precisa de privilégios de administrador durante a execução normal. Algumas ações, como reiniciar ou desligar, continuam sujeitas às políticas de autorização do sistema.

## Solução de problemas

| Sintoma | Verificação recomendada |
| --- | --- |
| O controle de Wi-Fi está indisponível | Execute `nmcli general status` e confirme que o NetworkManager está ativo |
| O Bluetooth não responde | Execute `systemctl status bluetooth` e `bluetoothctl show` |
| O brilho não aparece | Confirme que `brightnessctl -m` detecta um dispositivo de backlight |
| O player não é mostrado | Instale `playerctl` e confirme que o aplicativo publica uma interface MPRIS |
| O ícone GNOME não aparece | Encerre e inicie a sessão; depois execute `gnome-extensions list` |
| O applet COSMIC não aparece | Confirme a existência de `cosmic-panel-button` e adicione o applet pelas configurações do painel |

## Contribuição

Issues e pull requests são bem-vindos. Antes de enviar uma alteração, execute a suíte de qualidade acima e mantenha integrações específicas de desktop isoladas dos módulos de serviço. Consulte [`CONTRIBUTING.md`](CONTRIBUTING.md) para o fluxo recomendado.

## Licença

Distribuído sob a **licença MIT**. Consulte [`LICENSE`](LICENSE).

## Referências

[1]: https://www.gtk.org/docs/language-bindings/rust "GTK — Linguagens e bindings: Rust"
[2]: https://gjs.guide/extensions/topics/quick-settings.html "GNOME JavaScript — Quick Settings"
[3]: https://pop-os.github.io/libcosmic-book/introduction.html "The COSMIC App Library — Introduction"
[4]: https://pop-os.github.io/libcosmic-book/panel-applets.html "The COSMIC App Library — Panel Applets"
