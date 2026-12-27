# Changelog

All notable changes to this project are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
the project follows phased iterations (see `README.md`).

## [0.11.0] - 2026-12-27

### Added

- **Mutar ao bloquear o PC** (Configurações → Mudo, desligado por padrão): o
  microfone continua mudo depois de desbloquear, até você abrir.
- **Som ao mutar e desmutar o microfone** (Configurações → Mudo, desligado por
  padrão), um para cada sentido. Vale também para o botão do Teams durante a reunião.

### Changed

- A aba "Indicador" das Configurações agora se chama "Mudo".
- **Cor de destaque mais legível.** Botões, interruptores, barras de volume, ícones e
  links usam o mesmo tom que o Windows 11 usa em cada tema (mais claro no escuro, mais
  escuro no claro) e passam para outro tom quando o contraste não basta.
- Nas barras de volume, a parte vazia ficou mais discreta e não se confunde mais com a
  preenchida.
- No tema claro com Acrílico, a janela, a troca rápida e o menu ficam mais claros sobre um
  fundo escuro, e o item em uso ou sob o mouse não ofusca mais.
- A troca rápida da bandeja ficou mais larga e corta menos o nome dos aparelhos.
- Com o microfone mudo, só o ícone do botão na troca rápida fica vermelho, não o texto.
- No menu de clique direito, o ícone do item sob o mouse não muda mais de cor, como nos
  menus do Windows 11.

## [0.10.0] - 2026-12-22

### Added

- **Indicador de mudo só em reunião do Teams** (Configurações → Mudo → Quando
  mostrar): aparece durante a reunião, mudo ou aberto, e some quando ela acaba.

### Changed

- **Em reunião do Teams, mutar só o Teams** (Configurações → Mudo): a opção que
  acionava também o mudo de chamada do Windows agora detecta a reunião. Nela, o
  atalho muta só o Teams, e os outros apps continuam ouvindo o microfone. Fora de
  reunião, muta no Windows e não envia mais Win+Alt+K. Quem já usava a opção
  continua com ela ligada. Funciona com o Teams para desktop em português ou inglês.
- Mutar pelo botão do Teams durante a reunião aparece na bandeja e no indicador, e
  quem sai da reunião mudo continua mudo.

### Fixed

- Entrar em uma reunião com o microfone aberto na tela do Teams abria também o do
  Windows, mesmo que você o tivesse mutado antes.
- O app e o Teams terminavam em estados diferentes depois de mutar pelo botão do
  Teams, segurar o atalho por mais tempo ou apertá-lo várias vezes seguidas.

## [0.9.3] - 2026-12-21

### Fixed

- A troca rápida e o menu de clique direito da bandeja engasgavam ao abrir: a
  janela aparecia e só depois mudava de tamanho e de lugar, no meio da animação
  do Windows. Agora ela só aparece quando já está no tamanho certo.
- No menu de clique direito, o realce do item não ia até a borda da caixa.
- Com o Acrílico ligado, a troca rápida ficava 8 px mais perto da borda direita da
  tela do que devia, e o menu, 8 px à direita do clique.

## [0.9.2] - 2026-11-30

### Fixed

- A troca rápida da bandeja, o menu de clique direito, o banner de troca e o
  indicador de mudo ficavam com o idioma, o tema e a cor de destaque antigos
  até o app reiniciar. Agora pegam a escolha feita nas configurações na próxima
  vez que aparecem.

### Changed

- README reescrito para quem chega pelo GitHub: banner, recursos agrupados por
  assunto e o fluxo de release movido para `docs/releases.md`. Sai o aviso de
  "Early development".
- README em português (`README.pt-BR.md`) e screenshots novas nos dois idiomas,
  com o Acrílico, a troca rápida atual e o menu de clique direito.

## [0.9.1] - 2026-11-16

### Added

- **Ocultar dispositivos desconectados** (Configurações → Geral): esconde da lista
  principal os dispositivos desconectados, inclusive os favoritos. Antes um
  favorito desconectado sempre aparecia, e com "Somente favoritos" ligado a lista
  se enchia de fones Bluetooth "Desconectado". Desligado por padrão; o Bluetooth
  continua acessível pelo menu da barra de título.

## [0.9.0] - 2026-11-15

### Added

- **Material da janela principal** (Configurações → Geral): Acrílico (padrão),
  Mica, Mica Alt ou Sólido. A Mica tinge o fundo com a cor do papel de parede e é
  sutil; o Acrílico borra o que está atrás da janela. O Acrílico exige o Windows
  11 22H2; antes disso vira Mica, e no Windows 10 tudo fica sólido. Com os
  efeitos de transparência do Windows desligados o sistema pinta uma cor sólida.
- **Acrílico nos menus flutuantes** (ligado por padrão): a troca rápida da
  bandeja e o menu de clique direito. A janela passa a ter o tamanho do card e o
  sistema desenha canto e sombra; sem animação de entrada e saída. O volume na
  tela, o banner e o indicador de mudo continuam sólidos. Ver
  `docs/janela-material.md`.
- O Acrílico leva uma camada escura do tema por cima (60%), para o texto não se
  perder sobre um fundo claro; o blur continua aparecendo.
- **Troca rápida pelo teclado:** as setas (e Home/End) andam entre os aparelhos e
  o botão de mutar, Enter escolhe e Esc fecha. Um rodapé lembra as teclas.
- **Atalhos à vista:** os cabeçalhos "Saída" e "Entrada" mostram o atalho de
  ciclar, e o botão de mutar e o item do menu da bandeja mostram o de mutar.

### Changed

- O tema da janela (e, com ele, a barra de título do sistema) agora segue a
  preferência de tema do app, e não só a do Windows.
- **O aparelho em uso** ganha uma pílula à esquerda e um preenchimento sutil, no
  lugar do contorno colorido, na lista e na troca rápida.
- **Menu de clique direito sem fundo em cada item** sobre o Acrílico, como a
  lista de aparelhos; só o hover e o foco desenham preenchimento.

### Fixed

- O menu de clique direito ficou mais largo (320 px): com o atalho ao lado, o
  item "Mutar/desmutar microfone" quebrava em duas linhas.
- **O menu de clique direito "sambava" ao passar o mouse:** com o Acrílico a
  janela é o próprio card, sem folga, e uns pixels de diferença entre o tamanho
  pedido e o obtido faziam a página rolar sob o ponteiro. O card agora mede o
  viewport depois de pedir o tamanho e pede a diferença.

## [0.8.0] - 2026-11-14

### Changed

- **Volume na tela e banner de troca de dispositivo com o visual do Windows
  11:** cantos de 8 px no lugar da pílula, borda fina e fundo opaco (a janela é
  transparente, então não havia o que desfocar e o fundo translúcido só ficava
  turvo sobre um jogo). O banner perdeu o rótulo em caixa alta: agora traz o
  nome do aparelho e, embaixo, "Saída de som" / "Entrada de som", com o ícone
  neutro (o do accent sumia num accent escuro).
- **Fonte Segoe UI Variable**, a que o resto do Windows 11 usa, em todas as
  janelas. O Fluent web pede a Segoe UI estática, do Windows 10.
- **Animação de saída** no banner, no volume na tela e no flyout/menu do tray:
  antes eles sumiam de uma vez. Respeita a opção de reduzir animações do
  Windows.

### Added

- **Segurar o atalho de volume repete o passo.** Depois de uma pausa de 0,4 s o
  volume sobe ou desce continuamente até soltar a tecla ou chegar ao limite; um
  toque rápido continua sendo um passo só. Antes era preciso apertar uma vez por
  passo.

### Fixed

- **A barra do volume na tela não aparecia.** Só o ícone e o número eram
  visíveis: a barra ficava com largura zero.
- O banner só animava a primeira troca de dispositivo; as seguintes apareciam
  sem animação.
- **"Iniciar com o Windows" voltava desligado depois de instalar uma versão
  nova.** O instalador remove a entrada do Windows ao instalar por cima de uma
  instalação existente. O app agora guarda a sua escolha e registra a entrada de
  novo ao abrir. Quem já perdeu a opção precisa ligá-la uma vez. Ver
  `docs/autostart-e-reinstalacao.md`.
- **"Controle de volume no menu rápido" desligado continuava aparecendo** no
  menu da bandeja até o app reiniciar. A janela do menu fica viva entre as
  aberturas e só lia essa opção uma vez; agora relê a cada abertura.

## [0.7.1] - 2026-11-14

### Fixed

- **Favoritos que sumiam** depois de atualizar o driver de vídeo ou trocar um
  dongle USB de porta. O Windows dá um ID novo ao mesmo aparelho e o favorito
  ficava preso ao ID velho, invisível. Agora o app guarda o nome do aparelho e
  leva o favorito para o ID novo sozinho (inclusive o prefixo `3- ` que o
  Windows põe no nome ao mudar de porta). O que não tem par aparece como "Não
  encontrado", com botão de remover, em vez de sumir. Ver
  `docs/favoritos-e-ids-de-endpoint.md`.
- Abrir o app uma segunda vez agora só traz a janela aberta para a frente. Duas
  instâncias regravavam o `config.json` uma por cima da outra e podiam desfazer
  favoritos adicionados na outra.
- Um clique na estrela antes de os favoritos terminarem de carregar apagava os
  favoritos da outra direção; uma leitura em andamento também podia desfazer
  uma alteração recém-feita.

### Build

- O build de dev ocupa cerca de um terço do espaço em disco e compila na
  metade do tempo: o `target/` limpo caiu de 6,82 GB para 2,15 GB e o build de
  2m46s para 1m27s. O crate deixou de gerar as bibliotecas usadas só no mobile,
  e o perfil de dev passou a gravar só as tabelas de linha. Ver
  `docs/build-profile.md`.

### Docs

- Registrada a decisão de manter o Tauri em vez de migrar para o GPUI, com o
  que pesou e quando reavaliar: `docs/decisions/0001-manter-tauri-em-vez-de-gpui.md`.

## [0.7.0] - 2026-10-31

### Added

- **Mutar todos os microfones** *(Settings → Mudo)*: o atalho de mudo passa a
  silenciar todos os microfones ativos, não só o padrão, o que cobre apps
  fixados em um microfone específico. Um microfone conectado com o mudo ligado
  entra mudo, e o CLI `mute` segue a mesma opção. Desligado por padrão.
- **Acionar também o mudo de chamada do Windows** *(Settings → Mudo)*: junto
  com o mudo, envia Win+Alt+K para que o Teams mute a si mesmo. É um
  alternador sem estado legível, então pode ficar invertido se o mudo for feito
  pelo botão do app. Desligado por padrão. Ver `docs/mic-mute-scope.md`.
- **Menu da bandeja com visual Fluent**: o clique direito nos ícones da bandeja
  deixa de abrir o menu clássico do Win32 e passa a abrir um menu Fluent, com
  ícones, cantos arredondados e o tema do app (claro/escuro e cor de destaque).
  Abre ao lado do cursor, no monitor do ícone, e fica acima de jogos em tela
  cheia como o flyout. Setas, Enter e Esc funcionam. As entradas são as mesmas
  de antes.

### Changed

- Ícones do microfone na bandeja redesenhados: microfone branco com contorno
  fino e sem fundo quando ativo, e um quadrado vermelho que preenche o
  slot, com o microfone grande e a barra diagonal, quando mudo. Antes eram um contorno cinza
  que quase sumia a 16 px.

## [0.6.0] - 2026-09-29

### Added

- **Ação do clique esquerdo na bandeja, por ícone** *(Settings → Geral)*: cada
  ícone da bandeja (microfone e o opcional de dispositivo) pode ter sua própria
  ação de clique esquerdo — abrir o menu rápido de dispositivos, mutar/desmutar
  o microfone, mutar/desmutar a saída, alternativa para o próximo dispositivo
  favorito, abrir o app ou abrir as configurações de som do Windows. O clique
  direito continua abrindo o menu. O padrão de ambos continua sendo o menu
  rápido (o comportamento de antes), e o dropdown do ícone de dispositivo fica
  desabilitado quando ele está oculto. Com um só ícone, vale a ação configurada
  para o microfone.

### Docs

- Added package-manager distribution (winget, then Scoop) and a Microsoft Store
  listing (Microsoft signs the MSIX package, so no paid Authenticode cert is
  needed for that channel) to the roadmap as easy-install items.

## [0.5.0] - 2026-09-21

### Added

- **Atalhos de controle (XInput)** *(opcional, Settings → Atalhos → Controle)*:
  com a opção ligada, segurar **LB + RB** no controle (player 1) e apertar um
  botão dispara a ação — **A** cicla a saída, **B** cicla a entrada, **X** muta
  o microfone, **Y** muta a saída, **D-pad ↑/↓** ajustam o volume. Implementado
  com polling puro de `XInputGetState` (API oficial, user-mode, só leitura —
  sem hooks, sem driver, sem input sintético), o perfil que anti-cheats não
  incomoda. Off por padrão. Limitações por desenho: o botão Home é reservado
  pelo sistema e não pode ser modificador, e os botões do chord também chegam
  ao jogo (o app não os consome — consumir exigiria hooks/driver).

## [0.4.9] - 2026-09-21

### Added

- **Sobre o app na aba Suporte** *(Settings → Suporte)*: a aba agora mostra a
  versão em execução, a licença (MIT) e o copyright, além de um botão
  **Verificar atualizações** que dispara a mesma checagem do item da bandeja —
  o resultado (em dia, nova versão, erro) chega como notificação e, se houver
  versão nova, a barra de atualização aparece na janela principal.

## [0.4.8] - 2026-09-21

### Added

- **Desconectar Bluetooth ao trocar** *(opcional, Settings → Geral)*: quando o
  dispositivo padrão de saída muda, o aparelho Bluetooth que deixou de ser o
  padrão é desconectado automaticamente — cobre qualquer caminho de troca
  (janela principal, atalho global, CLI, painel de som, auto-switch). Dispara
  o mesmo mecanismo nativo do botão manual (`KSPROPERTY_ONESHOT_DISCONNECT`
  via topologia do driver, sem desinstalar serviços) e, com notificações
  nativas ligadas, mostra um toast discreto de confirmação. Desativado por
  padrão.

### Fixes

- **Linha-fantasma durante o handshake Bluetooth** (o LG ULTRAGEAR desativado
  aparecendo "ativo" por alguns segundos): quando o Windows reconstrói a
  topologia de endpoints no meio de uma conexão, objetos COM stale fazem
  `GetState()` falhar — e o enumerator tratava falha como `active` ("melhor
  oferecer do que esconder"). Falha agora vira `unplugged` (dimmed, e oculto
  se não for favorito), que é o que um endpoint em teardown realmente é.
- A lista principal atualizava a cada evento `device-changed` do burst de
  handshake (scrollbar e linhas pulando); o refetch agora é trailing
  (600 ms), então um burst inteiro resulta em um único refresh com o estado
  final. Trocas pela própria UI continuam imediatas.
- **Cascata de reconexão** (vídeo do usuário, frames a 10 fps): conectar o
  fone → auto-switch assumia o default *no meio do handshake* → o aparelho
  oscilava e o Windows revertia o default → o auto-desconectar então cortava
  a conexão do aparelho que tinha acabado de conectar, e o Windows exibia por
  um instante dispositivos como o LG ULTRAGEAR ao reatribuir o default. Agora
  há uma janela de assentamento nos dois ganchos: o auto-switch espera ~2 s e
  reconfirma que o aparelho continua ativo antes de assumir, e o
  auto-desconectar espera ~3 s e desiste se o default oscilar de volta para o
  aparelho. Os demais refreshes (tray, volume, mute) não esperam mais junto.
- Reconectar logo depois de desconectar às vezes era ignorado pelo aparelho
  (parecia "rejeitar": a interface oscilava conectado/desconectado e nada
  conectava — a segunda tentativa ia). Agora o connect espera a conexão
  estabilizar (duas leituras consecutivas) e, se não assentar, repete o
  one-shot automaticamente uma vez antes de falhar; o controle mostra o
  spinner durante esse período.
- A lista Bluetooth do app reagia a cada evento intermediário do handshake e
  piscava os estados; os refetch disparados por `device-changed` agora são
  agrupados (300 ms).
- No menu Bluetooth da barra de controles, aparelhos conectados vão para o
  topo com o ícone em cor de destaque.

## [0.4.7] - 2026-09-19

### Added

- Controle manual de dispositivos Bluetooth de áudio pareados: eles agora aparecem
  marcados com um ícone de Bluetooth na lista (principal e flyout), com botão de
  conectar/desconectar na linha (liga/desliga os perfis A2DP/hands-free via
  `BluetoothSetServiceState`) e um menu de dispositivos Bluetooth na barra de
  controles da title bar. A correlação endpoint ↔ aparelho pareado é feita pelo
  nome entre parênteses do endpoint (`PKEY_Device_EnumeratorName == BTHENUM`);
  o property store do endpoint não expõe a MAC do pareamento. Parear novos
  aparelhos continua no fluxo nativo do Windows. O auto-desconectar ao trocar de
  dispositivo padrão fica para uma fase seguinte.

### Fixes

- Conectar/desconectar foi refeito pelo caminho nativo do Windows (propriedade
  one-shot `KSPROPSETID_BtAudio` no filtro de áudio do driver, via topologia do
  endpoint — abordagem do ToothTray). O `BluetoothSetServiceState` inicial
  *desinstalava* o serviço A2DP ao desconectar: o aparelho sumia do menu
  Bluetooth e dos endpoints de áudio (com os favoritos), e reconectar parava de
  funcionar. Agora a desconexão mantém os serviços instalados, o aparelho
  permanece listado (e na lista de favoritos) e reconectar funciona.
- A listagem de aparelhos passou a filtrar pela **classe do dispositivo**
  (áudio/vídeo) em vez dos serviços instalados, então nenhum aparelho pareado
  de áudio some da lista ao ser desconectado.
- Sem rádio Bluetooth (ou desativado no sistema), a UI esconde todo o recurso:
  o botão Bluetooth não aparece e o erro "no Bluetooth radio available" deixou
  de ser exibido.
- Nota: **desligar o aparelho remotamente não é possível** — nenhuma API do
  Windows (Win32, WinRT ou o filtro de áudio) expõe "power off" de um
  dispositivo Bluetooth remoto. Após desconectar, ele fica em modo conectável
  (piscando) até o próprio firmware desligar (muitos o fazem após alguns
  minutos ou ao ser guardado). Uma conexão reconecta e uma desconexão derruba
  o perfil de áudio; o resto é com o aparelho.

## [0.4.6] - 2026-09-17

### Fixes

- O indicador de mudo desaparecia ao clicar em "Mostrar área de trabalho" (ou
  Win+D): o shell minimiza a janela e não avisa o app, e o overlay ficava
  escondido até o próximo toggle de mudo. Um `SetWinEventHook`
  (`EVENT_SYSTEM_MINIMIZEEND`) restaura a janela assim que o shell a minimiza
  (`shell.rs`).

## [0.4.5] - 2026-09-17

### Fixes

- Overlay voltava *abaixo* das janelas depois de acordar do lock: o
  `set_always_on_top` do tao só chama `SetWindowPos` quando sua flag interna
  **muda**, e como as janelas já nascem `alwaysOnTop` a flag nunca muda — o
  re-afirmar era um no-op enquanto o Windows tinha tirado a janela do *topmost
  band* sem avisar. As janelas auxiliares agora re-afirmam o topo com
  `SetWindowPos(HWND_TOPMOST)` direto (`auxwin::reassert_topmost`), em cada show
  e retentativa.
- `power.rs` também trata `WM_DISPLAYCHANGE`: quando a resolução/topologia muda
  (comum ao acordar numa doca), as janelas auxiliares se re-posicionam para o
  monitor correto.

## [0.4.4] - 2026-09-16

### Fixes

- Overlay e banner podiam ficar invisíveis depois de o PC acordar da suspensão
  ou do lock: o WebView2 suspende o renderer enquanto a máquina dorme e só o
  retoma numa transição invisível→visível, mas a janela já estava visível, então
  nada disparava a retomada. O backend agora escuta resume/session-unlock
  (`power.rs`), esconde e reexibe o overlay (e reaplica os estilos das três
  janelas auxiliares) e relê o estado de mute e do device padrão. Também para de
  alternar `set_ignore_cursor_events` a cada retentativa, que raceava a
  composição do DWM no Windows 10 (tauri-apps/tauri#15947).

## [0.4.3] - 2026-09-12

### Fixes

- Banner de notificação de troca de dispositivo às vezes não aparecia: o
  primeiro `window.show()` podia cair enquanto o WebView2 ainda carregava
  `index.html` e falhar silenciosamente, e as retentativas só re-emetiam o
  evento, nunca voltavam a mostrar a janela. Re-exibe a janela em cada
  retentativa (mesma correção que o overlay recebiu).

## [0.4.2] - 2026-09-11

### Fixes

- O flyout do tray não refletia favoritos alterados na janela principal: a
  webview, criada uma única vez e suspensa enquanto oculta, nunca relia o
  store. O backend agora re-emite os favoritos a cada abertura do flyout.

## [0.4.1] - 2026-09-11

### Fixes

- Overlay de microfone às vezes não aparecia no startup — race do WebView2
  congelado perdia `window.show()` e eventos. Re-exibe a janela nas retentativas
  e reforça no fallback do frontend.

## [0.4.0] - 2026-09-10

### Features

- Settings: nova aba "Suporte" com botão para abrir a página de issues do GitHub.

### Docs

- Refreshed the README screenshots to the current UI (app-drawn title bar with
  the controls in it, per-device volume, disconnected devices) and added one of
  the tray quick-switch flyout.
- The README's feature list and roadmap now reflect what shipped in `0.3.x`:
  accent-colour theming, the custom title bar and disconnected favourites
  keeping their place are done; code signing and per-app profiles remain. Same
  correction to the status paragraph in `CLAUDE.md`.
- The app has a product site: the README links to
  `leocadio.dev/fluent-sound-switcher/` and to the privacy policy published
  alongside it, and a Privacy section summarises what leaves the machine — the
  full text has a single source, in the portfolio repo, and is not copied here.
  `CLAUDE.md` records where that site lives and what a release has to keep in
  sync with it.

## [0.3.3] - 2026-08-29

<!-- release-notes -->
Fixes the note in the Hotkeys settings that was drawn outside its own box.

<!-- /release-notes -->

### Fixes

- **The media-key note in the Hotkeys tab still spilled out of its box.** The
  previous attempt switched Fluent's `MessageBar` to `layout="multiline"`, which
  is not enough: it sizes the box for two lines and simply draws a third one
  past the border. Settings notices are a plain box now (`SettingsNotice`) that
  grows with whatever it holds — the same reason `SettingRow` exists.

## [0.3.2] - 2026-08-29

<!-- release-notes -->
A round of fixes for things that were visibly wrong.

- **The custom title bar actually works now.** Minimize, maximize, close and
  dragging the window all did nothing before — the app was missing the
  permissions Windows requires for them, and the click never reached the
  buttons.
- **Volume changed from Windows moves the app's slider again.** It only tracked
  changes made inside the app.
- **The floating indicators stopped flickering** when cycling devices or holding
  a volume key: they were replaying every intermediate state on the way to the
  final one.
- Tidied the Hotkeys tab, where the shortcut buttons did not line up and a long
  note overflowed its box.

<!-- /release-notes -->

### Fixes

- **The custom title bar's buttons did nothing, and the window would not drag.**
  Two causes stacked. `core:default` does not grant `minimize`, `maximize`,
  `close` or `start-dragging` — they are opt-in, and were missing from the
  capabilities, so every call was denied. On top of that, WebView2 materialises
  a drag region as a real window above the page (`DRAG_BAR_WINDOW_CLASS`), which
  swallowed the clicks meant for the caption buttons; they now declare
  `app-region: no-drag` explicitly. The reason this shipped at all: the calls
  were written as `void appWindow.minimize()` with no `.catch()`, so a denied
  permission looked exactly like nothing happening.
- **Volume changed from Windows did not move the app's slider.** The
  `volume-changed` listener is registered once, and it read the device list from
  its closure — pinning it to the empty array of the first render, so the lookup
  for the default device never matched. It reads through a ref now.
- **Overlays flickered through stale states** when cycling devices or nudging
  the volume quickly. Each push re-emits a few times to cover a webview whose
  renderer is still resuming, but those retries did not check whether a newer
  state had superseded them, so an earlier payload would redraw over a later
  one. Retries now stop as soon as the state moves on — the same fix in the
  banner, which had it too.
- The Hotkeys tab looked ragged: accelerators vary in length, and a button
  sized to its content left the column with an uneven edge. The hotkey button
  is a fixed width now.
- Added the `key` prop missing from two settings lists rendered with `.map()`.
- Message bars carrying a sentence rather than a few words now use Fluent's
  `multiline` layout: the default does not grow the bar to fit, so the text
  spilled past its own border.

## [0.3.1] - 2026-08-29

<!-- release-notes -->
**A headset that falls asleep no longer disappears.**

If you favourited a wireless headset and it went to sleep — or you unplugged
something — it used to drop out of the list entirely and lose its turn in the
cycle order until it came back. Now it stays where it was, dimmed and marked
"Disconnected", keeping its star and its place. Cycling simply skips over it.

Only favourites are kept that way. Windows remembers plenty of devices you have
plugged in over the years, and listing all of them would be noise.

<!-- /release-notes -->

### Phase 21 — Disconnected devices keep their place

A sleeping wireless headset used to vanish from the list *and* from the cycle
order, so a favourite lost its turn until it woke up. `list_audio_devices`
filtered on `DEVICE_STATE_ACTIVE`, which is exactly the set that excludes it.

- Unplugged and disabled endpoints are enumerated too, each carrying its
  `state`. `NOTPRESENT` stays out: that means the driver is gone, so it is not
  something plugging anything back in would restore.
- **The main list keeps them when they are favourites** — dimmed, labelled
  "Disconnected", not selectable, but holding their place and their star, so you
  can still unfavourite one without waking it. Every other endpoint Windows
  merely remembers stays hidden, since that would be clutter.
- **Cycling skips them** rather than stopping on a device it cannot select; the
  favourite keeps its position in the order for when it comes back.
- The tray flyout hides them outright: it is a quick-switch menu, and a row you
  cannot pick is only in the way.
- No volume is requested for an endpoint that cannot report one.

## [0.3.0] - 2026-08-29

<!-- release-notes -->
This one is about the app looking like it belongs on your desktop.

**It uses your Windows accent colour.** Not just the one colour — Windows also
derives three darker and three lighter shades, already tuned, and the whole
palette is built from those. On by default; Settings → General turns it off if
you prefer the standard blue. Change the accent in Windows and the app follows
without a restart.

**The app draws its own title bar**, with its controls in it. The favourites
filter, the mic toggle, settings and refresh moved up into the caption instead
of taking a row of their own.

Prefer the Windows title bar? Settings → General switches back, live. Worth
knowing: the system bar is the only way to get the Windows 11 snap-layouts menu
when you hover the maximize button — an app-drawn bar cannot offer it, because
the flyout needs a hit test the webview never lets through.

**Also**

- A **Download for Windows** button on the README and every release page,
  pointing at a link that does not change between versions.
- Settings rows are easier to read: each explanation now sits under its label
  instead of squeezing it into a narrow column.

<!-- /release-notes -->

### Phase 20 — Custom title bar

- **The app draws its own title bar**, matching the rest of the interface: the
  icon, the name and caption buttons using the same Segoe Fluent Icons glyphs
  Windows uses, down to the red hover on close. Dragging, double-click to
  maximize and edge resizing all still work.
- **Settings → General picks who draws it**, app or system, applied live with no
  restart (`titleBarStyle`, default `custom`).
- **The app's controls moved into the caption** — the favourites filter, mic
  toggle, settings and refresh now ride in the title bar's empty middle instead
  of a row of their own, the way VS Code and Discord do it. That is a whole row
  of vertical space back. They sit outside the drag region, since anything
  inside it drags the window instead of taking the click; in "system" mode they
  fall back to a header row.
- **Settings rows stopped looking cramped.** Fluent's `Field` with
  `orientation="horizontal"` puts the hint in a third column to the *right* of
  the control, squeezing labels down to two or three words a line. The new
  `SettingRow` stacks the explanation under the label, so both get the row's
  full width.

The reason that option exists: **the Windows 11 snap-layouts flyout cannot work
under an app-drawn bar here**, and this was measured rather than assumed. The
flyout needs the top-level window to answer `WM_NCHITTEST` with `HTMAXBUTTON`,
so the window procedure was subclassed to do exactly that. Instrumenting it
showed 18 hit tests arriving while the pointer was over the window's borders and
zero over the maximize button: WRY stacks six child windows (`WRY_WEBVIEW`,
`Chrome_WidgetWin_0/1`, `Chrome_RenderWidgetHostHWND` and others) across the
whole client area, and they consume the pointer before the top-level window is
ever consulted. Tauri hits the same wall — it ships a `TAURI_DRAG_RESIZE_BORDERS`
child window precisely because it cannot use the parent's hit test for resizing
either. The subclassing code was deleted rather than left in place doing
nothing, and anyone who wants the flyout can switch the title bar to `system`.

### Phase 19 — Follow the Windows accent colour

The app was Fluent-shaped but always Fluent-blue, next to a desktop the user
had already coloured to taste.

- **The palette is built from the Windows accent colour**, on by default, with a
  switch in Settings → General to go back to the Fluent blue.
- Windows does not just expose one accent colour: it derives three darker and
  three lighter shades, already tuned by Microsoft. Those are used as anchors
  for the sixteen-stop Fluent brand ramp instead of computing shades from a
  single hex — they are the shades the rest of the desktop uses. The accent
  proper is pinned to stop 80, the one Fluent paints buttons and the active row
  with, so that shade is exactly what the user picked rather than an
  interpolation near it.
- Changing the accent colour in Windows updates the app live
  (`UISettings::ColorValuesChanged`), including the tray flyout and the banner.
  The handler re-reads and compares before emitting, since that event also fires
  for light/dark switches.
- Falls back to the default palette when Windows will not report the colour, or
  when a shade comes back unparseable — a half-derived ramp is worse than none.
- `useSystemTheme` takes its light/dark pair as an argument now, so the same
  hook serves the default palette and the accent-derived one.

### Release tooling
- **A download button that points at a stable URL.** Asset names carry the
  version, so `releases/latest/download/...` was never a link that kept
  working. Each release now also publishes the installer as
  `FluentSoundSwitcher-Setup.exe`, which the README badge and the release page
  link straight at — one click, no version to pick, no page to read.
- **`pnpm release <version>`** does the bump, changelog close, commit, tag and
  push. It refuses to run off master, with a dirty tree, on an existing tag, on
  a version that is not newer, or with an empty `[Unreleased]` section, and it
  runs the full check suite before writing anything — pushing a tag publishes to
  every installed copy, so it should not be five manual steps that can each be
  got wrong. `--dry-run` and `--no-push` for a look first.
- Fixed the release notes' compare link resolving a version against itself.
  `execSync` goes through cmd.exe on Windows, where the bare `^` in `${tag}^`
  is an escape character and vanished, leaving `git describe` to find the tag
  it was asked to look behind.

## [0.2.0] - 2026-08-28

<!-- release-notes -->
The first release since the auto-updater started working — if you are on 0.1.x,
this is the one that reaches you.

**Volume, finally.** Every device gets a volume slider: the one you are using
keeps it open, the rest a click away. You can mute outputs, not just the
microphone, and bind hotkeys for volume up/down and output mute — media keys
included. A volume OSD shows the level over fullscreen games, like the mute
indicator already did.

**Fixes that matter if you have more than one screen or more than one mic**

- The floating windows (mute indicator, switch banner, volume OSD, tray flyout)
  went to the primary monitor no matter what. They now follow your cursor, and
  Settings lets you pin them elsewhere.
- Switching your default microphone left the tray icon and the overlay showing
  the *old* mic's mute state.
- A hotkey another app had already claimed failed silently and looked like it
  worked. The Hotkeys tab now tells you which ones did not register.
- Renaming a device in the Windows sound panel left the old name in the list.
- Your theme and language reset to the defaults on every launch.
- The tray menu and the notifications were Portuguese regardless of the language
  you picked.

**Also**

- The device list is tighter: no more "Active" badge repeating what the
  highlight already says.
- A log file you can open from Settings → General, for when something needs
  reporting.
- Under the hood: logging throughout, CI on every push, and the first tests in
  the project.

<!-- /release-notes -->

### Phase 17 — Device list polish

Feedback on the Phase 16 UI, verified by screenshotting the running app rather
than reasoning about the markup.

- **The "Active" badge is gone.** The brand border and background already say
  which device is in use, so the labelled badge was saying it twice. It is now
  the same discreet check the flyout uses — colour alone does not carry for
  everyone, so something non-colour had to stay.
- **The volume slider no longer stretches every row.** The volume worth
  reaching for is almost always the one on the device actually in use, so that
  row keeps its slider open and the others expand from a chevron. It sits
  beside the favourite star and does not interfere with picking a device: the
  name is still the button that switches.
- **The app name is out of the window body.** The native title bar already
  carries it, along with the same icon, so the header is now a plain toolbar.
  The "favorites only" switch moved up into it, removing a row of its own.
- The slider spans the row, with the level readout in the same column as the
  favourite star, so the row has a straight trailing edge. (It was briefly
  capped at 280px on the theory that a full-width slider reads as a progress
  bar; on screen that just left a wide gap and stranded the number mid-row.)
- **The check and the chevron now line up.** They sit in the same column but
  had different widths (an 18px icon against a 28px button), so the two
  staggered down the list. Both occupy one 28px slot now.
- **Fixed the mute overlay drawing its full-width face inside the icon-only
  window**, clipping the label. The window is created hidden, so its WebView2
  renderer is frozen and can drop every `overlay-state` event pushed at it; the
  component then kept its initial guess forever. It now asks the backend for the
  real state on mount (`get_overlay_state`) instead of depending on having
  caught an event.

### Phase 16 — Volume: the UI

Phase 15 gave the backend everything it needed; this is where it becomes
something you can see and use.

- **A volume slider on every device row**, with a mute button and a level
  readout. It lives in the shared `DeviceRow`, so the main list and the tray
  flyout get it from one implementation. Levels are read on demand rather than
  folded into `list_audio_devices`: that would mean activating an
  `IAudioEndpointVolume` interface for every endpoint on every refresh, and the
  list is refetched on each `device-changed`.
- Dragging writes on a 40 ms debounce — the slider moves immediately, the device
  is not asked to change once per pixel.
- **The volume OSD renders**: a level bar in the overlay window, appearing over
  fullscreen games like the mute indicator does. The overlay now switches on the
  `kind` field of its payload.
- **Media keys can be bound.** `toAccelerator` accepted only letters, digits and
  function keys, all requiring a modifier, so the new volume actions had no key
  anyone would want to use. Media keys are now accepted bare (they cannot be
  typed by accident) along with the navigation keys, and the Hotkeys tab warns
  that binding one takes it away from Windows while the app runs.
- **A Volume tab** in settings: OSD on/off and position, sliders in the list,
  sliders in the flyout (off by default — the tray menu is deliberately tight).

### Phase 15 — Volume: the backend

The app could switch devices and mute the microphone, and that was the whole
extent of its relationship with volume. `IAudioEndpointVolume` was already being
activated, but only `GetMute`/`SetMute` were ever called, on the default capture
endpoint alone.

- **`audio/volume.rs` now works on any device, in either direction.**
  `get_volume` / `set_volume` (clamped — the value comes from a slider) /
  `step_volume` / `toggle_mute` / `is_muted` / `set_mute`, each taking an
  optional device id and falling back to that direction's default endpoint.
  `step_volume` uses `VolumeStepUp`/`VolumeStepDown` rather than adding a fixed
  amount, so the increment is the one Windows itself uses for that endpoint.
- **Output mute exists.** `MuteState` held a single flag, so there was nowhere
  to put it; it now tracks the microphone and the default output separately,
  with an `output-mute-changed` event.
- **Volume changed elsewhere is mirrored** (`audio/volume_events.rs`): an
  `IAudioEndpointVolumeCallback` on the default output emits `volume-changed`,
  so the keyboard volume wheel and the Windows mixer no longer leave the app
  showing a stale level. It is re-armed when the default output changes — the
  callback is bound to one endpoint — and the previous registration is undone so
  they do not accumulate. Like the device notifications, the handler only reads
  a value and hands it off; it does no COM work on the audio thread.
- **Three new hotkey actions**: volume up, volume down and toggle output mute.
  They default to *unbound* on purpose: registering the media keys globally
  takes them away from Windows, so it has to be the user's choice.
- **Volume OSD**, reusing the existing overlay window rather than adding a fifth
  WebView2 instance: the payload is now discriminated (`kind: "mute" |
  "volume"`), the OSD auto-hides after 1.5 s and then restores the mute
  indicator. A generation counter keeps a burst of volume presses from having
  the first one hide what the last one is showing.
- New commands: `get_device_volume`, `set_device_volume`, `toggle_device_mute`,
  `get_device_muted`, `toggle_output_mute`, `get_output_muted`.

Note on `unsafe`: the volume registration is kept in a static so it can be
undone, and COM interfaces are not `Send`. It is wrapped in a newtype with an
explicit `unsafe impl Send`, justified by `ensure_com` initialising COM as
`COINIT_MULTITHREADED` (no thread affinity) and by every access going through
the mutex that holds it.

### Phase 14 — Frontend correctness & structure

#### Fixes
- **Settings wrote to disk twice per change.** Five hooks called `save(...)`
  *inside* a `setState` updater. Updaters must be pure, and React 19 runs them
  twice under StrictMode, so every toggle wrote the config twice and fired its
  backend command twice (re-registering hotkeys, re-applying the overlay). The
  new value is now derived from a ref and persisted outside the updater.
- **The refresh button gave no feedback.** `loading` was only ever set to
  `false`, so it never returned to `true` and the button never disabled. A
  background refresh (from a `device-changed` event) deliberately skips the
  flag, so the list the user is reading does not blank out.
- **A pending switch froze the whole list.** Every row was disabled while any
  device was switching; only the row being switched is now.
- **Errors were shown as raw COM text in English.** Failures now map to a
  translated sentence with a "try again" button, keeping the backend message as
  secondary detail for a bug report. The flyout discarded errors entirely, so a
  failure there looked like "no favorites".
- **The mute overlay and the switch banner ignored the theme.** Their colours
  were hardcoded hex in plain CSS, so they were always dark. Both use Fluent
  tokens now, and the overlay finally renders inside a `FluentProvider` like the
  other windows.

#### Structure
- New `DeviceRow` is shared by the main list and the tray flyout, which had
  hand-rolled two copies of the same markup and near-identical style blocks.
- `SettingsDialog` went from 415 lines and fourteen drilled props to a 147-line
  shell over four tab components. Its panel no longer changes height between
  tabs.
- New `usePersistedConfig` and `useTauriEvent` replace the load/save and
  listen/unlisten boilerplate repeated across the hooks.

#### Config
- The store is versioned (`schemaVersion`) with a migration hook, and every
  value is validated on read. Loading used to be a shallow merge with no
  checking, so a hand-edited or downgraded `config.json` could hold
  `"position": "middle"` and hand it straight to the backend. The option lists
  are exported once and used by both the dropdowns and the validation.
- `startMinimized`, `showDeviceIcon` and `overlayMonitor` were missing from the
  store defaults, so a fresh `config.json` did not contain them.

#### Translations
- `t()` keys are now type-checked against the catalogue, and en.json is held to
  pt-BR's exact shape at compile time — a missing or misspelled key used to
  render as the raw key at runtime. Turning this on immediately caught
  `settings.deviceIcon`, which does not exist (the key is `showDeviceIcon`).
- Removed five keys referenced nowhere; moved the shared anchor points to their
  own `positions` namespace (the banner dropdown was borrowing the mute
  overlay's); `hotkeys.close` labelled the dialog's close button and is now
  `common.close`; nested the theme labels, which were flattened
  `"theme.system"` keys that only resolved by accident.

#### Accessibility
- `aria-pressed` on the favorite star and the mute toggles, `aria-current` on
  the active device, `aria-label` on the icon-only header buttons, list
  semantics on the device sections, and a visible focus ring on the custom
  buttons, which had none once their border was cleared.

#### Tests
- Vitest, with 14 tests covering the config validation/migration and the
  accelerator parsing. `pnpm test` runs in CI.

### Phase 13 — Backend correctness

#### Fixes
- **Changing the default microphone left the mute state stale.**
  `OnDefaultDeviceChanged` only handled `eRender`, so after switching mics the
  tray icon and the on-screen overlay kept reporting the *previous* device's
  mute status until something else refreshed it. The capture branch now calls
  `mute::refresh`.
- **The floating windows ignored every monitor but the primary one.** The mute
  overlay and the switch banner positioned themselves from `primary_monitor()`
  with a hardcoded 1920x1080 fallback, and the flyout read `SPI_GETWORKAREA`,
  which is also primary-only. On a multi-monitor setup they appeared on the
  wrong screen — for windows whose entire purpose is being visible over the
  fullscreen game in front of you. New `auxwin.rs` resolves the target monitor's
  work area (and its real scale factor), with a new "Monitor for floating
  windows" setting: follow the cursor (default), the primary monitor, or the
  monitor of the focused window.
- **Renaming a device did nothing.** `OnPropertyValueChanged` was a no-op, so a
  device renamed in the sound panel kept its old name in the list. It now
  refreshes on `PKEY_Device_FriendlyName`, debounced because Windows fires those
  notifications in bursts.

#### Windows audio callback thread
- The `IMMNotificationClient` handlers ran everything inline on the Windows
  audio service's thread: a single device arrival did three config-file reads,
  two COM enumerations and a default-device switch, which Microsoft explicitly
  warns against. Handlers now capture what they need and hand the work to a
  blocking task.

#### Performance
- `config.rs` re-read *and* re-parsed the whole store file on every getter — one
  device switch cost three full reads, some from that COM callback. It now
  caches the parsed document and only re-reads when the file's mtime moves.

#### Translations
- The tray menu, its tooltips, the notification titles and all ten updater
  messages were hardcoded in pt-BR, so an English user got a half-translated
  app. New `i18n.rs` holds them, keyed off the frontend's `language`; switching
  the language rebuilds the tray immediately (`set_language`).
- **Language and theme now persist.** Both lived in component state only and
  reset to the defaults on every launch, and the flyout/banner windows hardcoded
  "system" no matter what was chosen. They are read before the first render, and
  `<html lang>` follows the active language instead of being pinned to pt-BR.

#### Housekeeping
- The CLI reimplemented the store path and the favorites parsing; both now come
  from `config` (the CLI still derives its app-data dir from `%APPDATA%`, having
  no `AppHandle`).
- First unit tests in the project (`i18n.rs` language fallback).
- Fixed a `clippy::chunks_exact_to_as_chunks` failure in `device_icon.rs`; the
  CI toolchain is newer than the local one and caught it first.

### Phase 12 — Observability & CI

Foundation work for V2: the app could not be debugged from a user report, and
nothing verified the code outside a release tag.

#### Logging
- Added `tauri-plugin-log` (`logging.rs`): a rotating file in the app log dir
  (2 MiB, `KeepOne`), plus stdout in dev builds. The GUI binary is
  `windows_subsystem = "windows"`, so the three `eprintln!` it had went nowhere.
- Replaced the failures that used to vanish into `let _ =` with real log lines:
  a `CoInitializeEx` error (as opposed to the benign `S_FALSE`/
  `RPC_E_CHANGED_MODE`), a corrupt `config.json` silently reverting every
  setting to its default, `SPI_GETWORKAREA` failing and parking the flyout at
  0,0, failed tray icon/tooltip updates, a failed auto-switch, native toasts and
  the switch sound, and every updater step.
- New "Abrir pasta de logs" button in Settings → General (`open_log_folder`
  command, `ShellExecuteW` — no extra plugin).

#### Hotkeys that silently did not register
- `hotkeys::register_with` used to return `Ok(())` no matter what, so a binding
  already owned by another app was shown in the UI as if it worked. It now
  returns the bindings that failed, with a reason; `update_hotkeys` passes them
  to the frontend, which warns in the Hotkeys tab.
- The action map is no longer locked while calling the OS `register`/
  `unregister` (which blocks and needs the same lock to dispatch), and a
  poisoned mutex is recovered instead of aborting the process under
  `panic = "abort"`.

#### CI
- New `ci.yml` on push/PR: typecheck, frontend build, `cargo fmt --check`,
  `clippy -D warnings` and `cargo test`. Nothing ran outside a tag before.
- `release.yml` now verifies the tag matches all three version manifests
  (`scripts/check-version.mjs` — the updater compares versions, so a mismatch
  breaks update checks), builds the release body from the `CHANGELOG.md` section
  for the version plus a download table, the SmartScreen note and a compare link
  (`scripts/release-notes.mjs`), runs the CI checks before building, and
  publishes a `SHA256SUMS.txt`.
- `release.yml` also forces the release out of draft after building. This is
  what was actually broken: `tauri-action` reuses an existing release for a tag
  and never promotes a pre-existing draft, so v0.1.1 and v0.1.2 stayed drafts —
  GitHub excludes those from `releases/latest`, so `latest.json` 404'd and
  *every* update check failed while the workflow reported success. Found by the
  new logging on its first run; v0.1.2 has been published.
- Added `rustfmt.toml` and normalized the existing formatting.

### Fixes
- **No more window flash when starting with Windows.** The `main` window was
  created with `visible: true` and only hidden later from `setup()`, so an
  auto-start at login painted the window on screen before it vanished. It is now
  created with `visible: false` and revealed by a new `main_window_ready`
  command that the React root calls after its first render — which also removes
  the blank-white frame on a normal launch. "Iniciar minimizado" is decided in
  `setup()` (stored as `StartHidden`) and simply skips the reveal.

### Auto-update
- The repository is public, so the updater talks to GitHub Releases directly
  (`releases/latest/download/latest.json`) — no token or proxy needed.
- The release workflow now **publishes** instead of drafting the release
  (`releaseDraft: false`, `includeUpdaterJson: true`). GitHub excludes drafts
  from `releases/latest`, so a draft made every client's check 404 until it was
  manually published.
- Updates no longer install themselves behind the user's back. A check only
  detects and reports (toast + an update bar in the main window); **Atualizar
  agora** does the download/install/restart. The tray check also brings the main
  window forward on a hit.
- The silent startup check retries (15s/30s) while the network comes up at
  login, instead of failing once and staying quiet until the next launch.

### Docs
- Added `AGENTS.md` pointing AI coding agents at `CLAUDE.md`, with the command
  quick reference and the project ground rules.

## [0.1.2]

### Fixes
- Overlays (mic-mute indicator and device-change banner) appeared inconsistently.
  Each aux window is created hidden, so its WebView2 renderer is frozen and
  resumes asynchronously on `show()`; a state event fired at the frozen renderer
  could be dropped, leaving the window shown but blank (transparent). The overlay
  also emitted its state *before* `show()` with no retry. Both now emit *after*
  show and re-push the payload a few times (~0.7s) so the resuming renderer
  reliably paints.

### Auto-update (Phase 11 follow-up)
- Wired `tauri-plugin-updater`: the release workflow produces signed update
  artifacts + a `latest.json`, the public key lives in `tauri.conf.json`, and the
  endpoint points at the GitHub Releases `latest` download.
- A silent check runs on startup; the tray gains a "Verificar atualizações" item.
  On a newer signed version the app downloads, installs and restarts, notifying
  along the way.
- Bumped to `0.1.1` for the first tagged release.

### Phase 11 — Branding & distribution
- New visual identity: a Fluent squircle icon (speaker + swap arrows, blue→teal
  gradient) generated from `icons/logo.svg` into the full icon set; updated the
  bundle icon list and the web favicon. Removed the placeholder icons.
- Rewrote the README around the now-shipping features, with install (and a
  SmartScreen note), hotkey/CLI usage, and release instructions.
- Added a GitHub Actions release workflow (`.github/workflows/release.yml`):
  pushing a `v*` tag builds the Windows installers and publishes a draft
  release. Updater signing is wired via secrets but stays off until a key and
  `plugins.updater.pubkey` are configured.

### Phase 10 follow-ups
- Device-change banner now fires on manual in-app switches too, not only
  hotkey/flyout switches.
- Optional second tray icon mirroring the current default output device, using
  the icon Windows shows for it in the Sound control panel (extracted from the
  endpoint's icon path; falls back to the app icon). Tooltip shows the device
  name. The mic stays the primary icon. Toggle in Settings → General; on by
  default. Updates on every default-output change (ours, the CLI, or external).

### Phase 10 — Auto-switch on connect & live external-change sync
- Backend now watches audio device arrivals/removals via `IMMNotificationClient`
  (`audio/events.rs`), registered for the process lifetime.
- Optional auto-switch: when an output device connects (e.g. a TV or monitor
  with audio is plugged in), it can grab the system default. Configurable via a
  master toggle plus a rule — "favorites only" (default) or "any device". Off by
  default. Setting the default never loops (the resulting default-changed
  callback only mirrors, never switches), and the add/state-changed double event
  is idempotent (already-default is skipped).
- Bonus regardless of auto-switch: external default-device changes (Windows
  sound panel, the CLI, another app) now refresh the open GUI live, so the
  active badge and tray stay current.
- (Phase 9 — per-app audio profiles — deferred.)

### Phase 8 — CLI parity
- The same binary doubles as a CLI: launched with a subcommand it runs that and
  exits without starting the GUI (audio ops are global COM calls, so it works
  standalone). Attaches to the parent console for output.
- Commands: `list [output|input]`, `switch <id|name>`, `cycle <output|input>`,
  `mute [toggle|on|off]`, `--version`, `--help`. `cycle` reads the same favorites
  the GUI stores.

### Phase 7 — Full settings & autostart
- Reorganized settings into a tabbed dialog: General, Hotkeys, Mute indicator,
  Notifications. Moved language and theme out of the header into General,
  decluttering the toolbar.
- "Start with Windows" (autostart plugin) and "Start minimized to tray": when
  auto-launched with `--autostart` and start-minimized is on, the main window
  stays hidden in the tray.
- Fixed the auxiliary windows' transparent/centered CSS leaking into the global
  bundle and shrinking the main window (a black gutter on the left). The rules
  are now scoped per window via a `data-window` attribute.

### Phase 6 — Device-change notifications
- When the default device changes (hotkey cycle or flyout pick), notify via any
  combination of: an on-screen banner (transient, topmost, fullscreen-safe), a
  native Windows toast, and/or a short sound (bundled wav via `PlaySound`).
- Each channel is individually toggleable, with a configurable banner position
  and a "test notification" button; all persisted.
- Manual switches in the main window don't notify (the `notify` flag is only set
  for hotkey/flyout switches).

### Phase 5 — Tray quick-switch flyout & menu
- Left-clicking the tray icon opens a compact quick-switch flyout listing the
  favorite output/input devices; picking one switches and closes it. It is an
  always-on-top, taskbar-anchored window that stays usable over fullscreen apps
  (the popup SoundSwitch hides behind the taskbar), and dismisses on blur.
- Auto-sizes to its content; positioned above the taskbar via the work area.
- Expanded the right-click tray menu: Open, Settings (opens the main window and
  the settings dialog), Playback devices (Windows sound panel), toggle mute,
  Quit.
- Flyout gained a mute/unmute button; it re-syncs device and mute state each
  time it opens (the webview is suspended while hidden).
- Closing the main window now hides it to the tray instead of quitting, so the
  tray "Open" reliably brings it back.

### Phase 4 follow-ups
- Mute overlay no longer clips its glow at the bottom (centered in a taller
  window) and refreshes immediately when its settings change (config passed
  directly to avoid racing the store write).
- Overlay style option: full (icon + text) or icon-only.

### Phase 4 — Mic mute & status overlay
- Tray icon now reflects the mic mute state (mic-on / mic-off icons) with a
  matching tooltip, plus a "toggle mute" menu item.
- On-screen mute overlay: a transparent, click-through, always-on-top window
  that survives fullscreen apps. Configurable visibility (always / only muted /
  only live / never) and screen position; persisted.
- Header mic button reflecting/toggling mute, and a Settings dialog (replacing
  the hotkeys-only dialog) with hotkeys + mute-indicator sections.
- Central mute state (`mute.rs`) keeps tray, overlay and frontend in sync via
  the `mic-mute-changed` / `overlay-state` events.

### Phase 3 — Global hotkeys
- Global shortcuts (tauri-plugin-global-shortcut) for: cycle output, cycle
  input, toggle mic mute. Defaults: Ctrl+Alt+F11 / F12 / M.
- Cycle walks the persisted favorites in order (wraps around); falls back to all
  active devices when no favorites are set.
- Backend reads the store file directly for favorites/bindings (`config.rs`),
  emits `device-changed` / `mic-mute-changed`; the UI refreshes on those.
- Mic mute core via `IAudioEndpointVolume` (`audio/volume.rs`).
- Hotkeys editor dialog with a key-capture input; bindings persist to the store
  and re-register the shortcuts live.

### Phase 2 — Device list management
- Per-device favorite toggle (star) marking which devices join the cycle list
  used by hotkeys later; persisted to an AppData store (`config.json`).
- "Favorites only" filter switch, also persisted.
- Refactored device rows to separate the switch action from the favorite/badge
  controls; added `lib/config.ts` (store wrapper) and the `useFavorites` hook.

### Phase 1 — Audio core
- Added the isolated `audio/` module (Windows Core Audio over COM):
  - `enumerator.rs` lists active output/input endpoints with friendly names and
    flags the current defaults.
  - `policy.rs` switches the default device for all roles via the undocumented
    `IPolicyConfig` COM interface (declared with the `windows` crate).
- Exposed `list_audio_devices` / `set_default_audio_device` Tauri commands.
- Frontend device list (Fluent UI) with clickable rows, active-device badge,
  per-row switching spinner, refresh, and an error MessageBar.
- Minimal system tray (Show / Quit).
- Pinned the document `color-scheme` (synced to the resolved theme) so WebView2
  stops auto-darkening controls — dropdowns rendered light in dark mode.

### Phase 0 — Scaffold & infra
- Bootstrapped Tauri v2 + React 19 + Vite 6 + TypeScript (pnpm) project.
- Added Fluent UI React v9 with light/dark theme that follows the OS color scheme.
- Added i18n (react-i18next) with pt-BR (default) and en locales.
- Wired the `store` plugin for local config (AppData).
- Minimal backend shell with a `ping` command.
- Project docs: MIT `LICENSE`, `CHANGELOG.md`, `CLAUDE.md`, initial `README.md`.

> Icons are temporary placeholders copied from a sibling project; real branding
> lands in Phase 10.
