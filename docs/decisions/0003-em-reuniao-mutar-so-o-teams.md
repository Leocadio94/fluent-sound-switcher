# 0003: em reunião do Teams, mutar só o Teams

- **Data:** 2026-12-22
- **Status:** aceita

## Contexto

Com `micMuteCallShortcut` ligado, o atalho muta o microfone no Windows e também
envia Win+Alt+K, que muta o Teams. São dois mudos, e eles divergem:

- mutar pelo botão do Teams não muda o Windows, e o próximo toque inverte os dois;
- `callmute.rs` desiste do Win+Alt+K se as teclas ficam presas por mais de 600 ms,
  mas o Windows já foi mutado;
- cada toque rápido espera em paralelo e todos saem juntos quando as teclas soltam.

O objetivo é que o indicador nunca diga uma coisa e a reunião outra.

### Medido em uma reunião real (Teams 26334, Windows 11 build 26300)

| Sinal | Resultado |
|---|---|
| Sessão de captura do `ms-teams.exe` | ativa na reunião, inclusive mudo (até 4 s medidos); inativa 23 ms depois do fim da chamada |
| Botão `microphone-button` da janela do Teams (UI Automation) | muda em ~0,1 s; leitura < 1 ms, primeira busca ~265 ms |
| Log local do Teams | tem tudo, mas chega ao disco em blocos, com até 35 s de atraso |
| `ConsentStore` do microfone no registro | não registrou a reunião |
| Win+Alt+K | o Teams obedeceu a todos os pedidos recebidos do Windows |

## Decisão

Com a opção ligada e uma reunião em curso, **o atalho muta só o Teams**. Fora de
reunião, muta só o Windows e não envia mais o Win+Alt+K.

**Em reunião** quer dizer as duas coisas: o Teams tem uma sessão de captura ativa e
o botão de microfone dele pode ser lido. Só a sessão não basta: gravar um recado de
voz também abre o microfone, e ali o Win+Alt+K não mutaria nada.

**Estado mostrado** (bandeja, indicador, flyout, janela): mudo se o Teams **ou** o
Windows estiver mudo. Mutar pelo botão do Teams aparece no app.

**Alternar** parte desse estado e define um alvo:

- **mutar:** envia Win+Alt+K. Se o botão não confirmar em 1,5 s, muta no Windows e
  registra no log. Na dúvida, o microfone fica mudo;
- **abrir:** abre o Windows, se estiver mudo, e envia Win+Alt+K, se o Teams estiver
  mudo.

**Entrar já mudo no Windows:** passa o mudo para o Teams e só reabre o Windows
depois que o botão confirmar.

**Fim da reunião:** quem sai mudo continua mudo: o app muta no Windows. Quem sai
aberto continua aberto. (A primeira versão reabria o microfone; o teste em reunião
mostrou que isso surpreende.)

**Envio do Win+Alt+K:** um por vez. Toques durante a espera só trocam o alvo e, ao
soltar as teclas, sai no máximo um envio, se o Teams ainda estiver diferente do
alvo. A espera passa de 600 ms para 5 s; se estourar mutando, muta no Windows.

**Opção:** a mesma chave `micMuteCallShortcut`, ainda desligada por padrão, com novo
texto: "Em reunião do Teams, mutar só o Teams". Quem já ligou continua com ela.

## Onde mexe

- `teams.rs` (novo): thread que só trabalha com a opção ligada. Procura a reunião a
  cada 1 s e lê o botão a cada 150 ms durante ela.
- `callmute.rs`: vira a fila de envio com alvo.
- `mute.rs`: estado do Windows e do Teams separados. `sync_arrived_mic` tem de usar o
  do Windows, senão um microfone plugado na reunião herda o mudo do Teams.
- `MuteTab.tsx` e os dois locales; `mic-mute-scope.md`, `CLAUDE.md`, READMEs e
  `CHANGELOG.md`.
- Testes: leitura do texto do botão, escolha do alvo e junção de toques, sem COM.

O CLI continua mutando só o Windows; o app aberto mostra o resultado na reunião.

## Consequências

- Em reunião, Discord e outros apps continuam ouvindo o microfone.
- O estado do botão vem do **texto** ("Ativar/Desativar mudo do microfone"). A
  primeira versão entende português e inglês; em outro idioma, ou se uma atualização
  mudar o botão, o app volta a mutar o Windows. O texto em inglês precisa ser
  conferido no Teams.
- Só o Teams de desktop. Teams no navegador segue com o mudo do Windows.

## A conferir na primeira versão

- Teams minimizado e janela compacta da reunião: o botão continua legível? Se não, o
  atalho cairia no mudo do Windows, e esta decisão precisa ser revista.
- Mudo longo, de alguns minutos: a sessão de captura continua ativa?
- Tela de entrada da reunião, espera e duas chamadas ao mesmo tempo.
- Entrar com o Windows já mudo.

## Alternativas descartadas

- **Mutar os dois e conferir antes de enviar:** cobre os outros apps, mas mantém dois
  estados para sincronizar, que é a origem do problema.
- **API local do Teams (`localhost:8124`):** daria reunião e mudo prontos, mas a
  Microsoft anunciou o fim para 30/06/2026
  (https://mc.merill.net/message/MC1266901).
- **Ler o log do Teams:** o atraso impede um indicador ao vivo.
