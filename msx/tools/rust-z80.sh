#!/bin/zsh
# Il compilatore Rust per lo Z80, per le ROM di msx/Makefile: il Rust ufficiale non ha lo Z80.
#
#   tools/rust-z80.sh [cartella]      (di suo ~/.cache/hirahira/rust-z80, dove guarda il Makefile)
#
# Viene da HiraHira, e la cartella è la stessa: chi ha già preparato quel progetto non scarica niente.
# Scarica la nostra compilazione di rust-z80 (llvm-z80/rust-z80, MIT o Apache-2.0), per un Mac con Apple
# silicon o per Linux x86-64, dalle release di blue-noah/rust-z80-builds, e ne controlla lo SHA-256.
# Nella cartella mette:
#
#   bin/rustc, lib/        il compilatore e la libreria core per z80-unknown-none-elf
#   bin/elf2rel            dagli oggetti di LLVM a quelli del linker di SDCC
#   bin/llvm-ar            e lib/z80/z80_rt.lib, l'aritmetica che il compilatore chiama
#
# Una release nuova si accetta solo se `make core-check` ritrova l'impronta della partita di riferimento:
# llvm-z80 ha errori di compilazione ancora aperti (#179, #183).
set -eu

tag=09f8570-r1
case $(uname -sm) in
    "Darwin arm64")
        host=aarch64-apple-darwin
        sha256=df074310119e0639fe8d092a4c97209e119501b377f3dbf10dd60abafafd36af
        ;;
    "Linux x86_64")
        host=x86_64-unknown-linux-gnu
        sha256=0bdbe58b8a228a46392e0edac140b9e0b3bee4dc1c4913f1bf56004622aeafda
        ;;
    *)
        print -u2 "rust-z80.sh: solo per un Mac con Apple silicon o Linux x86-64"
        exit 1
        ;;
esac

folder=${1:-$HOME/.cache/hirahira/rust-z80}
folder=${folder:A}
if [[ -f $folder/release && $(<$folder/release) == $tag ]]; then
    print "rust-z80 $tag è già in $folder"
    exit 0
fi

mkdir -p $folder
new=$(mktemp -d $folder/new.XXXXXX)
trap 'rm -rf $new' EXIT
name=rust-z80-${tag%-r*}-$host
curl -fsSL --retry 3 -o $new/$name.tar.xz \
    https://github.com/blue-noah/rust-z80-builds/releases/download/$tag/$name.tar.xz
print "$sha256  $new/$name.tar.xz" | shasum -a 256 -c -
tar -xJf $new/$name.tar.xz -C $new
rm -rf $folder/{bin,lib,licenses,commit,release}
mv $new/$name/* $folder/
print $tag > $folder/release
print "rust-z80 $tag è in $folder"
# Ogni compilazione dice la stessa versione: Cargo mescolerebbe gli oggetti di due diverse.
print "prima del prossimo make cancella msx/build: gli oggetti vecchi non vanno con un compilatore nuovo"
