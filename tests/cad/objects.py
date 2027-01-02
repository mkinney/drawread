"""The objects of a PDF and its words: what stands in the file, before it is a page (pdf.py). Only what CAD programs write: objects that
stand open in the file, and streams that are plain or Flate. Anything else ends with a word about it.

Provenance: original code after ISO 32000-1 (7.2 to 7.5), no packages.
"""

import dataclasses
import re
import zlib

MOST = 64_000_000  # bytes of one unpacked stream
SPACE = b"\0\t\n\f\r "
TOKEN = re.compile(rb"[\0\t\n\f\r ]*(?:%[^\r\n]*[\r\n]+[\0\t\n\f\r ]*)*(<<|>>|[\[\]{}]|/[^\0\t\n\f\r ()<>\[\]{}/%]*|\(|<|[^\0\t\n\f\r ()<>\[\]{}/%]+)")
ESCAPES = {b"n": b"\n", b"r": b"\r", b"t": b"\t", b"b": b"\b", b"f": b"\f"}


class Unread(Exception):
    """The file has something that is not read here."""


class Name(str):
    pass


class Word(str):
    pass


@dataclasses.dataclass(frozen=True)
class Ref:
    number: int


class Tokens:
    """The words of a file or of a content stream."""

    def __init__(self, data, at=0):
        self.data, self.at = data, at

    def next(self):
        m = TOKEN.match(self.data, self.at)
        if not m:
            return None
        self.at, word = m.end(), m[1]
        if word == b"(":
            return self.text()
        if word == b"<":
            end = self.data.index(b">", self.at)
            digits = bytes(c for c in self.data[self.at:end] if c not in SPACE)
            self.at = end + 1
            return bytes.fromhex((digits + b"0" * (len(digits) % 2)).decode("latin1"))
        if word == b"<<":
            out, key = {}, self.next()
            while key != ">>":
                if key is None:
                    raise Unread("a table without an end")
                out[key], key = self.value(), self.next()
            return out
        if word == b"[":
            out, one = [], self.value()
            while one != "]":
                if one is None:
                    raise Unread("a list without an end")
                out.append(one)
                one = self.value()
            return out
        if word[:1] == b"/":
            return Name(word[1:].decode("latin1"))
        try:
            return float(word)
        except ValueError:
            return Word(word.decode("latin1"))

    def value(self):
        one = self.next()
        if isinstance(one, float) and one.is_integer():
            m = re.compile(rb"\s+\d+\s+R\b").match(self.data, self.at)
            if m:
                self.at = m.end()
                return Ref(int(one))
        return one

    def text(self):
        out, deep = bytearray(), 1
        while True:
            c = self.data[self.at:self.at + 1]
            self.at += 1
            if c == b"":
                raise Unread("a text without an end")
            if c == b"\\":
                m = re.compile(rb"[0-7]{1,3}|\r\n|.", re.S).match(self.data, self.at)
                self.at, word = m.end(), m[0]
                if word[:1].isdigit() and word[:1] < b"8":
                    out.append(int(word, 8) & 255)
                elif word not in (b"\r\n", b"\n", b"\r"):
                    out += ESCAPES.get(word, word)
                continue
            deep += (c == b"(") - (c == b")")
            if not deep:
                return bytes(out)
            out += c


class File:
    def __init__(self, data):
        self.data, self.objects = data, {}
        for m in re.finditer(rb"(?:^|[\r\n])(\d+) 0 obj\b", data):
            self.objects[int(m[1])] = m.end()
        if b"/Encrypt" in data or b"/ObjStm" in data:
            raise Unread("the file is locked, or its objects are packed")

    def get(self, one):
        """What a reference leads to."""
        for _ in range(8):
            if not isinstance(one, Ref):
                return one
            if one.number not in self.objects:
                raise Unread(f"object {one.number} is missing")
            one = Tokens(self.data, self.objects[one.number]).value()
        raise Unread("references in a ring")

    def stream(self, ref):
        """The bytes of a stream, unpacked."""
        words = Tokens(self.data, self.objects[ref.number])
        head = words.value()
        at = self.data.index(b"stream", words.at) + 6
        at += 2 if self.data[at:at + 2] == b"\r\n" else 1
        raw = self.data[at:at + int(self.get(head["Length"]))]
        packed = self.get(head.get("Filter"))
        packed = packed if isinstance(packed, list) else [packed] if packed else []
        how = self.get(head.get("DecodeParms"))
        how = [self.get(h) for h in how] if isinstance(how, list) else [how]
        if packed and packed != ["FlateDecode"] or any(isinstance(h, dict) and h.get("Predictor", 1) != 1 for h in how):
            raise Unread(f"a stream packed as {packed}, {how}")
        if not packed:
            return raw
        worker = zlib.decompressobj()
        out = worker.decompress(raw, MOST)
        if worker.unconsumed_tail:
            raise Unread("a stream that is too long")
        return out

    def page(self):
        pages = [o for o in (self.get(Ref(n)) for n in self.objects) if isinstance(o, dict) and o.get("Type") == "Page"]
        if len(pages) != 1:
            raise Unread(f"{len(pages)} pages")
        page = pages[0]
        above = self.get(page.get("Parent")) or {}
        return {name: above[name] for name in ("MediaBox", "Resources", "Rotate") if name in above} | page
