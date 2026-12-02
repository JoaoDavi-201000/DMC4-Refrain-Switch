# Devil May Cry 4 Refrain — Nintendo Switch Port 1.0.0

**Desenvolvedor:** JJ(João)

Manual de arquitetura, reconstrução e manutenção. Este port homebrew AArch64 executa o IPA iOS ARMv7 através do touchHLE/Dynarmic; não contém o código original da Capcom. A versão 1.0.0 foi testada e validada pelo desenvolvedor JJ(João) em hardware Nintendo Switch real em 02/12/2026, com jogo e NSP funcionais. Consulte RELEASE_BUILD.json para a identidade, hashes e origem da confirmação. Os procedimentos de teste deste manual destinam-se à reconstrução e à regressão após alterações futuras.

## Navegação

- [Arquitetura](#arquitetura)
- [Dependências](#dependencias)
- [Reconstrução](#reconstrucao)
- [Validação](#validacao)
- [Instalação e manutenção](#manutencao)
- [Licenças](#licencas)


<a id="arquitetura"></a>
## Arquitetura e sequência de execução

```mermaid
flowchart TD
 H[HOME: NSP forwarder ou Sphaira title override] --> N[NRO AArch64: libnx + inicialização nativa]
 N --> L[ABI filesystem / latest.log / gate de memória / conta]
 L --> I[IPA externo: bundle iOS + assets + Mach-O ARM]
 I --> R[RomFS: fontes e dylibs touchHLE]
 R --> W[SDL + GLES + seletor host 13/26]
 W --> E[Environment: memória guest / Mach-O / ObjC / dyld]
 E --> J[Dynarmic: A32 guest para código host AArch64]
 J --> F[APIs HLE: Foundation / UIKit / CoreAnimation / libc]
 F --> G[Composição GLES e áudio OpenAL Soft]
 P[libnx pad + touchscreen] --> U[Mapeador / dono UI / VirtualCursor / CPad]
 U --> F
 F --> S[Filesystem guest e sandbox por usuário na SD]
```

### 4.1 Inicialização nativa e runtime Rust

Fluxo: loader → entrada libnx → `src/switch_early_log.c` → `src/bin.rs::run_switch` → `log::verify_switch_fs_abi` → logger durável → `touchHLE_switch_environment` → `saves100::initialize` → diretórios → `game.ipa` → CSRNG/RomFS → `touchHLE::main`.

Comportamento: logging começa antes de enumeração Rust; layouts SDK/Rust são comparados. Application/title override e recursos de memória/JIT são verificados. “Applet” do Album não é equivalente a Application. A criação de diretórios/logs comprova filesystem, mas não boot do Mach-O ou primeiro frame. O erro de input ausente é uma interrupção controlada, não prova de falha gráfica/JIT.

Como modificar: intervenções de startup devem ficar no gate identificado pelo último milestone persistido; mantenha logger de bootstrap e retorno/cleanup em todas as saídas. Risco: ABI de `stat/dirent`, dois writers simultâneos, retorno ao loader e panic/exit confundidos. Testes: ABI filesystem/thread/TLS, logger, handoff e saída normal.

### 4.2 IPA, bundle, filesystem e Mach-O

Fluxo: `src/lib.rs::main` → `Bundle`/ZIP e Info.plist → filesystem guest → `Environment::new` → loader Mach-O → linker `src/dyld.rs` → runtime ObjC. Um IPA contém `Payload/<bundle>.app/`, plist, executável e assets. O port usa esses bytes em tempo de execução; não extrai esse payload no source ZIP. Os dylibs guest de apoio já preservados no ZIP completam APIs que o original espera.

Como modificar: aceite novos IPAs somente após refazer identidade, instruções e layouts; não generalize offsets. Risco: fat slice incorreta, criptid diferente de zero, relocação e branch Thumb mal copiados. O loader manipula endereços guest; um PC host de Atmosphère deve ser simbolicado com o ELF AArch64 correto, não com endereços estáticos iOS.

### 4.3 Ambiente, APIs iOS e Objective-C

Fluxo: `src/environment.rs::Environment::new` cria serviços, window, memória e executável; inicializa `src/objc/`, `src/dyld.rs` e `src/frameworks/`; guest chama exports de `abi` e implementações HLE. Foundation fornece coleções, strings, objetos, arquivos e partes da persistência. UIKit despacha eventos e views; CoreAnimation/EAGLView fornecem a apresentação; `src/libc/` fornece funções guest. Esses módulos são necessários mesmo para uma alteração apenas de controles.

Como modificar: preserve convenções de chamada guest, ownership ObjC, retain/release e semântica de erros. Risco: vazamento de objetos ou free prematuro, arquivo aberto com acessos incompatíveis e SQLite afetado por uma alteração Foundation aparentemente pequena. Execute regressão completa, não apenas a UI modificada.

### 4.4 Memória guest e JIT

Fluxo: `src/mem.rs`/`src/mem/` → bridge nativo `src/cpu/dynarmic_wrapper/lib.cpp` → reserva virtual e commits de páginas → Dynarmic A32 → código host publicado via backend Switch/Oaknut. A reserva guest é de 4 GiB de **endereço virtual**, não 4 GiB de RAM física previamente alocada. Páginas de 4 KiB são backing/commit sob demanda.

O modo loader-override usa backing de páginas alocadas no heap já pertencente ao loader, `svcMapProcessCodeMemory` e AliasCodeData RW. Não redimensiona arbitrariamente o heap do loader. O backend independente de recurso físico foi preservado. Os dados/code guest ARM não são instruções executáveis AArch64: as páginas guest RW e a publicação do JIT host são responsabilidades distintas.

Dynarmic e Oaknut contêm alterações Switch em `vendor/dynarmic/src/dynarmic/backend/arm64/address_space.*`, `emit_arm64_a32.cpp` e `externals/oaknut/include/oaknut/code_block.hpp`. A leitura LDAR do halt flag de 32 bits usa registrador W, não X; não restabelecer a leitura de 64 bits. Publicação/aliases/code cache e invalidação após patches precisam permanecer coerentes. Sparse JIT está OFF; hooks de compile/changeframe permanecem ON. “Sparse guest pages” não significa que o feature gate de sparse JIT esteja ON.

Como modificar: somente com fixtures de page map/unmap, falhas de resource/commit, callbacks A32, coerência de código e execuções JIT repetidas. Risco: alias publicado tarde, uso após unmap, leitura além do halt flag, double free ou mistura de resource backends. Não “otimizar” isso para implementar uma troca de botão.

### 4.5 ABI Rust/C/C++, libc e TLS

O runtime usa Rust com newlib no target Horizon personalizado; links incluem C (`switch_early_log`, `switch_input`, `switch_account100`) e wrappers C++ de Dynarmic/OpenAL/imagens. `vendor/switch-libc` é libc 0.2.189 modificada para os tamanhos reais do SDK. A correção deve atingir aplicação **e todas as dependências transitivas de std**, não apenas `[patch.crates-io]` do runtime. `scripts/patch-switch-std-libc.py` atua em uma cópia possuída do sysroot; os overrides de std estão em `scripts/rust-std-overrides/`.

LLVM TLS nativo está desativado (`-Z has-thread-local=false`), utilizando backend de chaves pthread/newlib e `vendor/switch-corosensei`. O decoder stb usa `STBI_NO_THREAD_LOCALS` no Switch, serialização de decode e cópia limitada do motivo de falha; host conserva TLS original. Como modificar: regenere as provas de layout e audite o ELF inteiro. Risco: libc duplicada com ABI divergente, TLS oculto em static archive e símbolos de host em target Switch.

### 4.6 Gráficos, áudio e recursos

Fluxo gráfico: guest UIKit/CoreAnimation/EAGLView → wrappers em `src/frameworks/opengles/` e `src/gles/` → `src/gles/present.rs::present_frame` → SDL/GLES/Mesa/nouveau → framebuffer Switch. Verifique os caminhos efetivos no inventário; não assumir Vulkan ou renderer novo. O viewport guest/pointer é 480×320; rotação/letterbox e transformações UIKit são preservados.

Fluxo de áudio: APIs guest/frameworks → `src/audio/` e `src/audio/openal_soft_wrapper` → OpenAL Soft 1.21.1 modificado → backend SDL → saída Switch. Symphonia faz decodificação com o conjunto de codecs do Cargo.lock. Selecionar 13 Hz não altera velocidade do áudio.

Como modificar: restrinja mudanças ao compositor/cursor necessário e teste estado GLES após handoff; o seletor usa uma textura 1440×960 com coordenadas lógicas 480×320 e deve apagar sua textura e restaurar cor/blend. Risco: textura vazada, framebuffer ou blend herdado no guest, alteração de timing de áudio, fontes/dylibs ausentes no RomFS. Ícone e fontes do seletor são os já existentes. A textura estática é rasterizada no build por build-support/cadence-texture.rs e compactada em RLE sem perdas; no console só há descompactação e upload GLES.

### 4.7 Controles, pointer e interface

Fluxo: `src/switch_input.c`/SDL → `src/window.rs` Snapshot → `src/frameworks/uikit/dmc4_input.rs::handle` → guard de B raiz → classificação por estado/owner/bindings → `pointer010r2.rs` ou `src/dmc4_input.rs::Mapper` → `ui_touch.rs`/CPad original.

O pointer tem modos Gameplay, Ui, Modal, TouchFallback e Transient. `State::sample` controla bordas, buttons bloqueados até release e finalização de toque ao mudar epoch/owner. `screen_point` transforma coordenadas e usa `pointInside`/`hitTest`; não confunda hit retângulo CPad com o receiver real UIKit. O cursor se torna visível depois de 120 ms de elegibilidade estável; fade/transição não devem reiniciar indefinidamente um epoch que já é acionável.

Gameplay: B=Jump (slot24/key4), Y=Gun (slot23/key8), X=Sword (slot21/key10000), A=quarta ação original (slot25/key2); ZL=Gun, ZR=Jump. L ou R agregam um controle original slot26/key80000: Nero mantém hold/release da ação original e Dante seu ciclo original. Não injetar duas ações por apertar L+R juntos. PLUS conserva pause/skip por contexto; não é nova função de Game Over. Durante Ui/Modal, funções de combate são suspensas e direções movem pointer.

Como modificar: faça um único mapeamento coerente no Mapper e no bridge físico, com target_key/live_layout e consumo de borda. Risco: alterar só a fixture, hard-code de posição, A virar atalho Yes/Continue, B vazar como pulo, touche sintético preso ou touchscreen desaparecer.

### 4.8 Cadência de missão e os três estados críticos

`src/cadence200.rs::Selector` inicia sem escolha, cursor (60,142) sobre 13 Hz; compartilha a função de movimento do pointer existente. `window::choose_cadence200` desenha o host selector antes da memória/execução guest, aceita A sobre uma linha, ignora outros botões e espera todos os botões/sticks neutros. A arquitetura final não implementa escolha por touch nessa tela host; touch foi opcional no pedido. Tela touch guest permanece disponível. Não há duas setas persistentes ou preferência salva.

`dmc4_bridge::install_with_flags` verifica a identidade e 24 bytes em endereço guest estático `0x446a8`. Para 13, mantém `33 b1` (CBZ r3) em `0x446aa`, ramo original ≈76 ms. Para 26, aplica o patch existente `06 e0` (B para `0x446ba`), ≈38 ms, e invalida cache. Não muda device flag global, clock multiplier 1.0, áudio, menu ~18 Hz, pedidos 28/50 Hz ou rendering.

Raiz do título: `root_title200` requer bridge válido e state7/scene4. `root_b200` remove B até release, inclusive se a tela mudar. Não synthesize touch nem exit. State7/scene5 e outros submenus preservam B.

Autosave: `pointer010r2::autosave200` reconhece state1/scene20, CPad vivo/token atual, slot0/key80000 Yes e slot1/key100000 No; readiness requer App+1378=0, fade+2210=0, seleção+1d4<2 e owner UIKit válido. O epoch conserva owner/scene/bindings/rotação e exclui contadores de progresso irrelevantes. Exceção do filtro visual resolve alias da key Yes com Back genérico apenas nos slots exatos. A é clique real no ponto; B usa o comando No e semântica já existentes; transição encerra toque e bloqueia A/B até release.

Game Over: `gameover150` reconhece state23/scene11, Continue slot1/key1 e Give Up slot2/key2, flags originais de readiness e fade. Cursor Ui/Modal; A no ponto atual; B passa pelo toque/rota semântica do controle Give Up vivo, com seleção e confirmação originais. Não pula confirmação nem fixa coordenadas. Mission Cleared e diálogos têm suas próprias guards/epochs; não reclassificá-los como combate porque um CPad ainda existe.

### 4.9 Save, conta e log único

`switch_account100.c` recupera conta pré-selecionada; `saves100::initialize` determina profile. `saves100::path` usa `default/<bundle>` para NRO direto ou `users/<32hex>/<bundle>` para conta. O backing real é obtido de `src/paths.rs`/filesystem; confirme a seção de instalação. A migração de legacy é bounded (1.024 arquivos, 64 MiB, profundidade8), rejeita symlinks e não sobrescreve save divergente. Writer é fechado antes de `stat` e verificação, pois Horizon não permite certos handles simultâneos.

Logger: um `latest.log` por execução; bootstrap nativo e Rust fazem handoff, preservando milestones fatais/watchdog. A rotina normal de saída usa o SDK, notification do applet e `__libnx_exit`; panic mantém emergência svcExitProcess. Como modificar: preserve exclusividade e fechamento dos handles; risco de corrupção de save, disputa de migração ou apagar evidência antes de copiá-la.

### 4.10 Forwarder separado

`forwarder-nsp/source/main.c` e `trampoline.s` são derivados Sphaira/nx-hbloader. `build-loader.sh` produz ELF/NSO/NPDM/NACP; `build_nsp.py` gera o pacote; `verify_nsp.py` confere PFS/NCA/hashs/NSO/NPDM/metadados. O pacote chama a NRO pelo caminho canônico e transporta o contexto de conta. Não contém IPA, assets, saves ou NRO. Para uma mudança NRO compatível no mesmo caminho/Title ID, geralmente basta substituir a NRO; só reconstruir NSP se seus metadados/loader realmente mudarem.


<a id="dependencias"></a>
## Matriz exata de ferramentas e dependências

### 6.1 Ferramentas de host e distinção de finalidade

| Ferramenta | Versão/evidência | Aquisição, verificação e função |
|---|---|---|
| Windows | Host x86_64 com WSL2; revisão histórica exata não registrada | `Get-CimInstance Win32_OperatingSystem`; WSL2 e virtualização são necessários neste roteiro, não no console. |
| Ubuntu | 26.04 LTS x86_64, referência de ambiente | Distribuição nova via Microsoft/Canonical; imagem/hash exatos históricos não preservados. Registrar imagem e hash antes de adotá-la. |
| Python Linux | 3.14.4 observado; `tomllib` torna 3.11+ mínimo funcional de alguns scripts | Versão igual recomendada; `python3 --version`. Python Windows 3.14 também suporta inspeção de ZIP e hashes. Não há dependência de pacote Python para CRC/hash básico. |
| CMake | 4.2.3 observado; histórico core CMake4.2 | `cmake --version`; receitas passam `CMAKE_POLICY_VERSION_MINIMUM=3.5` por compatibilidade de projetos antigos. Não atualizar silenciosamente. |
| Ninja | 1.13.2 observado | `ninja --version`; útil Mesa/receitas, não substituir Make no SDL sem revisão. |
| Git | 2.53.0 observado | `git --version`; usado pelo Cargo para commits git. Extração do ZIP não precisa submodule update nem LFS. LFS não é requisito demonstrado do pipeline final. |
| GCC/G++ host | GCC Ubuntu15.2.0, revisão15.2.0-16ubuntu1 observada | Testes host e ferramentas; é diferente do compilador cross GCC16.1.0. `gcc --version`, `g++ --version`. |
| Make/Bash/binutils/tar/xz/unzip/zip/curl/pkg-config | Revisões históricas disponíveis no apêndice; registrar as demais no novo ambiente | São ferramentas externas de host. `command -v`; `tar --version`. Pacotes `.tar.zst` exigem `zstd` no host ou descompressão equivalente com Python 3.14 (`compression.zstd`). |
| bubblewrap | `/usr/bin/bwrap` presente | Namespace para SDK/caches/IPA isolados. Testar `bwrap --ro-bind / / /bin/true`; restrições de user namespace podem impedir. Não remover isolamento silenciosamente e continuar chamando build de limpo. |
| rustup | NÃO necessário se componentes oficiais forem instalados diretamente | Pode instalar nightly-2026-09-28 com rust-src; diretórios pertencem ao workspace. Nunca patch em toolchain compartilhada. |
| cargo-nx | NÃO usado pela receita final | Ferramenta histórica/laboratorial; não exigir para reconstruir o release. `nacptool` e `elf2nro` são invocados diretamente. |
| cryptography Python | Necessário somente packer/verificador NSP; versão histórica exata do packer não registrada | Crie venv privado e fixe a versão escolhida e wheel hash no registro novo; não afirmar que reproduz ambiente antigo sem prova. Não é linkado na NRO/NSP. |
| Clang/Ghidra | NÃO requisito NRO demonstrado; engenharia reversa opcional | Para hooks novos, conservar projeto estático/identidade de IPA; os endereços da fonte são da versão validada, não universais. |

As versões de ferramentas de host são referências históricas; isso não prova que todas são indispensáveis exatamente nessa revisão. A pinagem forte de compiler cross/Rust e fontes é essencial. Revisões apt exatas e disponibilidade futura não devem ser confundidas com arquivos fonte preservados.

Revisões de host registradas por dpkg-query: CMake4.2.3-2ubuntu2, Ninja1.13.2-1, Make4.4.1-3, Git1:2.53.0-1ubuntu1, gcc/g++ metapacote4:15.2.0-5ubuntu1, binutils2.46-3ubuntu2, bubblewrap0.11.1-1ubuntu0.3, curl8.18.0-1ubuntu2.7, pkg-config2.5.1-4, tar1.35+dfsg-4ubuntu0.4, unzip6.0-29ubuntu1, xz-utils5.8.3-1 e zip3.0-15ubuntu3. O executável Python registrado é3.14.4, enquanto metapacote python3 é3.14.3-0ubuntu2: distinguir executável e pacote. python3-cryptography46.0.5-1ubuntu2.2 é referência de pacote host, não confirmação da versão do packer histórico. Prepare também libsdl/openal/ALSA/pulse/sndio de desenvolvimento para testes host; os instaladores/hashes históricos exatos desses pacotes não estão registrados.

Licenças das ferramentas, conforme suas distribuições: PythonPSF; Rust/CargoMIT ouApache2; CMakeBSD3; NinjaApache2; GitGPL2; ferramentas GNU com suas licenças GPL; bubblewrapLGPL2.1-or-later; curl e libnxISC; Mesa/DRM/helpers têm declarações próprias MIT/BSD/ISC. Não publicar pacotes como se essa síntese substituísse os avisos completos presentes neles. Windows é plataforma proprietária; o código de seus componentes WSL tem termos próprios. Ferramentas de build e libraries incorporadas possuem obrigações distintas.

### 6.2 Componentes do produto

| Componente | Pinagem/identidade | Local no ZIP, license e aquisição |
|---|---|---|
| touchHLE | `570af14c80ddc75f2c2f2fcd81df639bfdd17297` + alterações finais | `runtime-nro/`; MPL2 fonte, GPL3-or-later binário conforme docs. [Upstream](https://github.com/touchHLE/touchHLE/commit/570af14c80ddc75f2c2f2fcd81df639bfdd17297). Use ZIP final para preservar patches. |
| Dynarmic | `e0f6bd9d0b48ed6e536672c0c9abbe87961be861` + patches Switch/LDAR32 | `runtime-nro/vendor/dynarmic/`; 0BSD. [Commit](https://github.com/touchHLE/dynarmic/commit/e0f6bd9d0b48ed6e536672c0c9abbe87961be861). Não usar prebuilt antigo como requisito. |
| Oaknut/fmt/mcl/outros | Externals exatos dentro do vendor; hashes em provenance/SOURCE_INVENTORY.json | MIT/BSL/BSD/0BSD conforme avisos. `.gitmodules` e LICENSES identificam componentes. Pinagem individual git adicional só quando comprovada; não inventar commit. |
| SDL upstream touchHLE | `07d0f51fa292895443f563f0cbde4cb3802d87fa`, versão2.26.4 | `runtime-nro/vendor/SDL/`; Zlib. Mantido separadamente do nativo Switch. |
| SDL nativo Switch | 2.28.5 modificado | `third-party-source/SDL2-2.28.5-switch-source.tar.gz` ; SHA no manifesto packed-native-sources.json. Fonte efetivamente usada no link. |
| Rust SDL | tag touchHLE-3, commit completo no Cargo.switch.lock | Dois pacotes git sdl2/sdl2-sys0.37.0. Archive `third-party-source/rust-sdl2-touchHLE-3-b67f98fe.tar.gz`; MIT. Resolver commit LOCKED, não tag móvel. |
| OpenAL Soft | `23c8a35505fe6ab7a5c87754911a133b23ac75cf`,1.21.1 + Switch patches | Fontes nativas e vendor preservados; LGPL2-or-later conforme notices. Backend SDL2 fixado. |
| stb | `9f1776a36d2a3d63c52f705c3a84b372cfed4340` + decoder Switch | Vendor; MIT/public-domain conforme arquivos. Teste decoder/TLS ao modificar. |
| Boost headers | 1.81.0; SHA archive `dd3d583edd84504d4d643fd0342747ba740ff34f8337c6d7827cb93452f0dc25` | Headers exatos no ZIP, BSL1.0; nenhuma biblioteca Boost compilada linkada. [Release](https://www.boost.org/releases/1.81.0/). |
| libc/corosensei | libc0.2.189, corosensei0.3.2 com alterações locais | `vendor/switch-libc/`, `vendor/switch-corosensei/`. Licenças originais Cargo/avisos; overrides necessários a std e runtime. |
| Crates Rust | 131 pacotes registry +2 git registrados | Cargo.lock/Cargo.switch.lock, `provenance/RUST_DEPENDENCIES.json`, archives em `third-party-source/Rust/`; hashes completos e licenças por pacote no apêndice. |
| Fontes e guest dylibs | Identidades por arquivo no manifesto de fonte | `touchHLE_fonts/`, `touchHLE_dylibs/`; OFL e licenças individuais/libgcc exceptions etc. Não baixar substitutos aleatórios. |
| Sphaira/nx-hbloader | `72a94b905816de24817594109fb012a8f7107d8c` | `forwarder-nsp/PROVENANCE.json`; loader ISC, packer GPL3-only. Necessário só NSP. |

Rust final: **1.101.0-nightly, commit completo `d080e7dff1b0fc54541545252818f8cccf995d05`**, commit datado 2026-09-27 e distribuição **nightly-2026-09-28**. Não confundir data do commit com data de distribuição. Manifest oficial baixado e lido contém esse commit. Cargo0.101.0-nightly (3d7cf6e93,2026-09-25) é parte desse conjunto. Target Tier3 é o JSON local; não é um `rustup target add` com std pré-compilada. Use `-Zbuild-std=std,panic_abort` e rust-src igual.


Fontes de compiler/SDK no ZIP **não equivalem a SDK instalado**. Há GCC16.1.0 completo e build scripts devkitA64 pinned; há newlib/Mesa/DRM com receitas e patches, libnx e snapshot Rust library. Binutils/rules/tools/meson-cmake helpers precisam ser adquiridos/preservados também. Use os downloads pinned preservados ou sua aquisição oficial verificada; compilar todo GCC/LLVM do zero exige outro orçamento e validação próprios.

Os 16 instaladores oficiais de SDK/Rust têm URLs e SHA-256 no apêndice. As fontes nativas são extraídas automaticamente de archives verificados. Não substitua versões silenciosamente.
<a id="reconstrucao"></a>
## Reconstrução do NRO

Use Linux/WSL x86_64, ferramentas e versões pinadas, com uma cópia de trabalho nova e espaço livre suficiente. O IPA não é input de compilação; mantenha-o fora do ambiente. Para build completo, siga BUILD_README.md. Execute comandos em Bash, não em PowerShell.

1. Instale as ferramentas host: Python 3.11+, CMake, Make, Ninja, GCC/G++, Git, curl, tar, xz, zstd, pkg-config e bubblewrap. Para testes host instale também SDL/OpenAL e ALSA/pulse/sndio.
2. Obtenha os pacotes SDK/Rust exatos pelo apêndice; verifique seus hashes. Extraia os pacotes SDK em uma raiz privada e instale os quatro componentes Rust em prefixo próprio. O SDK deve aparecer em /opt/devkitpro (por namespace isolado, se necessário). Não altere instalações compartilhadas.
3. Siga os comandos do BUILD_README.md a partir da raiz do source, em um workspace sem espaços. Não reuse cache de um build diferente.
4. O build usa Cargo --locked e pode precisar de rede para o índice e commits Git. Os archives de terceiros preservam fontes correspondentes, mas não constituem automaticamente um cache Cargo offline. Para build sem rede, prepare e teste o fechamento de Cargo/std. Preserve ELF, NRO, logs e hashes de cada compilação. A NRO deve incluir as fontes e dylibs de suporte touchHLE, não o IPA.


### Instalação isolada das ferramentas

Bash após downloads verificados:

```bash
mkdir -p "$DMC4_ROOT/sdk-root" "$DMC4_ROOT/installers" "$DMC4_ROOT/rust-installed" "$DMC4_ROOT/build"
for p in "$DMC4_ROOT"/downloads/*.pkg.tar.*; do
  tar -xf "$p" -C "$DMC4_ROOT/sdk-root"
done
for p in "$DMC4_ROOT"/downloads/*nightly*.tar.xz; do
  tar -xf "$p" -C "$DMC4_ROOT/installers"
done
for component in rustc-nightly-x86_64-unknown-linux-gnu \
  cargo-nightly-x86_64-unknown-linux-gnu rust-src-nightly \
  rust-std-nightly-x86_64-unknown-linux-gnu; do
  bash "$DMC4_ROOT/installers/$component/install.sh" \
    --prefix="$DMC4_ROOT/rust-installed" --disable-ldconfig
done
"$DMC4_ROOT/rust-installed/bin/rustc" -Vv
"$DMC4_ROOT/rust-installed/bin/cargo" -V
export DMC4_RUST_INSTALLED="$DMC4_ROOT/rust-installed"
```


O guia de build usa DMC4_RUST_INSTALLED como origem da cópia de Rust possuída pelo workspace. O namespace de compilação deve expor o SDK extraído em /opt/devkitpro. Por exemplo, use bubblewrap para montar a raiz SDK nesse prefixo sem alterar a instalação global. Execute os scripts em uma cópia de trabalho nova e mantenha logs e hashes do novo build.

<a id="validacao"></a>
## Validação de ELF, NRO e RomFS

Bash dentro do mesmo namespace/ambiente SDK:

```bash
export DMC4_ELF="$DMC4_ROOT/build/cargo-target/aarch64-nintendo-switch-dmc4/release/touchHLE"
export DMC4_NRO="$DMC4_ROOT/build/cargo-target/aarch64-nintendo-switch-dmc4/release/dmc4-refrain.nro"
test -s "$DMC4_ELF"
test -s "$DMC4_NRO"
aarch64-none-elf-readelf -h "$DMC4_ELF"
aarch64-none-elf-readelf -d "$DMC4_ELF"
python3 "$DMC4_SRC/runtime-nro/scripts/verify-switch-tls.py" "$DMC4_ELF"
sha256sum "$DMC4_ELF" "$DMC4_NRO"
```

Esperado: ELF64 AArch64 ET_DYN; sem `DT_NEEDED` de libraries host; TLS gate sem violações proibidas. Arquivo completo de símbolos/debug pertence ao ELF. Segments NRO0 não devem sobrepor nem ultrapassar código; ASET deve conter ícone, NACP16384 bytes e RomFS dentro do comprimento. NACP título `Devil May Cry 4 Refrain`, author atual e DisplayVersion1.0.0; ícone SHA `678f20b0241929c7ac74f7c7f80f4b81293bc85937273c7981cea1ba1c9d293d`.

Validação mínima independente de NRO, Python3, shell Bash:

```bash
python3 - "$DMC4_NRO" <<'PY'
import pathlib,struct,sys,hashlib
p=pathlib.Path(sys.argv[1]);raw=p.read_bytes()
assert raw[0x10:0x14]==b'NRO0'
code=struct.unpack_from('<I',raw,0x18)[0]
assert raw[code:code+4]==b'ASET'
parts={}
for label,off in [('icon',8),('nacp',24),('romfs',40)]:
    x,n=struct.unpack_from('<QQ',raw,code+off)
    assert code+x+n<=len(raw)
    parts[label]=raw[code+x:code+x+n]
assert len(parts['nacp'])==16384
nacp=parts['nacp']
assert nacp[:512].split(b'\0')[0].decode()=='Devil May Cry 4 Refrain'
assert nacp[0x3060:0x3070].split(b'\0')[0].decode()=='1.0.0'
assert hashlib.sha256(parts['icon']).hexdigest()=='678f20b0241929c7ac74f7c7f80f4b81293bc85937273c7981cea1ba1c9d293d'
print(p.stat().st_size,hashlib.sha256(raw).hexdigest(),'NRO/NACP/icon OK')
PY
```

Isso não valida todo o RomFS. Faça leitura real de suas tabelas de diretórios/arquivos e compare os29 arquivos com `touchHLE_dylibs`, `touchHLE_fonts` e default_options acrescido das duas linhas pelo build script. Verifique hashes dos recursos contra o manifesto de fonte e o build atual. Uma busca textual por `.ipa` no binário não demonstra ausência de assets; uma whitelist exata do RomFS demonstra ausência de payload diferente nesses arquivos. Auditoria dos segments exige além disso fonte correspondente e build controlado.

Sem ELF exato antigo, não simbolicar PC do antigo com ELF novo. Para novo crash: preserve latest.log, relatório Atmosphère novo, NRO instalado identificado, ELF desse build; use `aarch64-none-elf-addr2line -f -C -e "$DMC4_ELF" <offset-do-módulo>` após resolver base do módulo. Endereço absoluto host menos base é diferente de endereço guest estático ARM.


## 11. Reconstrução opcional do NSP

NRO-only não depende de NSP, keys ou packer. O NSP funcional fornecido pelo desenvolvedor acompanha apenas o ZIP de instalação; o source conserva o loader e packer licenciados para reconstrução opcional. Um NSP conhecido funciona com NRO compatível no mesmo caminho. Para reconstruir o pacote, crie um staging privado e tenha a chave local legitimamente obtida: `build_nsp.py` precisa `header_key`, não inserir prod.keys/title.keys no ZIP. Não tentar substituir uma key sintética pela chave real para publicar pacote instalável.

Bash no ambiente SDK já preparado (versão Python/cryptography registrada no seu build):

```bash
export DMC4_FORWARDER_BUILD="$DMC4_ROOT/build/forwarder"
export DMC4_LOCAL_KEYS=/mnt/d/Backup_DMC4/private/local.keys
test -f "$DMC4_LOCAL_KEYS"
python3 -m venv "$DMC4_ROOT/build/nsp-venv"
```

A revisão histórica exata de cryptography usada pelo packer não está registrada. Instale um wheel oficial preservado e verificado da versão efetivamente escolhida; registre versão, hash e dependências. Essa exigência é específica do NSP e não bloqueia a compilação NRO. Procedimento parametrizado:

```bash
: "${DMC4_CRYPTOGRAPHY_WHEEL:?Escolha wheel oficial verificado e registre versão/hash}"
"$DMC4_ROOT/build/nsp-venv/bin/python" -m pip install --no-index "$DMC4_CRYPTOGRAPHY_WHEEL"
bash "$DMC4_SRC/forwarder-nsp/build-loader.sh"
"$DMC4_ROOT/build/nsp-venv/bin/python" "$DMC4_SRC/forwarder-nsp/build_nsp.py" \
  --build-dir "$DMC4_FORWARDER_BUILD" --keys "$DMC4_LOCAL_KEYS" \
  --output "$DMC4_ROOT/build/forwarder-1.0.0.nsp"
"$DMC4_ROOT/build/nsp-venv/bin/python" "$DMC4_SRC/forwarder-nsp/verify_nsp.py" \
  --nsp "$DMC4_ROOT/build/forwarder-1.0.0.nsp" --keys "$DMC4_LOCAL_KEYS" \
  --icon "$DMC4_SRC/runtime-nro/switch/assets/icon.jpg" \
  --report "$DMC4_ROOT/logs/nsp-verified.json"
```

O namespace NRO bloqueia IPA/privado; execute build NSP em sessão própria onde apenas a key requerida esteja acessível. `StartupUserAccount=1`, `UserAccountSwitchLock=0`, save sizes NACP0, TitleID0522F0E08930C000 e base content0 devem continuar. A identidade de conta não é um save container Horizon criado pelo packer; o runtime faz backing em filesystem próprio.

O verificador real verifica hashes seções NCA, NSO segments/NPDM e destino NRO; não basta a extensão `.nsp`. Qualquer NSP reconstruído deve passar pelo verificador real antes de instalação. Teste package sintético gera `SYNTHETIC_NOT_INSTALLABLE`, apenas fixture; não instalar no console.


<a id="manutencao"></a>
## Instalação, IPA, saves e logs

SD real esperada:

```text
sdmc:/switch/dmc4-refrain/
  Devil_May_Cry_4_Refrain.nro
  game.ipa
  config/
  data/
  saves/
  logs/latest.log
```

Não existe IPA no release. O usuário copia manualmente sua cópia lícita e renomeia somente a cópia da SD para `game.ipa`. Preserve saves e configurações antes de instalar. Para coletar evidências por MTP, enumere ou copie do console para o computador; evite operações de repair/update/sync.

Use NRO em Application/title override, ou forwarder HOME com recursos necessários; não testar pelo Album e atribuir rejeição de applet a bug de rendering. NRO direto tende a profile default; HOME seleciona user via StartupUserAccount e bridge de conta. Não mover NRO para `.runtime` pois o forwarder final aponta para o diretório junto do IPA. Sphaira Hide é metadado por entry path e não patch global da configuração; Show Hidden pode tornar entrada visível. Uma instalação nova pode precisar Hide manual.

Fonte de diretórios: `src/paths.rs`, `src/fs.rs`/`src/fs/` e `src/saves100.rs`. No Switch, a base é `sdmc:/switch/dmc4-refrain`, SANDBOX_DIR é `saves` e USER_OPTIONS_FILE é `config/touchHLE_options.txt`. O sandbox iOS fica dentro do perfil correspondente; preserve a árvore completa saves/config/data antes de mudar rotas, não só um filename presumido. Perfis `default/jp.co.capcom.devil4us` e `users/<id>/jp.co.capcom.devil4us` permanecem isolados. Dados de conta são privados; logs mostram fingerprint limitado, não distribuir saves com source.

`latest.log` é substituído/aberto para a sessão nova pelo logger; copie após cada teste **antes de relançar**. Histórico de candidatos startup/run/hang não é o formato final único. Classifique pelo último milestone, não pelo tempo de tela preta. Um fatal antigo Atmosphère não prova novo crash. Tente verificar o NRO instalado por hash quando houver evidência acessível; preserve CFW/saves e não faça repair/update/sync para coletar logs.

Checklist físico: cada boot pergunta novamente; escolher13 e comparar gameplay, reiniciar e escolher26; raizB não sai; submenuB retorna; autosaveA clica Yes/No conforme pointer, B mantém No/Back e touch funciona; B/Y/X/A e L/R, pause, Game Over, Mission Cleared, tutorial/dialog/story, save/contas e pelo menos uma missão. Validar held A/B não vazando nas transições. **A versão distribuída está validada pelo desenvolvedor. Repita este roteiro após alterações futuras; testes host não substituem validação física.**


## 13. Roteiros para futuras modificações

Trabalhe em uma cópia independente, registre hashes e valide o comportamento após alterações.

| Mudança desejada | Arquivos/fluxo a investigar | Validação e risco |
|---|---|---|
| Remapear face buttons | `src/dmc4_input.rs::Mapper`, `frameworks/uikit/dmc4_bridge.rs::physical_keys`, `frameworks/uikit/dmc4_input.rs::handle` | Manter slots/key originais e contexto; D-pad UI não virar stick de combate; A/B consumidos após modal; testar BJump/YGun/XSword/Astyle e ZL/ZR. |
| L/R special HUD | agregação physical_keys slot26/key80000 e live_layout | L+R não duplica; hold/release original de Nero e ciclo original Dante. Verificar IPA privado ao mexer em hooks. |
| Cor/tamanho/movimento cursor | `pointer010r2::motion`, `gles::present::present_frame`, `FocusVisual` | 480×320, hitTest/rotação; no máximo uma seta, pressed e faseup corretas, touchscreen preservado. |
| Esconder/restaurar HUD mobile | `console010r2.rs`, draw hooks de `dmc4_bridge.rs` | Filtrar papel/contexto por owner/key, não imagem arbitrária; menus/tutorial/YesNo não podem perder ícones válidos. |
| Acrescentar estado UI | guards `pointer010r2`, `menu009`, `dialog010r1`, `options010r1` | State/subscene/token/bindings/readiness reais; epoch estável, release de UITouch e bordas; não ignorar fade. |
| Mudar selector 13/26 | `cadence200.rs`, `window::choose_cadence200`, Environment | Default13 sem persistência/timeout; A click linha, ignoreB, neutral handoff e estado GLES restaurado. |
| Alterar cadência original | `dmc4_bridge::install_with_flags` | Precisa exact IPA/assinatura; manter13branch bytes33b1 e26patch06e0; não clock/globalSleep/audio/FPS. |
| Alterar saves | `saves100.rs`, `switch_account100.c`, fs/paths | Conta/default, migração limitada, não sobrescrever divergence, handle writer fechado antes de readback. Testes em pasta nova privada. |
| Versão/título/icon/credits | build scripts, SOURCE_REVISION, runtime strings, forwarder/release metadata | NACP/DisplayVersion, icon hash/rights, TitleID e path preservados se atualização compatível. Não reescrever histórico. |
| Dependência/SDK | Cargo locks, std overrides, vendor/native recipes, provenance | Refazer ABI/thread/TLS, native/JIT/decoder, NRO/NSP e regressão; fonte correspondente/license. Não só “cargo update”. |
| Somente NRO mantendo forwarder | mesmo path/TitleID/API/conta | Testar HOME e title override; conservar NSP conhecido. NSP novo não resolve genericamente bug runtime. |

Para hooks novos, obtenha seleção ARMv7 da cópia privada, registre SHA/tamanho/criptid e disassembly, confira prologue completo e relocação Thumb PC-relative. Endereços `0x446aa`, `0x76e60` etc são guest estáticos do executável validado. Não mapear PC de crash host diretamente para eles nem reaplicá-los a outra versão.


## 14. Regressão e limites dos testes

Testes host, fixtures e validação física são verificações distintas. A NRO distribuída passou pelas verificações offline; o desenvolvedor confirmou jogo e NSP funcionais em hardware real. As rotinas seguintes são referências de manutenção, não uma lista de testes pendentes da versão 1.0.0.

### 14.1 Suite host real

Execute em sessão de teste privada que permita IPA, com source extraído separado do build/public tree. Host precisa SDL/OpenAL/ALSA/pulse/sndio e compiler Rust+host std; Boost1.81 headers. Caches devem ser novos se sua finalidade for prova de reprodução.

```bash
export DMC4_WORK_ROOT="$DMC4_ROOT/tests-host"
mkdir -p "$DMC4_WORK_ROOT"
export CARGO_HOME="$DMC4_WORK_ROOT/cache/cargo"
export RUSTUP_HOME="$DMC4_WORK_ROOT/cache/rustup"
export CARGO_TARGET_DIR="$DMC4_WORK_ROOT/cargo-target"
export PATH="$DMC4_ROOT/build/rust-toolchain-isolated/bin:/usr/bin:/bin"
export BOOST_ROOT="$DMC4_ROOT/build/third_party/boost_1_81_0"
export DMC4_TEST_IPA=/mnt/d/Backup_DMC4/private/game.ipa
unset DMC4_HOST_DYNARMIC_PREBUILT DMC4_SWITCH_DYNARMIC_PREBUILT
export DMC4_HOST_LOG="$DMC4_WORK_ROOT/host-regression.log"
bash "$DMC4_SRC/runtime-nro/scripts/test-host-wsl.sh"
```


### 14.2 Fixtures portáveis presentes no ZIP

| Suite | Entrypoint real | Requisito/limite |
|---|---|---|
| Cadência/menu/autosave/death/UI | testes inline Rust em cadence200/pointer010r2/dmc4_input/dmc4_bridge | Suite176 histórica; alguns casos usam IPA real/mem guest. |
| Conta | `runtime-nro/scripts/test-switch-account.sh` | Host gcc + mocks; DMC4_NATIVE_TEST_WORK novo. |
| Logger latest | `scripts/test-switch-latest.py --work <novo>` | Linux symlinks/gcc; cria/remove somente fixtures locais;8casos históricos. Não rodar contra logs reais. |
| Handoff logger | `scripts/test-switch-log-handoff.sh` | DMC4_HANDOFF_TEST_WORK, RUSTC e hostlibc rlib da MESMA toolchain;2casos. Não adivinhar rlib. |
| Save exclusividade | `scripts/test-save100-exclusive.sh` | DMC4_SAVE_TEST_WORK/RUSTC; fixtures POSIX wrap e Rust. Não rodar em saves do usuário. |
| Saída normal | `scripts/test-switch-normal-exit.sh` | DMC4_EXIT_TEST_WORK/RUSTC;3casos host, não SDK real no console. |
| Memória | `scripts/test-switch-memory100.py --work ... --rustc ...` | Linux mmap/mocks;2casos históricos; não mede RAM real Switch. |
| ABI filesystem | `scripts/verify-switch-fs-abi.py` | Toolchain isolada + cargo-target buildado + customtarget + SDK; compara todos libcs relevantes. |
| ABI thread/TLS | `verify-switch-thread-abi.py`, `verify-switch-tls.py` | Objetos SDK/ELF; não apenasgrep numa fonte. |
| Decoder/guest policy/input | arquivos C/C++ test-switch-image-decoder, guest-policy, input | Harness de compilação/native macro conforme arquivo; não inventar shell script que não esteja no ZIP. |
| NSP sintético | `forwarder-nsp/test_package.py --build-dir ... --work ...` | Loader construído + cryptography; saída deliberadamente não instalável;6casos. |
| Hide | `forwarder-nsp/test_hidden_entry.py` | Python;9casos previstos, sem escrita no device. Execute e registre o resultado do novo ambiente. |
| Compliance | `scripts/validate-public-compliance.py` na raiz | CRC, fontes/license/notices/private-path/keys/proprietary; não é licença de artwork nem buildprova. |

Exemplo Bash de fixtures que não precisam IPA:

```bash
export DMC4_NATIVE_TEST_WORK="$DMC4_ROOT/tests-native/account"
bash "$DMC4_SRC/runtime-nro/scripts/test-switch-account.sh"
python3 -B "$DMC4_SRC/forwarder-nsp/test_hidden_entry.py"
python3 -B "$DMC4_SRC/scripts/validate-public-compliance.py" \
  --root "$DMC4_SRC" --source-zip "$DMC4_ZIP" \
  --report "$DMC4_ROOT/logs/public-compliance.json"
```

ABI filesystem, Bash dentro do SDK namespace depois do NRO build:

```bash
python3 "$DMC4_SRC/runtime-nro/scripts/verify-switch-fs-abi.py" \
  --toolchain "$DMC4_ROOT/build/rust-toolchain-isolated" \
  --cargo-target "$DMC4_ROOT/build/cargo-target" \
  --target-json "$DMC4_SRC/runtime-nro/targets/aarch64-nintendo-switch-dmc4.json" \
  --out "$DMC4_ROOT/tests-native/fs-abi"
```



## 15. Diagnóstico e recuperação de falhas

| Sintoma | Diagnóstico inicial | Evidência e correção mínima |
|---|---|---|
| `R03_IPA_MISSING` | Nome, extensão e arquivo regular no caminho canônico | O gate interrompe por ausência do input. Copiar manualmente o IPA privado correto, repetir a mesma NRO e coletar o log. Não indica crash JIT. |
| `R04_IPA_UNSUPPORTED` | Bundle e versão no plist | Input incompatível. Usar 1.05.01 e bundle esperado; não desligar guards. |
| Executável criptografado | EncryptionInfo/cryptid | ID diferente de zero é rejeitado. Obter input legitimamente compatível; o port não remove DRM. |
| `INPUT_BRIDGE_REJECTED` | Tamanho, SHA-1 e prologue | Outro executável ou assinatura diferente. Conferir IPA exato antes de modificar hooks. |
| `R02_ENV_REJECTED` | Applet, backend e resources | Conferir Application/title override, handles e capacidades. Não tocar renderer antes desse gate. |
| ABI fs/thread divergente | Objetos SDK e todos os libcs compilados | Refazer sysroot possuído, patch std/transitives e pinagem SDK; repetir fixture. |
| TLS proibido no ELF | Symbols/relocations e verify-switch-tls | Investigar dependência que introduziu TLS; corrigir backend local. Não ignorar o verificador. |
| OOM ou `Cannot allocate memory` | RAM Windows, RAM/swap WSL, PCH e link | Conferir memória disponível, swap e limites da VM; usar jobs1 e workspace novo; não diminuir perfil para fingir equivalência. |
| tar sem zstd | `command -v zstd` | Instalar ferramenta host ou descompactar pacote verificado por Python3.14 (`compression.zstd`). |
| WSL MountDisk/ERROR_PATH_NOT_FOUND | Registro da distro e existência do VHDX | Conferir caminho, existência e integridade do disco virtual; importar uma distro nova se necessário, preservando registros de outros projetos. |
| WSL0x8007274c | Timeout/estado do serviço | Conferir serviço e logs, com retry limitado; não finalizar distros de outros projetos. |
| Boost ausente | Headers e include path | Extrair Boost1.81 preservado e corrigir variável; não substituir por versão moderna. |
| Símbolos SDL/OpenAL não resolvidos | Static libraries, ordem de link e prefixos | Conferir SDL Switch2.28.5, SDK e portlibs; resolver primeiro símbolo real em vez de trocar dependências em massa. |
| Link wrapper sem permissão | Bit executável, Python e TMP | Restaurar chmod só na cópia de build, conferir argumentos e output. |
| Cargo `--locked` falha | Manifest/lock Switch e commit git | Restaurar os arquivos da extração; não executar cargo update para atravessar a falha. |
| Recursos RomFS ausentes | ASET e whitelist29 | Reempacotar novo build com recursos exatos. IPA continua externo. |
| Cursor ausente | State/subscene, owner, bindings e readiness | Investigar epoch/fade. Não mostrar pointer global antes de controles acionáveis. |
| B fecha título | State7/scene4 e guard válido | Conferir hash da NRO instalada e root_b200; não desabilitar B em todos os contextos. |
| A/B vaza para combate | Edges, blocked e held UITouch | Liberar toque sintético e consumir até release físico; testar mudanças de owner. |
| Save EIO/sharing | Última operação SAVE e writer handle | Correção histórica fecha writer antes de stat/readback. Preservar saves e usar fixture exclusiva; não resetar progresso. |
| Generic close/tela azul | Milestone, crash novo, ELF e módulo | Sintoma não é causa. Correlacionar route/horário/build e PC; ausência de fatal não invalida log durável. |
| NSP não encontra NRO | Target path e identidade instalada | Mesmo caminho final junto ao IPA; NSP não conserta genericamente um defeito interno do runtime. |

Árvore de decisão: identidade/input → environment → filesystem/IPA/RomFS → SDL/selector → memória/Mach-O → JIT/APIs → UI/frame/audio/save. Avance quando o milestone comprovar a etapa. Após alteração, compare o diff ao ZIP, reproduza em fixture mínima e preserve o binário conhecido. Não mudar renderer, JIT e input simultaneamente sem evidência.


<a id="licencas"></a>
## Licenças, atribuição e distribuição

Autoridade: LICENSE.md, PORT_NOTICE.md, THIRD_PARTY_NOTICES.md, provenance/FILE_LICENSE_MAP.csv, LICENSES/ e cabeçalhos atuais. O repositório tem várias licenças; não existe uma licença única que substitua todas as declarações. Fonte touchHLE e suas alterações cobertas: MPL2; binário touchHLE: GPL3-or-later conforme o projeto. Dynarmic:0BSD; Oaknut:MIT; SDL:Zlib; OpenAL:LGPL2-or-later; Boost:BSL1. Crates, fontes e guest dylibs mantêm seus avisos e exceções.

O loader do forwarder é ISC e preserva o copyright nx-hbloader. O packer adaptado de Sphaira é GPL3-only; não inventar concessão "or later". verify_nsp, test_package e test_hidden_entry têm declarações GPL3-or-later próprias. GCC/libgcc/libstdc++ e Rust têm termos e exceções específicos: preservar fontes correspondentes, avisos e patches. `provenance/LINKED_ARCHIVES.json` registra18 archives/crt, além das dependências Rust.

Materiais públicos: fontes correspondentes, scripts e avisos; NRO/NSP sem IPA, saves, contas, logs ou keys. Materiais privados: IPA e payload extraído, keys, saves, logs e projetos de análise que contenham bytes proprietários. Credits: JJ(João), touchHLE e cada upstream. Não alegar afiliação ou autorização da Capcom.

O ícone permanece com `WARN_ICON_RIGHTS_UNRESOLVED` e status `UNRESOLVED / USER_ACCEPTED_RISK`. Hash igual confirma identidade, não licença de artwork. Este manual não substitui os termos e avisos de cada componente. Para redistribuir, cumprir os termos de código/fonte correspondente e avaliar direitos de imagem separadamente. A fonte do jogo Capcom não faz parte deste pacote.


## Apêndice: flags, ferramentas oficiais e hashes

### 20.1 Flags que pertencem ao contrato final

Release Rust: opt-level3, debug1, debug-assertionsfalse, overflow-checkstrue, ltofalse, codegen-units8, incrementalfalse. Target: AArch64/Horizon Tier3, PIC/PIE, panicabort, Cortex-A57, v8a/neon/crypto/crc, unix/newlib cfg, TLS LLVM desativado. Link: switch.specs/sysbase.specs; grupo nx, sysbase, EGL, GLESv1_CM, glapi, drm_nouveau, openal, c, m, stdc++ e gcc; allow-multiple-definition/no-keep-memory. O wrapper acrescenta `--reduce-memory-overheads`, sem alterar objetos ou otimização. Flags literais estão em `.cargo/config.toml` e no JSON target do ZIP.

Dynarmic: A32, RelWithDebInfo, Generic/static try-compile, PIC, Cortex-A57 e defines Switch/POSIX/fmt; testsOFF, bundled externalsON, warnings-as-errorsOFF. O perfil histórico é O2/g/DNDEBUG. Feature header: SPARSE_JIT0, JIT_COMPILE_HOOK1, CHANGEFRAME_HOOK1, HUD_HIDE1, MENU_CONTROLS1, PERF008_SAFE1. Essas gates de desenvolvimento não são preferências do usuário.

### 20.2 Downloads de ferramentas oficiais, hashes e comandos

| Arquivo externo | URL oficial baixado | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `devkita64-binutils-2.46.0-1-x86_64.pkg.tar.zst` | https://pkg.devkitpro.org/packages/linux/x86_64/devkita64-binutils-2.46.0-1-x86_64.pkg.tar.zst | 6393575 | `0d61ad4946eb1080c6e645c41f0cfaac0a2eba5fec88426fef8f03363e933b5a` |
| `devkita64-gcc-16.1.0-1-x86_64.pkg.tar.zst` | https://pkg.devkitpro.org/packages/linux/x86_64/devkita64-gcc-16.1.0-1-x86_64.pkg.tar.zst | 98444536 | `8192b899f0a5fcfe10d11fa63a631b45310c0c8f0b98d88c7c283c16e9d6b0fa` |
| `devkita64-newlib-4.6.0.20260123-4-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/devkita64-newlib-4.6.0.20260123-4-any.pkg.tar.zst | 843202 | `fc97ba1009a94b68f8714c3cc548ef697ca82687b72fe0c05a7ca3df81beb53e` |
| `devkita64-rules-1.1.1-1-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/devkita64-rules-1.1.1-1-any.pkg.tar.zst | 5846 | `2649cf7827243447070073acc2aa2fee152a0592fc30e827ceed803c565a1ede` |
| `libnx-4.12.0-1-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/libnx-4.12.0-1-any.pkg.tar.zst | 10347882 | `c6950bdf8e4b872ece492225368c03e633776329548a7494f91aa1e8f239cd8a` |
| `switch-tools-1.13.1-1-x86_64.pkg.tar.zst` | https://pkg.devkitpro.org/packages/linux/x86_64/switch-tools-1.13.1-1-x86_64.pkg.tar.zst | 106119 | `de0a9473764d3c5205a7cc9b640e9e913c371b5684d526133384eb7e545c7dab` |
| `switch-mesa-20.1.0-5-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/switch-mesa-20.1.0-5-any.pkg.tar.zst | 4250299 | `78328415d06bff75af07091243844ded5a63dc4d4520d2c708787b8d80ad386d` |
| `switch-libdrm_nouveau-1.0.1-2-any.pkg.tar.xz` | https://pkg.devkitpro.org/packages/switch-libdrm_nouveau-1.0.1-2-any.pkg.tar.xz | 73488 | `c587c9c3114ad0b49e8b39c2f2c5238fc5c17bca1be1139996a10fce6c3026d8` |
| `switch-pkg-config-0.28-4-any.pkg.tar.xz` | https://pkg.devkitpro.org/packages/switch-pkg-config-0.28-4-any.pkg.tar.xz | 2608 | `ccba20970fcd151d0212b44913e04df76b5cf295c1d48df686aa9991f5490b2e` |
| `dkp-toolchain-vars-1.0.5-1-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/dkp-toolchain-vars-1.0.5-1-any.pkg.tar.zst | 7145 | `e6e26af3147061090572b61c576114ee9a45d5ed8c77c7d93cc5f5559198c288` |
| `dkp-meson-scripts-1.1.0-1-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/dkp-meson-scripts-1.1.0-1-any.pkg.tar.zst | 4497 | `acd69e64444137942cbd32bba7904801bfbacdef496b745bb0a4fab9d614634f` |
| `switch-cmake-1.5.2-1-any.pkg.tar.zst` | https://pkg.devkitpro.org/packages/switch-cmake-1.5.2-1-any.pkg.tar.zst | 7969 | `7eee6a98312991faac73246f93d88740fb234d90ac5bd19ca969d6e227a59c8f` |
| `rustc-nightly-x86_64-unknown-linux-gnu.tar.xz` | https://static.rust-lang.org/dist/2026-09-28/rustc-nightly-x86_64-unknown-linux-gnu.tar.xz | 85213208 | `3efc50996c7ffde1fa9705bbce1c790aa46dd1f982be70845b1f554596ce115e` |
| `cargo-nightly-x86_64-unknown-linux-gnu.tar.xz` | https://static.rust-lang.org/dist/2026-09-28/cargo-nightly-x86_64-unknown-linux-gnu.tar.xz | 10930396 | `4b8595bf4fe2d9d377f1d8fbfc62ff61f825f526c8100ec4c7478a5e03143b7d` |
| `rust-src-nightly.tar.xz` | https://static.rust-lang.org/dist/2026-09-28/rust-src-nightly.tar.xz | 5944036 | `681da083978612ab5062d6e656143055fb4b27b0a3b7ab85bb62a1598be43677` |
| `rust-std-nightly-x86_64-unknown-linux-gnu.tar.xz` | https://static.rust-lang.org/dist/2026-09-28/rust-std-nightly-x86_64-unknown-linux-gnu.tar.xz | 31304824 | `a7368a4cc5e32c6c525c0e4c97e622710b6c843437bc0955937d9a1e150dc1a7` |

Bash — download independente com hash fixo; `curl` exige User-Agent para este servidor. Diretório `$DMC4_ROOT/downloads` novo; nenhum pacote compartilhado é alterado.

```bash
set -euo pipefail
mkdir -p "$DMC4_ROOT/downloads"
cd "$DMC4_ROOT/downloads"
fetch_verified() {
  local url="$1" name="$2" sha="$3"
  test ! -e "$name"
  curl --fail --location --retry 2 --user-agent 'devkitPro pacman/7.0.0' --output "$name" "$url"
  printf '%s  %s\n' "$sha" "$name" | sha256sum -c -
}
fetch_verified 'https://pkg.devkitpro.org/packages/linux/x86_64/devkita64-binutils-2.46.0-1-x86_64.pkg.tar.zst' 'devkita64-binutils-2.46.0-1-x86_64.pkg.tar.zst' '0d61ad4946eb1080c6e645c41f0cfaac0a2eba5fec88426fef8f03363e933b5a'
fetch_verified 'https://pkg.devkitpro.org/packages/linux/x86_64/devkita64-gcc-16.1.0-1-x86_64.pkg.tar.zst' 'devkita64-gcc-16.1.0-1-x86_64.pkg.tar.zst' '8192b899f0a5fcfe10d11fa63a631b45310c0c8f0b98d88c7c283c16e9d6b0fa'
fetch_verified 'https://pkg.devkitpro.org/packages/devkita64-newlib-4.6.0.20260123-4-any.pkg.tar.zst' 'devkita64-newlib-4.6.0.20260123-4-any.pkg.tar.zst' 'fc97ba1009a94b68f8714c3cc548ef697ca82687b72fe0c05a7ca3df81beb53e'
fetch_verified 'https://pkg.devkitpro.org/packages/devkita64-rules-1.1.1-1-any.pkg.tar.zst' 'devkita64-rules-1.1.1-1-any.pkg.tar.zst' '2649cf7827243447070073acc2aa2fee152a0592fc30e827ceed803c565a1ede'
fetch_verified 'https://pkg.devkitpro.org/packages/libnx-4.12.0-1-any.pkg.tar.zst' 'libnx-4.12.0-1-any.pkg.tar.zst' 'c6950bdf8e4b872ece492225368c03e633776329548a7494f91aa1e8f239cd8a'
fetch_verified 'https://pkg.devkitpro.org/packages/linux/x86_64/switch-tools-1.13.1-1-x86_64.pkg.tar.zst' 'switch-tools-1.13.1-1-x86_64.pkg.tar.zst' 'de0a9473764d3c5205a7cc9b640e9e913c371b5684d526133384eb7e545c7dab'
fetch_verified 'https://pkg.devkitpro.org/packages/switch-mesa-20.1.0-5-any.pkg.tar.zst' 'switch-mesa-20.1.0-5-any.pkg.tar.zst' '78328415d06bff75af07091243844ded5a63dc4d4520d2c708787b8d80ad386d'
fetch_verified 'https://pkg.devkitpro.org/packages/switch-libdrm_nouveau-1.0.1-2-any.pkg.tar.xz' 'switch-libdrm_nouveau-1.0.1-2-any.pkg.tar.xz' 'c587c9c3114ad0b49e8b39c2f2c5238fc5c17bca1be1139996a10fce6c3026d8'
fetch_verified 'https://pkg.devkitpro.org/packages/switch-pkg-config-0.28-4-any.pkg.tar.xz' 'switch-pkg-config-0.28-4-any.pkg.tar.xz' 'ccba20970fcd151d0212b44913e04df76b5cf295c1d48df686aa9991f5490b2e'
fetch_verified 'https://pkg.devkitpro.org/packages/dkp-toolchain-vars-1.0.5-1-any.pkg.tar.zst' 'dkp-toolchain-vars-1.0.5-1-any.pkg.tar.zst' 'e6e26af3147061090572b61c576114ee9a45d5ed8c77c7d93cc5f5559198c288'
fetch_verified 'https://pkg.devkitpro.org/packages/dkp-meson-scripts-1.1.0-1-any.pkg.tar.zst' 'dkp-meson-scripts-1.1.0-1-any.pkg.tar.zst' 'acd69e64444137942cbd32bba7904801bfbacdef496b745bb0a4fab9d614634f'
fetch_verified 'https://pkg.devkitpro.org/packages/switch-cmake-1.5.2-1-any.pkg.tar.zst' 'switch-cmake-1.5.2-1-any.pkg.tar.zst' '7eee6a98312991faac73246f93d88740fb234d90ac5bd19ca969d6e227a59c8f'
fetch_verified 'https://static.rust-lang.org/dist/2026-09-28/rustc-nightly-x86_64-unknown-linux-gnu.tar.xz' 'rustc-nightly-x86_64-unknown-linux-gnu.tar.xz' '3efc50996c7ffde1fa9705bbce1c790aa46dd1f982be70845b1f554596ce115e'
fetch_verified 'https://static.rust-lang.org/dist/2026-09-28/cargo-nightly-x86_64-unknown-linux-gnu.tar.xz' 'cargo-nightly-x86_64-unknown-linux-gnu.tar.xz' '4b8595bf4fe2d9d377f1d8fbfc62ff61f825f526c8100ec4c7478a5e03143b7d'
fetch_verified 'https://static.rust-lang.org/dist/2026-09-28/rust-src-nightly.tar.xz' 'rust-src-nightly.tar.xz' '681da083978612ab5062d6e656143055fb4b27b0a3b7ab85bb62a1598be43677'
fetch_verified 'https://static.rust-lang.org/dist/2026-09-28/rust-std-nightly-x86_64-unknown-linux-gnu.tar.xz' 'rust-std-nightly-x86_64-unknown-linux-gnu.tar.xz' 'a7368a4cc5e32c6c525c0e4c97e622710b6c843437bc0955937d9a1e150dc1a7'
```

Esperado: 16 arquivos com SHA validado (12 SDK + 4 Rust). Os binários Linux são x86_64; não executar em ARM64 Windows/WSL sem uma estratégia host diferente verificada. Database oficial: https://pkg.devkitpro.org/packages/linux/x86_64/dkp-linux.db e https://pkg.devkitpro.org/packages/dkp-libs.db; seus índices mudam, portanto os pins acima têm precedência. Os SHA-256 preservados identificam os downloads adquiridos por HTTPS e comparados com as databases. Eles não certificam assinaturas PGP: se exigir essa autenticação na recuperação, obtenha as assinaturas e verifique-as pela cadeia oficial de confiança.

