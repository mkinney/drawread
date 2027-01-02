#!/usr/bin/env bash
# All that has to hold before a release, and the files of it. It publishes nothing: .github/workflows/release.yml does, after this.
#
#     bash release.sh v1.2.3    for this tag, which may not be there yet: the commit has to be on main (git fetch first)
#     bash release.sh           a dry run for the version in Cargo.toml: the commit may be anywhere
#
# What comes out is in target/to-release: the packed crate, its SHA-256 and the text of the release.
# It needs what ./check.sh needs, and the target wasm32-unknown-unknown.
# Provenance: original code.
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
# Bytes of the packed crate. With the tests in it, it had 2.6 MB; without them it has 0.35 MB.
most=1000000
out=target/to-release
try=target/try-release

stop() {
  echo "NO RELEASE: $*" >&2
  exit 1
}
well() { echo "ok      $*"; }

case "$#:${1:-}" in
  0:) tag= ;;
  1:v[0-9]*) tag=$1 ;;
  *)
    sed -n '4,5p' "$0"
    exit 2
    ;;
esac

id=$(cargo pkgid --locked --offline 2>/dev/null || cargo pkgid --locked)
version=${id##*[#@]}
[ -n "$version" ] || stop "Cargo.toml has no version"
if [ -n "$tag" ]; then
  [ "$tag" = "v$version" ] || stop "the tag is $tag, and the version in Cargo.toml is $version"
  well "the tag $tag is the version in Cargo.toml"
else
  well "a dry run for the version $version"
fi

rm -rf "$out" "$try"
mkdir -p "$out" "$try/project/src"

# The section `## VERSION` or `## VERSION (date)`, up to the next one, without the empty lines at its head.
awk -v version="$version" '
  /^## / { inside = ($2 == version); next }
  inside && (some || NF) { some = 1; print }
' CHANGELOG.md >"$out/notes.md"
[ -s "$out/notes.md" ] || stop "CHANGELOG.md has no section \"## $version\", or nothing is in it"
well "CHANGELOG.md has a section for $version"

if [ -n "$tag" ]; then
  git merge-base --is-ancestor HEAD refs/remotes/origin/main || stop "this commit is not on origin/main"
  if at=$(git rev-parse --quiet --verify "refs/tags/$tag^{commit}"); then
    [ "$at" = "$(git rev-parse HEAD)" ] || stop "the tag $tag is already there, on another commit"
  fi
  [ -z "$(git status --porcelain)" ] || stop "there are changes that are not in the commit"
  well "the commit is on main"
fi

# Before the long check, as it takes seconds.
cargo package --locked --target-dir target || stop "cargo package is red"
crate=drawread-$version.crate
cp "target/package/$crate" "$out/"
size=$(($(wc -c <"$out/$crate")))
[ "$size" -le "$most" ] || stop "$crate has $size bytes, and $most are the most: has something of the tests slipped in?"
well "$crate has $size bytes, of $most at most"

./check.sh || stop "./check.sh is red"

# A stranger's project: the packed crate is its only dependency. Python opens the picture, so that no crate has to. The crate lies
# beside the project, not in it: in it, cargo takes it for a part of the project and wants its dev-dependencies too.
tar -xzf "$out/$crate" -C "$try"
cat >"$try/project/Cargo.toml" <<END
[package]
name = "try-release"
version = "0.0.0"
edition = "2024"

[dependencies]
drawread = { path = "../drawread-$version" }

[workspace]
END
python3 -I - docs/example.png "$try/project/src" <<'END'
import struct, sys, zlib

data = open(sys.argv[1], "rb").read()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "no PNG"
at, parts = 8, {}
while at < len(data):
    size, kind = struct.unpack(">I4s", data[at:at + 8])
    parts[kind] = parts.get(kind, b"") + data[at + 8:at + 8 + size]
    at += size + 12
w, h, *kind = struct.unpack(">IIBBBBB", parts[b"IHDR"])
assert kind == [8, 0, 0, 0, 0], "only 8 bits of grey, row by row, are read here"
across, _, unit = struct.unpack(">IIB", parts[b"pHYs"])
assert unit == 1, "the picture does not say how many pixels go on an inch"
raw = zlib.decompress(parts[b"IDAT"])
assert len(raw) == h * (w + 1)
before, grey = bytes(w), bytearray()
for y in range(h):
    how, row = raw[y * (w + 1)], bytearray(raw[y * (w + 1) + 1:(y + 1) * (w + 1)])
    for x in range(w):
        a, b, c = row[x - 1] if x else 0, before[x], before[x - 1] if x else 0
        near = min((abs(b - c), 0, a), (abs(a - c), 1, b), (abs(a + b - 2 * c), 2, c))[2]
        row[x] = (row[x] + (0, a, b, (a + b) // 2, near)[how]) & 255
    grey += row
    before = row
with open(sys.argv[2] + "/grey.bin", "wb") as file:
    file.write(grey)
with open(sys.argv[2] + "/size.rs", "w") as file:
    file.write(f"const W: usize = {w};\nconst H: usize = {h};\nconst DPI: f64 = {across * 0.0254!r};\n")
END
cat >"$try/project/src/main.rs" <<'END'
use drawread::{Page, Picture, Reader};
use std::process::ExitCode;

include!("size.rs");
static GREY: &[u8] = include_bytes!("grey.bin");
/// What docs/example.png says.
const SAYS: [&str; 10] = [
    "4X Ø.281 THRU", "Ø.875 THRU", "1.750", "2.750", "1.250", ".500", "3.500", ".500", "1.750", "4.500",
];

fn main() -> ExitCode {
    let step = 72.0 / DPI;
    let to_page = [step, 0.0, 0.0, step, step / 2.0, step / 2.0];
    let page = Page {
        width: W as f64 * step,
        height: H as f64 * step,
        pictures: vec![Picture { w: W, h: H, grey: GREY.to_vec(), to_page }],
        ..Page::default()
    };
    let Some(reader) = Reader::new() else {
        println!("the numbers of the crate are broken");
        return ExitCode::FAILURE;
    };
    let mut texts = match reader.read(&page) {
        Ok(answer) => answer.texts,
        Err(why) => {
            println!("the page is refused: {why:?}");
            return ExitCode::FAILURE;
        }
    };
    let mut well = true;
    for says in SAYS {
        match texts.iter().position(|text| text.letters == says) {
            Some(at) => {
                let text = texts.remove(at);
                println!("{says}{}", if text.is_sure() { "" } else { " ?" });
            }
            None => {
                println!("MISSING: {says}");
                well = false;
            }
        }
    }
    // The rest are scraps of circles and lines: none of them may look sure.
    for text in texts.iter().filter(|text| text.is_sure()) {
        println!("WRONG WITHOUT A MARK: {}", text.letters);
        well = false;
    }
    if well { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
END
in_try() { cargo "$1" --release --offline --manifest-path "$try/project/Cargo.toml" --target-dir "$try/target" "${@:2}"; }
in_try run || stop "the packed crate does not read docs/example.png right in an empty project"
[ "$(grep -c '^\[\[package\]\]' "$try/project/Cargo.lock")" = 2 ] || stop "the packed crate brings other crates with it"
well "the packed crate, alone in an empty project, reads docs/example.png right"
in_try build --target wasm32-unknown-unknown || stop "the packed crate does not build for wasm32-unknown-unknown"
well "it builds for wasm32-unknown-unknown"

if command -v sha256sum >/dev/null; then sum=(sha256sum); else sum=(shasum -a 256); fi
(cd "$out" && "${sum[@]}" "$crate" >"$crate.sha256" && cat "$crate.sha256")
echo "All is well: $out"
