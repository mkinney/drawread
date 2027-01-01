"""Downloads one file for the build, and tries again when the server or the connection fails for a moment.

Tried again: an answer 5xx, a connection that is refused, lost or silent, and a file that ends too early. Not tried
again: every other answer (404 stays 404) and a certificate that is not right. Whoever calls this checks the sum of the
file: a wrong sum is never a reason to try again. Original code, from the documentation of Python's urllib and http.client.
Usage: python3 -I tests/signs/download.py <address> <file>
"""

import http.client
import pathlib
import ssl
import sys
import time
import urllib.error
import urllib.request

PAUSES = (2, 6, 18, 54)  # seconds before the second, third, fourth and fifth try
SECONDS = 180  # for one file, all tries and pauses together
SILENT = 30  # seconds without a byte
MAX_BYTES = 256 * 1024 * 1024
CHUNK = 64 * 1024


def once(url, most, until, clock):
    """The bytes of one try, at most `most` + 1 of them, so that the caller sees when there are more."""
    data = bytearray()
    with urllib.request.urlopen(url, timeout=max(1, min(SILENT, until - clock()))) as answer:
        size = answer.headers.get("Content-Length")
        while len(data) <= most and (part := answer.read1(min(CHUNK, most + 1 - len(data)))):
            data += part
            if clock() > until:
                raise TimeoutError("the time is over")
    # http.client says nothing when a file with a known length ends too early.
    if len(data) <= most and size and size.isdecimal() and len(data) < int(size):
        raise ConnectionError(f"only {len(data)} of {size} bytes came")
    return bytes(data)


def passing(error):
    """Can this be over in a moment?"""
    if isinstance(error, urllib.error.HTTPError):
        return error.code >= 500
    reason = getattr(error, "reason", error)
    return not isinstance(reason, ssl.SSLCertVerificationError)


def download(url, most=MAX_BYTES, sleep=time.sleep, clock=time.monotonic):
    """The bytes behind this address; ends the program with a clear message when they do not come."""
    until = clock() + SECONDS
    for tries, pause in enumerate((*PAUSES, None), 1):
        try:
            return once(url, most, until, clock)
        except (OSError, http.client.HTTPException) as error:  # URLError, HTTPError and time-outs are OSErrors
            if not passing(error) or pause is None or clock() + pause >= until:
                sys.exit(f"{url}: not downloaded, tried {tries} time{'s' if tries > 1 else ''}: {error}")
            print(f"{url}: {error}; try {tries + 1} in {pause} s", file=sys.stderr, flush=True)
            sleep(pause)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: download.py <address> <file>")
    pathlib.Path(sys.argv[2]).write_bytes(download(sys.argv[1]))
