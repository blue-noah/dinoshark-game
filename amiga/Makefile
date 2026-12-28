# Dinoshark sull'Amiga 1200 AGA (ADR 0026). Per ora solo la sonda: il core così com'è, sul 68020.
#
#   make probe          compila la sonda e la gioca in Copperline sull'A1200 con il 68030
#   make probe-stock    la stessa partita sull'A1200 di serie, 68EC020 a 14 MHz
#
# Servono, come per HiraHira:
# - la nightly fissata in probe/rust-toolchain.toml, con rust-src;
# - il nostro llc corretto per il 68020 (LLC), perché quello di Rust 1.102 sbaglia il codice m68k;
# - podman o docker, per il collegatore GNU m68k e per vlink;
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
# Oltre questo tempo la sonda è bloccata: Copperline salva lo schermo ed esce.
PROBE_SECONDS ?= 600

PROBE := $(BUILD)/probe
PROBE_RELEASE := $(PROBE)/target/$(TARGET)/release

.PHONY: probe probe-stock probe-build clean

probe: probe-build
	"$(COPPERLINE)" $(KICKSTART) --config $(MACHINE) --noaudio --run-stack 16384 \
		--run $(PROBE)/dinoshark-probe \
		--screenshot-after $(PROBE_SECONDS) $(PROBE)/timeout.png --exit-on-return

probe-stock:
	$(MAKE) probe MACHINE=a1200-stock.toml

probe-build:
	@test -x "$(LLC)" || { echo "manca il nostro llc in $(LLC): vedi ADR 0026"; exit 1; }
	mkdir -p $(PROBE)
	cd probe && CARGO_TARGET_DIR="$(CURDIR)/$(PROBE)/target" \
		RUSTFLAGS="-C target-cpu=$(CPU) -C save-temps" \
		cargo build --release --target $(TARGET) -Z build-std=core,alloc,compiler_builtins \
			-Z build-std-features=compiler-builtins-mem
	"$(LLC)" $(LLC_FLAGS) -o $(PROBE)/probe.o \
		$(PROBE_RELEASE)/build/dinoshark_amiga_probe/*/out/*.rcgu.o.rcgu.bc
	"$(LLC)" $(LLC_FLAGS) -o $(PROBE)/builtins.o \
		$$(ls $(PROBE_RELEASE)/build/compiler_builtins/*/out/*.rcgu.bc | grep -v no-opt)
	$(CONTAINER) build -q -t $(RUST_IMAGE) probe
	$(CONTAINER) run --rm $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work $(RUST_IMAGE) \
		m68k-linux-gnu-ld -r -T probe/one-hunk.ld --gc-sections -e _start \
			-o $(PROBE)/probe.elf $(PROBE)/probe.o $(PROBE)/builtins.o
	$(CONTAINER) run --rm --platform linux/amd64 $(CONTAINER_USER) -v "$(CURDIR):/work" -w /work \
		$(VLINK_IMAGE) vlink -bamigahunk -Bstatic -s -o $(PROBE)/dinoshark-probe $(PROBE)/probe.elf

clean:
	rm -rf $(BUILD)
