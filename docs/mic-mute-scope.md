# Escopo do mudo do microfone

## O que o mudo faz

O mudo age no **endpoint** de captura (`IAudioEndpointVolume::SetMute`), não no
app. Qualquer app que capta daquele microfone fica em silêncio: Teams, Discord,
Zoom, Meet, Slack. É o mesmo mecanismo do antigo Video Conference Mute do
PowerToys, que também usava o mudo global de microfone do Windows.

O app da chamada segue mostrando o microfone aberto, só que enviando silêncio. A
exceção é a reunião do Teams, abaixo.

## Mutar todos os microfones

`micMuteAllDevices` (Configurações → Mudo, desligado por padrão). Sem ele, só o
microfone padrão é mutado, e um app fixado em outro microfone continua captando.

- O novo estado é o inverso do estado do **padrão**, aplicado a todos os
  endpoints de captura ativos (`audio::set_all_mics_mute`). O padrão vai
  primeiro e a falha dele é a do toggle; os demais são best effort.
- Microfone que chega é posto no estado atual, mudo ou não
  (`mute::sync_arrived_mic`, chamado de `events::on_arrival`). O toggle só
  alcança endpoints ativos, e o Windows guarda o mudo por endpoint: um
  microfone desplugado voltaria com o estado de antes, nos dois sentidos.
- O CLI (`mute`) lê a mesma chave direto do arquivo da config.

## Em reunião do Teams, mutar só o Teams

`micMuteCallShortcut` (desligado por padrão). Durante uma reunião, o atalho muta só
o Teams, com o Win+Alt+K do Windows 11, e o Windows fica aberto. Outros apps
continuam ouvindo o microfone. Fora de reunião, nada muda: o mudo é o do Windows, e
o Win+Alt+K não é enviado. O porquê está na
[ADR 0003](decisions/0003-em-reuniao-mutar-so-o-teams.md).

- **Reunião** (`teams.rs`): o `ms-teams.exe` está gravando e o botão de microfone
  dele pode ser lido por UI Automation. Se só um dos sinais some, o app espera 2 s
  antes de dar a reunião por encerrada; trocar de headset derruba a captura por um
  instante.
- **Estado mostrado** (`mute::current`): mudo se o Teams ou o Windows estiver mudo.
  Mutar pelo botão do Teams, pelo CLI ou pelo Windows aparece no app. Com mais de
  uma chamada, o Teams só conta como mudo se todos os botões encontrados estiverem.
- **Envio** (`callmute.rs`): um por vez, com um alvo. Toques durante a espera só
  trocam o alvo. O envio espera Ctrl/Shift/Alt/Win/K serem soltos (até 5 s), porque
  sem isso o Windows veria outro atalho, e confere o resultado no botão.
- **Na dúvida, mudo:** se o Teams não acompanhar um pedido de mudo em 1,5 s, ou as
  teclas não forem soltas, o app muta no Windows e registra no log. É o que acontece
  também quando uma janela elevada em primeiro plano descarta a entrada (UIPI). Esse
  mudo cobre o microfone que o Teams estiver usando, mesmo que não seja o padrão, e
  ao abrir só volta o que o app mutou.
- **Entrar já mudo no Windows:** o mudo passa para o Teams, e o Windows só reabre
  depois que o botão confirmar. O Teams abre o microfone do Windows ao iniciar a
  chamada com o microfone dele aberto (medido: 0,05 s depois do início). O app
  desfaz isso até a reunião ser detectada, no máximo 3 vezes por gravação.
- **Sair da reunião:** quem sai mudo continua mudo, agora no Windows.
- **Indicador só em reunião:** o modo `inMeeting` usa a mesma detecção e funciona
  também com a opção desligada. Nesse caso o atalho controla só o Windows, e não faz
  nada se quem está mudo é o Teams: um segundo mudo só confundiria.

### Limites

- O estado vem do texto do botão, que diz a **próxima** ação: "Ativar mudo" é
  microfone aberto. Só português e inglês são entendidos. Em outro idioma, ou se o
  Teams mudar o botão, o app muta no Windows e deixa uma nota no log.
- Com duas chamadas ao mesmo tempo, o Windows recusa o Win+Alt+K ("Várias chamadas
  estão usando seu microfone"). Mutar cai no mudo do Windows; para abrir, é preciso
  usar o botão do Teams.
- Só o Teams para desktop. No navegador, vale o mudo do Windows.

### Medido em 22/12/2026 (Teams 26334, Windows 11 build 26300)

| Situação | Botão |
|---|---|
| Todas as janelas do Teams minimizadas | legível, acompanhou o atalho e 4 mudanças seguidas |
| Janela compacta aberta | legível, 3 mudanças |
| Outra janela em primeiro plano | legível, 2 mudanças |
| 84 s mudo | captura do Teams ativa o tempo todo |
| Teams em inglês | "Mute mic" e "Unmute mic", entendidos |
| Entrar com o Windows mudo e o Teams aberto | o Windows voltou a mudo em 0,12 s; o Teams ficou mudo |

## Mutar ao bloquear o PC

`micMuteOnLock` (desligado por padrão). O `power.rs` recebe o bloqueio da sessão e
chama `mute::mute_on_lock`. Desbloquear não abre o microfone: ele nunca abre sozinho,
e a bandeja mostra que está mudo.

- **Sempre no Windows, mesmo em reunião do Teams.** Com a sessão bloqueada, o
  Win+Alt+K não chega ao Teams. O mudo cobre o escopo de sempre mais o microfone que
  o Teams estiver usando, e o próximo toque no atalho abre os dois lados.
- **Vale enquanto o PC estiver bloqueado** (`mute::is_held`), não só no instante do
  bloqueio. Um microfone que vira padrão nesse tempo é mutado e volta a abrir junto com
  o próximo desmute. Termina ao desbloquear ou com um toque da pessoa, por exemplo pelo
  controle.
- **Toque ainda sendo aplicado no Teams** é cancelado (`callmute::cancel`). Redirecionar
  para mudo não bastava: com um desbloqueio rápido, o app passaria o mudo para o Teams
  e reabriria o Windows.
- **Reunião que some e volta:** o app não toma o mudo do bloqueio por um dos seus
  (`may_return` em `teams.rs`) e não o desfaz.
- **Limite:** sem "Mutar todos os microfones", só o padrão e o do Teams são mutados.

## Som ao mutar e desmutar

`micMuteSound` (desligado por padrão). Toca quando o estado **mostrado** muda
(`mute::update_mic`), não quando o atalho é apertado: em reunião, o som sai só depois
que o Teams confirma, e vale também para o botão do Teams. Só *ler* o estado não toca
nada (`mute::learn_windows`): iniciar o app, voltar da suspensão, trocar de microfone
ou mutar pelo Windows. Entrar em uma reunião e sair dela também não.

## Alternativas descartadas

- **Mudo por app** (`IAudioSessionManager2`, `ISimpleAudioVolume::SetMute` nas
  sessões de captura): é a Fase 9. Precisa de um spike antes, para confirmar
  que apps WebRTC (Discord, Chrome/Meet) respeitam o mudo de sessão de captura.
- **Câmera:** fora do escopo do app.
