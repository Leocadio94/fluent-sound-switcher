# Linguagem visual das janelas pequenas

Vale para o volume na tela, o indicador de mudo e o banner de troca de
dispositivo. O que o app tinha parecia Fluent, mas genérico; a referência agora
é o que o Windows 11 desenha.

## Superfície

- **Fundo opaco** (`colorNeutralBackground1`), borda de 1 px
  (`colorNeutralStroke2`), canto de 8 px (`borderRadiusXLarge`). É o flyout do
  Windows 11.
- **Sem `backdrop-filter`.** A janela é transparente, então não há nada atrás do
  card para desfocar, e um fundo translúcido só ficava turvo sobre um jogo.
- **Acrylic de verdade ficou de fora por enquanto.** O Acrylic do DWM preenche o
  retângulo da janela inteira e não segue o `border-radius` do CSS. Para ter
  cantos arredondados a janela teria de ter exatamente o tamanho do card, com o
  arredondamento do próprio DWM, e isso se ajusta olhando no aparelho.
- Duas exceções, ambas em `janela-material.md`: a janela principal (Mica ou
  Acrílico) e, como opção experimental, a troca rápida e o menu da bandeja, onde
  a janela vira o card e o sistema desenha canto e sombra.

## Tipografia

Segoe UI Variable Text, a fonte do resto do shell (`theme/windowsFont.ts`). O
Fluent web pede a Segoe UI estática, que é a do Windows 10, com o `Segoe UI`
como reserva em sistemas antigos.

O banner usa a hierarquia de uma notificação do Windows: nome do aparelho em
14 px semibold e, embaixo, a legenda em 12 px, em frase normal. O rótulo em
caixa alta de 10 px foi removido.

## Cor de destaque

O Fluent web tira os tons da rampa da marca por posição, sem olhar o contraste. Com um
destaque escuro, o preenchimento no tema escuro ficava em 3:1 e o texto não passava.
`theme/readableAccent.ts` troca esses tokens pelo mapa do WinUI:

| | Preenchimento e pílula (mínimo 3:1) | Texto, link e ícone (mínimo 4,5:1) |
|---|---|---|
| Escuro | Light 2, depois Light 3 e branco | Light 3, depois branco |
| Claro | Dark 1, depois Dark 2, Dark 3 e preto | Dark 2, depois Dark 3 e preto |

- O contraste vale sobre as duas superfícies onde a cor aparece: a neutra e o fundo do
  aparelho em uso (`colorBrandBackground2`).
- O texto sobre o botão é preto no escuro e branco no claro, como no WinUI. O botão usa
  o primeiro tom da coluna de preenchimento que dá 4,5:1 com esse texto.
- Hover e pressionado se afastam do fundo. O WinUI faz o contrário (opacidade de 90% e
  80%), mas isso deixava o texto branco do botão pressionado em 3,9:1.
- Sem a cor do Windows, vale a paleta azul do Fluent, sem nada disso.

## Volume na tela

O preenchimento é `colorCompoundBrandBackground`, como no `Slider` do Fluent. O trilho é
`railFill` (`theme/acrylicTint.ts`), aqui e nos sliders da lista: o do Fluent
(`colorNeutralStrokeAccessible`) fica quase igual ao preenchimento (1,01:1 com um destaque
cinza no escuro), e sem o polegar do slider não dava para ler o nível. Mudo atenua a barra inteira em
vez de trocar a cor, porque qualquer cinza fixo fica perto do trilho em um dos
dois temas.

O card ocupa a janela de 260 px (`VOLUME_WIDTH` em `overlay.rs`) menos 24 px de
folga para a sombra. O trilho é um filho flex sem conteúdo: num pill que se
ajusta ao conteúdo ele ficava com largura zero e a barra nunca aparecia.

## Banner

Cada banner remonta o card (`key` = `id` do payload) para repetir a animação de
entrada. O `id` é a geração do backend: as reemissões de segurança de 80, 200 e
400 ms do mesmo banner carregam o mesmo `id` e não reiniciam a animação.

## Animação de saída

`show()` e `hide()` são instantâneos, então a saída precisa rodar antes do
`hide()`. O backend emite `banner-leave`, `overlay-leave` ou `flyout-leave`,
espera `EXIT_MS` (160 ms, um pouco mais que `durationFast`) e só então esconde
(`auxwin::hide_animated`).

Cada janela tem um contador de geração, e o `hide` só acontece se ele não mudou
durante a espera: um show novo (ou um clique no ícone do tray logo depois do
blur) cancela a saída em andamento. O mesmo contador já barra as reemissões de
segurança, e por isso elas nunca desfazem uma saída.

No frontend, `theme/motion.ts` liga o evento de saída ao de show. `leaving` vira
`true` na saída e `false` no próximo show; a troca de `animationName` reinicia a
animação, então a entrada repete a cada abertura sem remontar nada. A webview
fica suspensa enquanto a janela está escondida, por isso o reset vem do evento
de show e não de um timer. `prefers-reduced-motion` reduz a duração a 1 ms.

O overlay não manda o estado de "oculto" pelo `overlay-state`: isso cancelaria a
saída na hora.
