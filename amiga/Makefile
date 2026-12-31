# Dinoshark sull'Amiga 1200 AGA (ADR 0026, ADR 0027, ADR 0028).
#
#   make probe          compila la sonda e la gioca in Copperline sull'A1200 con il 68030
#   make probe-stock    la stessa partita sull'A1200 di serie, 68EC020 a 14 MHz
#   make beach          la prima immagine: la spiaggia giocata dal pilota, in una finestra di Copperline
#   make title          la schermata iniziale per venti secondi, con le sue misure
#   make play           gioca tu, sull'A1200 di serie: frecce, barra o joystick; Esc esce
#   make beach-shot     la stessa, senza finestra: una schermata e un'animazione in build/beach
#   make adf            il dischetto build/dinoshark.adf, che parte da solo
#   make art            rifà beach/src/art/drawings.rs dagli SVG del gioco (serve ImageMagick)
#
# Servono, come per HiraHira:
# - la nightly fissata in rust-toolchain.toml, con rust-src;
# - il nostro llc corretto per il 68020 (LLC), perché quello di Rust 1.102 sbaglia il codice m68k;
# - podman o docker, per l'assemblatore e il collegatore GNU m68k e per vlink;
# - Copperline. Una Kickstart propria si passa con KICKSTART=...; altrimenti parte la ROM AROS.

BUILD := build
TARGET := m68k-unknown-none-elf
CPU := M68020

LLVM_M68K ?= $(HOME)/.cache/hirahira/llvm-m68k
LLC ?= $(LLVM_M68K)/build/bin/llc
LLC_FLAGS := -O3 -mcpu=$(CPU) -code-model=large -filetype=obj -relocation-model=static \
	-function-sections -data-sections -trap-unreachable -no-trap-after-noreturn

CONTAINER ?= $(shell command -v podman 2>/dev/null || command -v docker 2>/dev/null)
CONTAINER_USER := $(if $(findstring docker,$(notdir $(CONTAINER))),--user $(shell id -u):$(shell id -g))
RUST_IMAGE := dinoshark-amiga-rust
# vlink, da ELF al formato Hunk di AmigaDOS: l'immagine amiga-gcc fissata per impronta.
VLINK_IMAGE := docker.io/stefanreinauer/amiga-gcc:gcc-v16.2-20261201@sha256:865f6c777afee2047d99f5b590034ff36c350c54bf4db1318add1aad452344b6

COPPERLINE ?= $(shell command -v copperline 2>/dev/null || echo /Applications/Copperline.app/Contents/MacOS/copperline)
KICKSTART ?=
MACHINE ?= a1200.toml
RUN = "$(COPPERLINE)" $(KICKSTART) --config $(MACHINE) --noaudio --run-stack 16384

# Oltre questo tempo la sonda è bloccata: Copperline salva lo schermo ed esce.
PROBE_SECONDS ?= 600
# La spiaggia: dopo quanti secondi emulati si salva la schermata, e da quando e per quanto si
# registra l'animazione.
SHOT_SECONDS ?= 8
CLIP_FROM ?= 3
CLIP_SECONDS ?= 12

# Ogni programma è un crate: la sua cartella, il nome del crate e i sorgenti assembly da aggiungere.
probe-build: NAME := probe
probe-build: CRATE := dinoshark_amiga_probe
probe-build: ASSEMBLY :=
beach-build: NAME := beach
beach-build: CRATE := dinoshark_amiga_beach
beach-build: ASSEMBLY := beach/src/call.s

OUT = $(BUILD)/$(NAME)
RELEASE = $(OUT)/target/$(TARGET)/release

.PHONY: probe probe-stock probe-build title beach beach-stock play play-stock beach-shot beach-build beach-data adf art clean

probe: probe-build
	$(RUN) --run $(BUILD)/probe/dinoshark-probe \
		--screenshot-after $(PROBE_SECONDS) $(BUILD)/probe/timeout.png --exit-on-return

probe-stock:
	$(MAKE) probe MACHINE=a1200-stock.toml

beach: beach-build
	$(RUN) --run $(BUILD)/beach/dinoshark-beach --run-args prova --exit-on-return

title: beach-build
	$(RUN) --run $(BUILD)/beach/dinoshark-beach --run-args schermata --exit-on-return

beach-stock:
	$(MAKE) beach MACHINE=a1200-stock.toml

# Si gioca: la schermata iniziale, poi, senza pilota automatico, una giornata dopo l'altra, e la finestra resta aperta finché
# non la si chiude. I conti restano in build/beach/dinoshark.save.
play: beach-build
	"$(COPPERLINE)" $(KICKSTART) --config $(MACHINE) --run-stack 16384 \
		--run $(BUILD)/beach/dinoshark-beach

play-stock:
	$(MAKE) play MACHINE=a1200-stock.toml

beach-shot: beach-build
	$(RUN) --run $(BUILD)/beach/dinoshark-beach --run-args prova \
		--screenshot-after $(SHOT_SECONDS) $(BUILD)/beach/beach.png
	$(RUN) --run $(BUILD)/beach/dinoshark-beach --run-args prova \
		--gif-after $(CLIP_FROM) $(BUILD)/beach/beach.gif --gif-seconds $(CLIP_SECONDS)

probe-build beach-build:
	@test -x "$(LLC)" || { echo "manca il nostro llc in $(LLC): vedi ADR 0026"; exit 1; }
	mkdir -p $(OUT)
	cd $(NAME) && CARGO_TARGET_DIR="$(CURDIR)/$(OUT)/target" \
		RUSTFLAGS="-C target-cpu=$(CPU) -C save-temps" \
		cargo rustc --lib --crate-type staticlib --release --target $(TARGET) -Z build-std=core,alloc,compiler_builtins \
			-Z build-std-features=compiler-builtins-mem
	"$(LLC)" $(LLC_FLAGS) -o $(OUT)/program.o \
		$$(ls -t $(RELEASE)/build/$(CRATE)/*/out/*.rcgu.o.rcgu.bc | head -n 1)
	"$(LLC)" $(LLC_FLAGS) -o $(OUT)/builtins.o \
		$$(ls $(RELEASE)/build/compiler_builtins/*/out/*.rcgu.bc | grep -v no-opt)
	$(CONTAINER) build -q -t $(RUST_IMAGE) .
	$(CONTAINER) run --rm $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work $(RUST_IMAGE) sh -c '\
		for source in $(ASSEMBLY); do \
			m68k-linux-gnu-as -mcpu=68020 -o $(OUT)/$$(basename $$source .s).o $$source || exit 1; \
		done; \
		m68k-linux-gnu-ld -r -T one-hunk.ld --gc-sections -e _start -o $(OUT)/program.elf \
			$(OUT)/program.o $(OUT)/builtins.o $(patsubst %.s,$(OUT)/%.o,$(notdir $(ASSEMBLY)))'
	$(CONTAINER) run --rm --platform linux/amd64 $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work \
		$(VLINK_IMAGE) vlink -bamigahunk -Bstatic -s -o $(OUT)/dinoshark-$(NAME) $(OUT)/program.elf

# Il file dei dati, accanto al programma: i disegni che il gioco legge dal disco quando servono (ADR 0066).
beach-build: beach-data
beach-data:
	mkdir -p $(BUILD)/beach
	cargo run --quiet --release --manifest-path beach/Cargo.toml --example pack -- $(BUILD)/beach/dinoshark.dat

# Il dischetto che parte da solo. Le amitools arrivano con uvx.
ADF := $(BUILD)/dinoshark.adf
adf: beach-build
	printf 'Stack 16384\ndinoshark-beach\n' > $(BUILD)/beach/startup-sequence
	rm -f $(ADF)
	uvx --from amitools==0.11.0 xdftool $(ADF) create + format Dinoshark ffs + boot install \
		+ makedir S + write $(BUILD)/beach/startup-sequence S/Startup-Sequence \
		+ write $(BUILD)/beach/dinoshark-beach dinoshark-beach + write $(BUILD)/beach/dinoshark.dat dinoshark.dat

# I disegni degli sprite, ridotti dagli SVG del gioco (ADR 0029). Il file generato sta nel
# repository: la spiaggia si compila anche senza ImageMagick.
art:
	cargo run --quiet --release --manifest-path artgen/Cargo.toml -- ../assets/art beach/src/art/drawings.rs
	cargo fmt --manifest-path beach/Cargo.toml

clean:
	rm -rf $(BUILD)
