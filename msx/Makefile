# Dinoshark per MSX2++ con il V9968 (ADR 0076).
#
#   make          disegni e gioco: build/dinoshark.rom, 512 KB, mapper ASCII16
#   make play     lo apre in openMSX
#   make game-check   ci gioca una giornata intera a 60 e a 50 Hz, a ogni difficoltà e con il V9968 su una
#                     cartuccia; su un V9958 la ROM deve fermarsi. Risultati in build/*.txt e build/shots
#   make core         compila build/dinoshark-core.rom: cerca il V9968 e gioca la partita di riferimento
#   make core-check   la gioca in openMSX: l'impronta deve essere quella del Mac e dell'Amiga, e su un V9958
#                     la ROM deve fermarsi con un messaggio. I tempi dei passi stanno in build/core.txt
#   make test         le prove sul Mac di tutto ciò che non tocca l'hardware
#
# Servono, come per HiraHira:
# - SDCC 4.6 (`brew install sdcc`), per l'assemblatore e il linker;
# - il Rust per lo Z80, che tools/rust-z80.sh scarica e controlla;
# - un openMSX che emuli il V9968: tools/openmsx-v9968.sh compila il fork di buppu3 e prepara le macchine
#   con il C-BIOS, che è libero. Nessuna ROM di un MSX vero serve o sta nel repository.

BUILD := build
TOOLS ?= $(HOME)/.cache/hirahira
RUST_Z80 ?= $(TOOLS)/rust-z80
OPENMSX_V9968 ?= $(TOOLS)/openmsx-v9968
OPENMSX ?= $(OPENMSX_V9968)/openMSX.app/Contents/MacOS/openmsx
export OPENMSX_HOME ?= $(OPENMSX_V9968)/home
MACHINE ?= C-BIOS_MSX2+_V9968
# Senza il V9968: la ROM deve rifiutarsi di partire.
MACHINE_V9958 ?= C-BIOS_MSX2+
MACHINE_50 ?= C-BIOS_MSX2+_EU_V9968
MACHINE_88 ?= $(MACHINE_V9958) -ext HRA_V9968
# Un MSX2 senza l'MSX-MUSIC: la musica del giorno la suona il PSG.
MACHINE_PSG ?= C-BIOS_MSX2 -ext HRA_V9968
# Le prove non hanno suono: con lo schermo del Mac bloccato openMSX aspetterebbe CoreAudio per sempre.
SILENT := SDL_AUDIODRIVER=dummy

SDCC := sdcc
SDAS := sdasz80
TARGET := z80-unknown-none-elf

# La pila scende da STACK_TOP (start.s) verso la fine delle variabili, e nulla la ferma: STACK è il minimo
# da lasciarle.
STACK_TOP := 0xF380
STACK := 2048
# Le routine di z80_rt.lib, che servono anche al codice lontano: davanti a tutto, in pagina 1.
RUNTIME := memcmp muldi3 divmodsi3 divmodsi4 udivmodsi4 mulsi3 mulhi3 udivhi3 udivqi3 umulhi3 memcpy memmove memset

PYTHON ?= python3

# Si collega solo l'oggetto del gioco, con dentro il core dopo l'LTO: i compiler_builtins di Rust restano
# fuori, e l'aritmetica è quella in assembly di z80_rt.lib. Il codice parte da 0x4018, dopo l'intestazione;
# ciò che supera i 32 KB delle pagine 1 e 2 sta nella RAM della pagina 3, fino alle variabili. I moduli
# lontani (tools/place.py) vanno in _DATA, collegata per la pagina 2 del loro banco: sopra i 16 bit
# l'indirizzo ha il banco.
# $(1) il nome della ROM, $(2) le feature di Cargo, $(3) i file assembly, start per primo, $(4) dove
# cominciano le variabili, $(5) i moduli lontani.
define RUST_ROM
	@test -x "$(RUST_Z80)/bin/rustc" || { echo "manca il Rust per lo Z80 in $(RUST_Z80): tools/rust-z80.sh"; exit 1; }
	@mkdir -p $(BUILD)/$(1)
	RUSTC="$(RUST_Z80)/bin/rustc" CARGO_TARGET_DIR="$(CURDIR)/$(BUILD)/rust-$(1)" RUSTFLAGS="-C llvm-args=-inline-threshold=25" \
		cargo build -q --release --locked --offline --target $(TARGET) --manifest-path game/Cargo.toml $(2)
	cd $(BUILD)/$(1) && archive="$(CURDIR)/$(BUILD)/rust-$(1)/$(TARGET)/release/libdinoshark_msx.a" && \
		"$(RUST_Z80)/bin/llvm-ar" p $$archive $$("$(RUST_Z80)/bin/llvm-ar" t $$archive | grep '^dinoshark_msx') > rust.o
	$(PYTHON) tools/place.py $(BUILD)/$(1)/rust.o $(BUILD)/$(1)/placed.o $(5)
	"$(RUST_Z80)/bin/elf2rel" $(BUILD)/$(1)/placed.o $(BUILD)/$(1)/rust.rel
	cd $(BUILD)/$(1) && "$(RUST_Z80)/bin/llvm-ar" x "$(RUST_Z80)/lib/z80/z80_rt.lib" $(RUNTIME:%=%.rel)
	for file in $(3); do $(SDAS) -o $(BUILD)/$(1)/$$file.rel game/src/$$file.s || exit 1; done
	$(SDCC) -mz80 --no-std-crt0 --code-loc 0x4018 --data-loc 0x28000 -Wl-b_INITIALIZED=$(4) --nostdlib -o $(BUILD)/$(1).ihx \
		$(foreach file,$(3),$(BUILD)/$(1)/$(file).rel) $(RUNTIME:%=$(BUILD)/$(1)/%.rel) $(BUILD)/$(1)/rust.rel -L "$(RUST_Z80)/lib/z80" -l z80_rt.lib
	@size=$$(awk '/^(_CODE|_HOME|_INITIALIZER|_GSINIT|_GSFINAL) /{n = $$5; sub(/\..*/, "", n); if (n > size[$$1]) size[$$1] = n + 0} END{for (area in size) t += size[area]; print t}' $(BUILD)/$(1).map); \
	  echo "$(1): $$size byte di codice"; \
	  if [ $$size -gt $$(($(4) - 0x4018)) ]; then echo "il codice arriva sulle variabili, a $(4)" >&2; exit 1; fi; \
	  end=$$(awk '$$2 == "s__HEAP" {print $$1}' $(BUILD)/$(1).map); stack=$$(($(STACK_TOP) - 0x$$end)); \
	  echo "e $$stack byte per la pila"; \
	  if [ $$stack -lt $(STACK) ]; then echo "alla pila restano meno di $(STACK) byte" >&2; exit 1; fi; \
	  late=$$(awk '$$1 ~ /^0000[89AB]/ && $$2 ~ /^_/ {print $$2}' $(BUILD)/$(1).map); \
	  if [ -n "$$late" ]; then echo "routine fuori dalla pagina 1, da aggiungere a RUNTIME:" $$late >&2; exit 1; fi; \
	  far=$$(awk '/^_DATA /{n = $$5; sub(/\..*/, "", n); print n + 0; exit}' $(BUILD)/$(1).map); \
	  echo "e $$far dei 16384 del banco lontano"; [ $$far -le 16384 ] || { echo "il codice lontano è troppo" >&2; exit 1; }
	makebin -s 0x30000 $(BUILD)/$(1).ihx $(BUILD)/$(1).bin
	@{ tail -c +16385 $(BUILD)/$(1).bin | head -c 49152; tail -c +163841 $(BUILD)/$(1).bin | head -c 16384; } > $(BUILD)/dinoshark-$(1).rom
endef

.PHONY: assets game play game-check core core-check test
.DEFAULT_GOAL := game

# I disegni, dagli stessi file dell'Amiga: i banchi dei dati e le costanti che dicono dove sono.
assets:
	@mkdir -p $(BUILD)/assets
	cargo run -q --release --locked --offline --manifest-path artgen/Cargo.toml -- $(BUILD)/assets

# 512 KB: i quattro banchi del codice e poi i dati.
ROM := $(BUILD)/dinoshark.rom
game: assets
	$(call RUST_ROM,game,,start game cast sound,0xD800,start.load)
	@cat $(BUILD)/dinoshark-game.rom $(BUILD)/assets/data.bin > $(BUILD)/all.bin
	@size=$$(($$(wc -c < $(BUILD)/all.bin))); [ $$size -le 524288 ] || { echo "la ROM è di $$size byte" >&2; exit 1; }; \
	  { cat $(BUILD)/all.bin; head -c $$((524288 - size)) /dev/zero | LC_ALL=C tr '\0' '\377'; } > $(ROM)
	@echo "$(ROM) è pronta"

play: game
	$(OPENMSX) -machine $(MACHINE) -carta $(ROM) -romtype ASCII16

# $(1) il nome della prova, $(2) quante volte alzare la difficoltà, $(3) la macchina.
GAME_RUN = $(SILENT) RUN=$(1) HARDER=$(2) $(OPENMSX) -machine $(3) -carta $(ROM) -romtype ASCII16 -script tools/game.tcl
DAYS := easy normal hard fifty cartridge plain
game-check: game
	@mkdir -p $(BUILD)/shots
	@$(call GAME_RUN,easy,0,$(MACHINE)) & $(call GAME_RUN,normal,1,$(MACHINE)) & $(call GAME_RUN,hard,2,$(MACHINE)) & \
	$(call GAME_RUN,fifty,0,$(MACHINE_50)) & $(call GAME_RUN,cartridge,0,$(MACHINE_88)) & \
	$(call GAME_RUN,plain,0,$(MACHINE_PSG)) & $(call GAME_RUN,refused,0,$(MACHINE_V9958)) & wait
	@for day in $(DAYS); do echo "== $$day"; cat $(BUILD)/$$day.txt; done; echo "== refused"; cat $(BUILD)/refused.txt
	@for day in $(DAYS); do grep -q "^muto: volume 0$$" $(BUILD)/$$day.txt && grep -q "^di nuovo il titolo" $(BUILD)/$$day.txt || { echo "$$day non va" >&2; exit 1; }; done
	@grep -q "^modo testo 1, titoli 0" $(BUILD)/refused.txt

core:
	$(call RUST_ROM,core,--features core-check,start,0xD000,start.load)
	@head -c 65536 /dev/zero | LC_ALL=C tr '\0' '\377' >> $(BUILD)/dinoshark-core.rom

# L'impronta della partita, la stessa della sonda dell'Amiga (amiga/probe).
FINGERPRINT := e7043148
core-check: core
	@mkdir -p $(BUILD)/shots
	@$(SILENT) CORE=core $(OPENMSX) -machine $(MACHINE) -carta $(BUILD)/dinoshark-core.rom -romtype ASCII16 -script tools/core.tcl & \
	$(SILENT) CORE=core-refused $(OPENMSX) -machine $(MACHINE_V9958) -carta $(BUILD)/dinoshark-core.rom -romtype ASCII16 -script tools/core.tcl & wait
	@cat $(BUILD)/core.txt $(BUILD)/core-refused.txt
	@grep -q "^fingerprint $(FINGERPRINT), 1200 ticks, played" $(BUILD)/core.txt
	@grep -q "text mode 1" $(BUILD)/core-refused.txt && grep -q "^no game: 0 ticks" $(BUILD)/core-refused.txt

test:
	cd game && cargo test --offline --locked
	cd artgen && cargo test --offline --locked
