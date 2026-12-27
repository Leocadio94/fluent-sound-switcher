<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/branding/banner-dark.pt-BR.png">
  <img alt="Fluent Sound Switcher: troque o áudio pela bandeja, por atalho ou pelo controle" src="assets/branding/banner-light.pt-BR.png" width="720">
</picture>

<br>

[![Release](https://img.shields.io/github/v/release/Leocadio94/fluent-sound-switcher?style=flat-square&color=1C7DEB)](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest)
[![License: MIT](https://img.shields.io/github/license/Leocadio94/fluent-sound-switcher?style=flat-square&color=00C6B0)](LICENSE)
[![Windows 10 | 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white)](#instalação)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![Fluent 2](https://img.shields.io/badge/Fluent-2-0078D4?style=flat-square)](https://fluent2.microsoft.design/)
[![CI](https://img.shields.io/github/actions/workflow/status/Leocadio94/fluent-sound-switcher/ci.yml?branch=master&style=flat-square&label=CI)](https://github.com/Leocadio94/fluent-sound-switcher/actions/workflows/ci.yml)

<br>

[<img src="https://img.shields.io/badge/Baixar%20para%20Windows-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Baixar para Windows" height="40">](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest/download/FluentSoundSwitcher-Setup.exe)

<sub>Windows 10/11 · ~2 MB · gratuito e de código aberto · sem conta</sub>

**[Recursos](#recursos) · [Instalação](#instalação) · [Uso](#uso) · [Privacidade](#privacidade) · [Próximos passos](#próximos-passos) · [Compilar](#compilar-a-partir-do-código)**

[English](README.md) · **Português (Brasil)**

<sub>[Site](https://leocadio.dev/fluent-sound-switcher/)</sub>

</div>

---

O Fluent Sound Switcher troca as caixas de som, o headset ou o microfone padrão
do Windows pela bandeja, por um atalho global ou por uma combinação no controle,
e muta o microfone do mesmo jeito. Faz o que o
[SoundSwitch](https://github.com/belphemur/soundswitch) faz, com uma interface
em Fluent 2 que combina com o resto do Windows 11.

O projeto nasceu de um bug do SoundSwitch: em apps de tela cheia, como o Big
Picture da Steam, o aviso dele abria atrás da barra de tarefas. Aqui o aviso de
troca, o volume na tela e o indicador de mudo aparecem por cima dos jogos em
tela cheia.

<div align="center">

<table>
  <tr>
    <td colspan="2"><img src="docs/screenshots/pt-BR/main.png" alt="Janela principal com fundo de Acrílico sobre um papel de parede colorido: saídas e entradas, o aparelho em uso destacado com o controle de volume, favoritos marcados com estrela" width="820"></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/pt-BR/settings.png" alt="Configurações, aba Geral: idioma, tema, barra de título, material da janela" width="400"></td>
    <td><img src="docs/screenshots/pt-BR/hotkeys.png" alt="Configurações, aba Atalhos: atalhos de teclado configuráveis para ciclar aparelhos, mutar e mudar o volume" width="400"></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/pt-BR/mini-menu.png" alt="Troca rápida da bandeja com fundo de Acrílico: saídas e entradas favoritas, o botão de mutar o microfone e as dicas de teclado" width="300"><br><sub>Clique esquerdo no ícone da bandeja: troca rápida.</sub></td>
    <td align="center"><img src="docs/screenshots/pt-BR/tray-menu.png" alt="Menu de clique direito da bandeja: Abrir, Configurações, Dispositivos de reprodução, Mutar/desmutar microfone com o atalho, Verificar atualizações, Sair" width="300"><br><sub>Clique direito: o menu do app.</sub></td>
  </tr>
</table>

</div>

## Recursos

### Troca de aparelho

- Marque seus aparelhos favoritos com estrela. A troca rápida da bandeja e os atalhos de ciclar usam esses, e a lista principal pode mostrar só eles.
- Atalhos globais para ciclar a saída ou a entrada, mutar o microfone ou a saída e mudar o volume. Todos podem ser trocados, inclusive pelas teclas de mídia.
- Atalhos no controle *(desligados por padrão)*: segure LB + RB num controle no padrão Xbox e aperte um botão, sem sair do jogo.
- Uma linha de comando com as mesmas ações (`list`, `switch`, `cycle`, `mute`).
- *(Opcional)* Conecte uma TV ou um monitor com áudio e ele vira a saída padrão.
- Um headset que entra em repouso continua com a estrela e com o lugar na ordem do ciclo, esmaecido e marcado como *Desconectado*. Também dá para esconder os desconectados de vez.

### Volume e mudo

- Controle de volume no aparelho em uso, e em qualquer outro com um clique.
- Mute o microfone ou a saída. O mudo do microfone pode valer para todos os microfones ativos ao mesmo tempo, e em reunião do Teams pode mutar só o Teams e mostrar o estado real da reunião ([detalhes](docs/mic-mute-scope.md)).
- Se quiser, o microfone muta quando o PC é bloqueado, e um som avisa ao mutar e desmutar.
- Indicador de mudo na tela: sempre, só quando mutado, só quando ativo, só em reunião do Teams ou nunca.
- Volume na tela, no estilo do que o Windows mostra.

### Por cima dos jogos em tela cheia

- O indicador de mudo, o volume na tela e o aviso de troca ficam por cima dos jogos em tela cheia, sem roubar o foco nem os cliques. Os menus da bandeja também abrem por cima deles.
- Eles aparecem no monitor que você está usando: o que está sob o cursor por padrão, ou o monitor principal, ou o da janela em foco.
- "Mostrar área de trabalho" (Win+D) não esconde o indicador de mudo.

### Bandeja

- O clique esquerdo abre uma troca rápida com os favoritos e o botão do microfone, que dá para usar pelo teclado. Cada um dos dois ícones da bandeja pode fazer outra coisa no lugar: mutar, pular para o próximo favorito, abrir o app ou abrir as configurações de som do Windows.
- O clique direito abre um menu Fluent com as ações do app.
- Um segundo ícone opcional mostra a saída atual com o ícone que o Windows usa para ela.

### Bluetooth

- Aparelhos de áudio Bluetooth pareados ganham um selo e podem ser conectados ou desconectados pelo app.
- *(Opcional)* Ao trocar de saída, o app desconecta o aparelho Bluetooth que deixou de ser o padrão.

### Com cara de Windows 11

- Fundo de Acrílico, Mica, Mica Alt ou sólido na janela principal, e Acrílico nos menus da bandeja.
- Cores tiradas da cor de destaque do Windows, atualizadas quando você a troca, ou o azul padrão do Fluent.
- Barra de título desenhada pelo app, ou a do sistema, se preferir.
- Temas claro e escuro, em português e inglês (a bandeja e as notificações também).

### E ainda

- Aviso de troca como notificação do Windows, aviso na tela, som, ou qualquer combinação deles.
- Inicia com o Windows, minimizado na bandeja se você quiser.
- Atualiza sozinho. Você recebe um aviso, e nada é instalado até você clicar.
- Um arquivo de log que dá para abrir pelas Configurações quando algo precisa ser reportado.

## Instalação

**[Baixe o `FluentSoundSwitcher-Setup.exe`](https://github.com/Leocadio94/fluent-sound-switcher/releases/latest/download/FluentSoundSwitcher-Setup.exe)**
e execute. As versões seguintes chegam pelo atualizador do próprio app.

> [!NOTE]
> O instalador ainda não tem assinatura de código, então o SmartScreen do
> Windows pode avisar na primeira vez. Clique em **Mais informações → Executar
> assim mesmo**. A assinatura está nos [próximos passos](#próximos-passos).

<details>
<summary>Outros downloads e checksums</summary>

Todas as versões estão na página de [Releases](https://github.com/Leocadio94/fluent-sound-switcher/releases):

- `FluentSoundSwitcher-Setup.exe`: o link acima, sempre a versão mais recente.
- `.msi`: pacote do Windows Installer, para ferramentas de implantação.
- `Fluent.Sound.Switcher_<versão>_x64-setup.exe`: uma versão específica.

Cada release tem um `SHA256SUMS.txt`. Para conferir um download:

```powershell
(Get-FileHash .\FluentSoundSwitcher-Setup.exe -Algorithm SHA256).Hash
```

</details>

## Uso

### Atalhos de teclado

Os padrões, todos alteráveis em Configurações → Atalhos:

| Ação                      | Atalho         |
| ------------------------- | -------------- |
| Ciclar saída              | `Ctrl+Alt+F11` |
| Ciclar entrada            | `Ctrl+Alt+F12` |
| Mutar/desmutar microfone  | `Ctrl+Alt+M`   |
| Aumentar / diminuir volume | *(sem atalho)* |
| Mutar/desmutar saída      | *(sem atalho)* |

Ciclar percorre os favoritos em ordem e volta ao começo no fim. Sem favoritos,
usa todos os aparelhos ativos.

As ações de volume vêm sem atalho. Dá para usar as teclas de mídia (`VolumeUp`,
`VolumeDown`, `VolumeMute`), mas enquanto o app roda o Windows deixa de receber
essas teclas, então a escolha fica com você.

Se outro app já usa um atalho, o Windows recusa o registro, e a aba Atalhos
mostra quais não pegaram.

### Controle

Ligue em Configurações → Atalhos → Controle. Segure **LB + RB** no controle 1 e aperte:

| Ação                      | Botão     |
| ------------------------- | --------- |
| Ciclar saída              | `A`       |
| Ciclar entrada            | `B`       |
| Mutar/desmutar microfone  | `X`       |
| Mutar/desmutar saída      | `Y`       |
| Aumentar / diminuir volume | `D-pad ↑` / `D-pad ↓` |

<p align="center"><img src="docs/screenshots/pt-BR/gamepad.png" alt="Configurações, Atalhos, Controle: a chave de ligar e as combinações LB + RB de cada ação" width="560"></p>

O botão Xbox (Home) não pode ser usado: o Windows reserva esse botão e nunca o
repassa aos apps. O app só lê o controle pela API oficial XInput, sem hooks,
drivers ou controles virtuais, por isso não entra em conflito com o Steam Input
nem com anti-cheat. Em compensação, o jogo também recebe os botões que você
aperta. Segurar os dois bumpers ao mesmo tempo é raro numa partida, e o recurso
inteiro tem uma chave para desligar.

### Bandeja

O clique esquerdo abre a troca rápida (setas, Enter e Esc funcionam). O clique
direito abre o menu: Abrir, Configurações, Dispositivos de reprodução,
Mutar/desmutar microfone, Verificar atualizações, Sair.

### Linha de comando

O mesmo executável funciona como CLI. Com um subcomando, ele faz a ação e sai,
sem abrir janela:

```powershell
fluent-sound-switcher list [output|input]   # lista os aparelhos (id, nome, * = padrão)
fluent-sound-switcher switch <id|nome>      # define o aparelho padrão por id ou nome
fluent-sound-switcher cycle <output|input>  # próximo favorito
fluent-sound-switcher mute [toggle|on|off]  # mudo do microfone (padrão: toggle)
fluent-sound-switcher --version
fluent-sound-switcher --help
```

### Reportar um problema

Configurações → Geral → **Abrir pasta de logs** abre um arquivo de log
rotativo. O app não tem janela de console, então é nesse arquivo que fica o
registro do que aconteceu. Anexe-o à
[issue](https://github.com/Leocadio94/fluent-sound-switcher/issues).

## Privacidade

Sem conta, sem telemetria, sem servidor. As configurações ficam em
`%APPDATA%\com.fluentsoundswitcher.app\config.json`. O app faz dois tipos de
acesso à rede: a verificação de atualização no GitHub Releases e o download de
uma atualização que você aprovou.

Política completa: [leocadio.dev/fluent-sound-switcher/privacy](https://leocadio.dev/fluent-sound-switcher/privacy).

## Próximos passos

Ainda por vir:

- Assinatura de código, para acabar com o aviso do SmartScreen.
- Gerenciadores de pacote: primeiro winget, depois Scoop.
- Microsoft Store, que também assina o pacote.
- Perfis de áudio por aplicativo *(experimental)*.

Em estudo, nada decidido ainda: segurar para falar, som ao mutar e desmutar, impedir
que um fone Bluetooth que reconecta vire o padrão, mutar ao bloquear o PC e trocar
para o headset quando uma reunião do Teams começar.

O que já saiu, versão a versão, está no [CHANGELOG](CHANGELOG.md).

## Compilar a partir do código

Precisa de Windows, Node.js, pnpm e o toolchain do Rust.

```bash
pnpm install
pnpm tauri:dev      # roda o app (Vite + Rust)
pnpm tauri:build    # gera os instaladores (msi + nsis)
```

O CI roda estes em todo push e pull request:

```bash
pnpm lint           # typecheck do frontend (tsc --noEmit)
pnpm test           # testes do frontend (vitest)
pnpm build          # bundle do frontend
cargo fmt   --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test  --manifest-path src-tauri/Cargo.toml
```

Como funcionam as releases e o atualizador: [docs/releases.md](docs/releases.md) (em inglês).

## Como funciona

```mermaid
flowchart LR
    I["Bandeja · atalhos · controle · CLI"] --> R["Backend em Rust<br/>(Tauri 2)"]
    U["React + Fluent UI v9<br/>(WebView2)"] <--> R
    R -->|IPolicyConfig| W["Core Audio do Windows"]
    W -->|IMMNotificationClient| R
```

| Camada   | Tecnologia                                                      |
| -------- | --------------------------------------------------------------- |
| Shell    | Tauri 2                                                         |
| Frontend | React 19, Vite 6, TypeScript, Fluent UI React v9, react-i18next |
| Backend  | Rust, crate `windows` (Core Audio / COM)                        |
| Config   | Plugin `store` do Tauri                                         |

O Windows não tem API pública para definir o aparelho de áudio padrão. O app usa
o `IPolicyConfig`, a interface COM não documentada por trás do painel de Som, e
acompanha as mudanças de aparelho pelo `IMMNotificationClient`. Assim, uma troca
feita em qualquer lugar (no app, por atalho, nas configurações do Windows)
aparece em todos.

## Créditos

A ideia vem do [SoundSwitch](https://github.com/belphemur/soundswitch). Este é
um projeto separado e não compartilha código com ele.

## Licença

[MIT](LICENSE) © Gabriel Leocadio
