# Devil May Cry 4 Refrain — Nintendo Switch Port 1.0.0

Port por **JJ(João)**, desenvolvedor principal **JJ(João)**.
Runtime baseado no **touchHLE**. Consulte LICENSE.md, PORT_NOTICE.md e
THIRD_PARTY_NOTICES.md; fontes correspondentes do NRO e do forwarder estão no
arquivo DMC4_Refrain_1.0.0_Source.zip.

## Instalação e preservação

1. Preserve uma cópia de qualquer instalação anterior e dos saves.
2. Extraia o ZIP de instalação e copie o conteúdo da pasta SD Card para a raiz do cartão. O pacote inclui o NSP funcional na raiz do ZIP. Copie Devil_May_Cry_4_Refrain.nro para
   `sdmc:/switch/dmc4-refrain/Devil_May_Cry_4_Refrain.nro`, junto do seu próprio
   `game.ipa` de DMC4 Refrain 1.05.01. Não renomeie o NRO: o forwarder usa esse caminho.
3. Instale manualmente o NSP 1.0.0 com Title ID `0522F0E08930C000`.
   O nome `[v0][Base]` é intencional: DisplayVersion é 1.0.0, content version é 0.
4. Não substitua saves, configurações, Atmosphère ou ajustes globais do Sphaira.
   A estratégia existente de ocultar a entrada individual no Sphaira é preservada.
5. Execute pelo HOME, com o seletor de usuário existente, ou pelo NRO em modo
   Application/title override. O lançamento direto conserva o perfil padrão.

O IPA, assets Capcom, chaves, saves e logs particulares não acompanham esta versão.
O arquivo de log continua sendo `sdmc:/switch/dmc4-refrain/logs/latest.log`.
Não há migração de schema ou alteração no caminho dos saves por usuário.

## Controles

| Durante gameplay | Função original |
|---|---|
| B | Pulo — CPad slot24/key 0x4 |
| Y | Arma — slot23/key 0x8 |
| X | Espada — slot21/key 0x10000 |
| A | Quarta ação original — slot25/key 0x2, StyleAttackNero/StyleAttackDante |
| L ou R | Controle especial do HUD — slot26/key 0x80000 |
| ZL | Arma, alias funcional preservado |
| ZR | Pulo, alias funcional preservado |
| PLUS | Pause/opções nos contextos já existentes |

L e R são aliases de **um mesmo controle original**, agregados. L+R simultâneos
não geram duas pressões. Para Nero, o jogo recebe pressão, manutenção e soltura
do controle do acelerador; mantém as restrições e o timing originais. Para Dante,
uma nova pressão alterna o estilo pelo ciclo original; segurar não repete o ciclo.
R e L não são aliases de espada e arma.

Em interfaces: A clica na posição do cursor, B segue Voltar/Cancelar e D-pad ou
analógico esquerdo movem o cursor. Diálogos e tutoriais conservam suas regras.
O touchscreen continua funcionando. Os botões e joystick mobile do combate
permanecem ocultos. Em gameplay com controle, o ícone de pause, a placa e o
composite inteiro são suprimidos e seu toque fica bloqueado; PLUS permanece.
O fallback original de toque sem controle continua disponível.

## Checklist de validação física — Nero e Dante

A versão 1.0.0 foi testada e validada pelo desenvolvedor JJ(João) em um Nintendo Switch real em 02/12/2026. O jogo está funcional e o NSP fornecido também foi confirmado funcional. Os itens abaixo são um roteiro de regressão para instalações e alterações futuras, não pendências desta versão.

1. Confira 1.0.0 no log e nas informações do NSP; abra pelo HOME e pelo NRO.
2. Carregue um save existente; teste usuário selecionado e perfil direto.
3. Teste movimento junto de B, Y, X e A, separadamente e em combinações.
4. Com Nero, teste L, R, pressão curta, manutenção, soltura, espada+acelerador
   e L+R. Compare com o controle original de toque quando disponível.
5. Com Dante, teste L e R: um ciclo por nova pressão; L+R deve ser um evento.
6. Confira ZL=arma, ZR=pulo e PLUS=pause. Verifique ausência completa do ícone
   de pause e de alvo invisível, também após pause/resume e mudança de cena.
7. Desconecte/reconecte o controle enquanto segura L/R; confira ausência de
   ação presa. Abra diálogo/tutorial/pause com botão segurado e depois solte.
8. Teste menus, opções, tutorial, diálogos, resultados, áudio e saves existentes.

### Tela de morte / Game Over

1. Morra normalmente durante uma missão.
2. Confirme que o cursor aparece quando as opções forem exibidas.
3. Teste movimento com D-pad.
4. Teste movimento com analógico esquerdo.
5. Posicione o cursor sobre Continue e pressione A.
6. Confirme que Continue funciona, respeitando a seleção/confirmação original.
7. Morra novamente.
8. Posicione o cursor sobre outras opções e confira que A clica onde ele está.
9. Teste B: ele toca a região original ativa de Desistir/Voltar. A primeira
   pressão seleciona Desistir; uma nova pressão confirma, como no jogo original.
   Nenhuma confirmação é pulada por alteração direta do estado.
10. Confirme que o touchscreen ainda funciona normalmente.
11. Após Continue, confirme que A não dispara automaticamente ação de gameplay;
    confira também que B consumido não vaza como Pulo.
12. Confirme que o cursor desaparece em loading e ao retornar ao gameplay,
    e que segurar A/B não repete cliques nem atravessa páginas.

Não foi acrescentada função ao PLUS na tela de morte. A não é atalho para Continue.

## Licenças e limites

O modelo de licenças, as fontes correspondentes e as atribuições acompanham o projeto. O ícone permanece byte a byte igual por decisão anterior
do usuário; a situação de direitos registrada continua em PORT_NOTICE.md.
Nenhuma autorização ou afiliação Capcom é inferida.

Nenhuma operação intencional de escrita foi realizada contra o armazenamento
MTP do Nintendo Switch nesta etapa de empacotamento. O desenvolvedor realizou a validação física da versão distribuída.

## Seletor de cadência e checklist físico

A cada lançamento, Gameplay Speed apresenta 13 Hz — Original
(padrão) e 26 Hz — Fast. D-pad/analógico esquerdo movem o cursor amarelo e A
clica na escolha sob ele. Não há timeout nem preferência persistente.
B, PLUS, MINUS e shoulders não recebem ações nesta tela. Solte os botões e
centralize os analógicos após escolher; a execução guest começa só depois
dessa liberação. O seletor não aceita touch; as interfaces originais continuam
aceitando o touchscreen normalmente.

13 Hz mantém o CBZ original da missão e o período original de cerca de 76 ms.
26 Hz usa somente a alteração já existente para cerca de 38 ms. Não alteram
relógio guest, áudio, FPS de renderização ou timers de menus e outras rotinas.

B não faz nada exclusivamente no menu raiz do título; nos submenus mantém
Voltar/Cancelar e no gameplay continua sendo Pulo. No prompt inicial de
autosave Yes/No, o cursor usa as opções realmente ativas: A clica onde estiver
(Yes ou No), B mantém No/Back semântico e o toque físico continua funcionando.

1. Lance, confirme cursor e escolha 13 Hz; alcance gameplay e compare a velocidade.
2. Reinicie: o seletor deve reaparecer, novamente com 13 Hz como padrão; escolha 26 Hz.
3. No menu raiz pressione B: o jogo deve permanecer aberto. Entre em submenu e teste B.
4. Reproduza Yes/No: teste cursor, D-pad, analógico, A sobre cada opção, B e touchscreen.
5. Confirme que A/B segurados não clicam na tela seguinte nem vazam para gameplay.
6. Teste B/Y/X/A, L/R, ZL/ZR, pause, cursor de morte, saves e uma missão completa.

A validação física desta versão foi confirmada pelo desenvolvedor. Para mudanças futuras, registre o teste no console separadamente dos testes host.
