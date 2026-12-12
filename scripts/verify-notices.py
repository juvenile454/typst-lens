#!/usr/bin/env python3
"""Verify the third-party notice bundle of a typst-lens source tree or release directory.

Usage:
    python3 scripts/verify-notices.py --dir <TARGET_DIR> [--require-openssl]

Checks inside <TARGET_DIR>:
  * LICENSE, NOTICE and THIRD_PARTY_NOTICES.md exist and are non-empty.
  * The verbatim `typst-assets 0.15.1` NOTICE block inside THIRD_PARTY_NOTICES.md
    (between the BEGIN/END VERBATIM markers) has the expected SHA-256.
  * The verbatim `hayagriva 0.10.1` NOTICE block has the expected SHA-256.
  * Required attribution and license markers are present in NOTICE and
    THIRD_PARTY_NOTICES.md (Libertinus OFL, Foxit/PDFium, NewCM10-Regular
    GPL+FE+DE, DejaVu, CC0 ICC, WHATWG, W3C, Hayagriva CC BY-SA 3.0,
    option-ext MPL-2.0, crate inventory).
  * With --require-openssl: the OpenSSL / openssl-src Apache-2.0 section and
    its verbatim license block (expected SHA-256).

Exit status: 0 if every check passes, 1 otherwise (all failures are listed).
Pure Python 3 standard library only.
"""

import argparse
import hashlib
import os
import re
import sys

TYPST_ASSETS_SHA256 = "80ac46fb7d70f1c30bf0c14d3408e6a6f0f9cc9997a00b592aa0d2c8a5243a9d"
HAYAGRIVA_NOTICE_SHA256 = "c55d71b6d0b06bd6df5c0be804707430b8317550a6ec8ad8b140f2a0d0d798bc"
OPENSSL_LICENSE_SHA256 = "7d5450cb2d142651b8afa315b5f238efc805dad827d91ba367d8516bc9d49e7a"

TYPST_ASSETS_BEGIN = "<!-- BEGIN VERBATIM typst-assets-0.15.1 NOTICE -->"
TYPST_ASSETS_END = "<!-- END VERBATIM typst-assets-0.15.1 NOTICE -->"
HAYAGRIVA_BEGIN = "<!-- BEGIN VERBATIM hayagriva-0.10.1 NOTICE -->"
HAYAGRIVA_END = "<!-- END VERBATIM hayagriva-0.10.1 NOTICE -->"
OPENSSL_BEGIN = "<!-- BEGIN VERBATIM openssl-src-300.6.1+3.6.3 openssl/LICENSE.txt -->"
OPENSSL_END = "<!-- END VERBATIM openssl-src-300.6.1+3.6.3 openssl/LICENSE.txt -->"

REQUIRED_FILES = ("LICENSE", "NOTICE", "THIRD_PARTY_NOTICES.md")


def read_bytes(path):
    with open(path, "rb") as fh:
        return fh.read()


def extract_block(data, begin, end):
    """Return the bytes between the BEGIN marker line and the END marker line.

    The block starts right after the newline that ends the BEGIN marker line and
    stops right before the END marker (which must start a line). Returns None if
    a marker is missing, or if either occurs more than once.
    """
    b = begin.encode("utf-8")
    e = end.encode("utf-8")
    if data.count(b) != 1 or data.count(e) != 1:
        return None
    start = data.index(b) + len(b)
    # BEGIN marker must be on its own line: skip the line terminator
    if data[start:start + 2] == b"\r\n":
        start += 2
    elif data[start:start + 1] == b"\n":
        start += 1
    else:
        return None
    stop = data.index(e)
    if stop < start:
        return None
    if stop > 0 and data[stop - 1:stop] != b"\n":
        return None  # END marker must start a line
    return data[start:stop]


def sha256_hex(data):
    return hashlib.sha256(data).hexdigest()


def block_hash_ok(block):
    """Return the set of acceptable digests: exact bytes, or CRLF-normalised bytes."""
    return {sha256_hex(block), sha256_hex(block.replace(b"\r\n", b"\n"))}


def has(text, pattern, flags=re.IGNORECASE | re.DOTALL):
    return re.search(pattern, text, flags) is not None


def main(argv=None):
    ap = argparse.ArgumentParser(
        prog="verify-notices.py",
        description="Verify typst-lens LICENSE / NOTICE / THIRD_PARTY_NOTICES.md bundle.",
    )
    ap.add_argument("--dir", required=True, help="directory containing LICENSE, NOTICE and THIRD_PARTY_NOTICES.md")
    ap.add_argument("--require-openssl", action="store_true",
                    help="also require the vendored OpenSSL (openssl-src, Apache-2.0) section")
    args = ap.parse_args(argv)

    failures = []
    passed = []

    def check(ok, label, detail=""):
        if ok:
            passed.append(label)
        else:
            failures.append(label + (": " + detail if detail else ""))

    target = args.dir
    if not os.path.isdir(target):
        print("FAIL: --dir %r is not a directory" % target, file=sys.stderr)
        return 1

    # 1. required files ----------------------------------------------------
    raw = {}
    for name in REQUIRED_FILES:
        path = os.path.join(target, name)
        if not os.path.isfile(path):
            check(False, "file %s exists" % name, "missing (%s)" % path)
            continue
        data = read_bytes(path)
        if not data.strip():
            check(False, "file %s is non-empty" % name, "file is empty")
            continue
        raw[name] = data
        check(True, "file %s exists and is non-empty" % name)

    def text_of(name):
        return raw[name].decode("utf-8", errors="replace") if name in raw else ""

    notice = text_of("NOTICE")
    third = text_of("THIRD_PARTY_NOTICES.md")
    both = notice + "\n" + third

    if "LICENSE" in raw:
        check(has(text_of("LICENSE"), r"Apache License\s+Version 2\.0"), "LICENSE is the Apache License 2.0",
              "text 'Apache License Version 2.0' not found")

    # 2. verbatim blocks ---------------------------------------------------
    if "THIRD_PARTY_NOTICES.md" in raw:
        tp = raw["THIRD_PARTY_NOTICES.md"]
        for label, begin, end, expected in (
            ("typst-assets 0.15.1 NOTICE (verbatim)", TYPST_ASSETS_BEGIN, TYPST_ASSETS_END, TYPST_ASSETS_SHA256),
            ("hayagriva 0.10.1 NOTICE (verbatim)", HAYAGRIVA_BEGIN, HAYAGRIVA_END, HAYAGRIVA_NOTICE_SHA256),
        ):
            block = extract_block(tp, begin, end)
            if block is None:
                check(False, "THIRD_PARTY_NOTICES.md contains the %s block" % label,
                      "BEGIN/END marker missing, duplicated or misplaced")
            else:
                got = sha256_hex(block)
                check(expected in block_hash_ok(block), "SHA-256 of the %s block" % label,
                      "expected %s, got %s" % (expected, got))
        if args.require_openssl:
            block = extract_block(tp, OPENSSL_BEGIN, OPENSSL_END)
            if block is None:
                check(False, "THIRD_PARTY_NOTICES.md contains the OpenSSL LICENSE.txt block",
                      "BEGIN/END marker missing, duplicated or misplaced")
            else:
                got = sha256_hex(block)
                check(OPENSSL_LICENSE_SHA256 in block_hash_ok(block),
                      "SHA-256 of the openssl-src 300.6.1+3.6.3 LICENSE.txt block",
                      "expected %s, got %s" % (OPENSSL_LICENSE_SHA256, got))

    # 3. NOTICE <-> THIRD_PARTY_NOTICES.md pointer ------------------------------
    if "NOTICE" in raw:
        check("THIRD_PARTY_NOTICES.md" in notice, "NOTICE points to THIRD_PARTY_NOTICES.md")

    # 4. attribution markers -------------------------------------------------
    if "NOTICE" in raw and "THIRD_PARTY_NOTICES.md" in raw:
        # Libertinus OFL 1.1
        check(has(notice, r"Libertinus") and has(notice, r"SIL Open Font License,?\s+Version\s+1\.1")
              and has(notice, r"Copyright\s+(\(c\)|©)\s*2012-2024\s+The\s+Libertinus\s+Project\s+Authors"),
              "NOTICE: Libertinus Serif, SIL OFL 1.1 and copyright")
        check(has(third, r"Libertinus") and has(third, r"SIL OPEN FONT LICENSE Version 1\.1", 0),
              "THIRD_PARTY_NOTICES.md: Libertinus / SIL OFL 1.1 text")
        # Foxit / PDFium
        check(has(notice, r"Foxit") and has(notice, r"PDFium\s+Authors") and has(notice, r"BSD[ -]3"),
              "NOTICE: Foxit fonts, PDFium Authors copyright, BSD 3-Clause")
        check(has(third, r"Copyright 2014 PDFium Authors", 0)
              and has(third, r"Redistributions in binary form must reproduce", 0)
              and has(third, r"THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS", 0),
              "THIRD_PARTY_NOTICES.md: Foxit/PDFium copyright and BSD-3 conditions/disclaimer")
        # NewCM10-Regular
        check(has(notice, r"NewCM10-Regular")
              and has(notice, r"GNU\s+General\s+Public\s+License\s+version\s+3\s+or\s+later")
              and has(notice, r"Font\s+Exception")
              and has(notice, r"Distribution\s+Exception")
              and has(notice, r"INSTEAD"),
              "NOTICE: NewCM10-Regular is GPL v3+ with Font Exception and Distribution Exception INSTEAD of GUST")
        check(not has(notice, r"additionally\s+carr(?:y|ies)\s+(?:the\s+)?GNU\s+(?:GPL|General)"),
              "NOTICE does not claim that NewCM10-Regular 'additionally carries' the GNU GPL")
        check(has(third, r"NewCM10-Regular", 0) and has(third, r"Font Exception \(FE\)", 0)
              and has(third, r"Distribution Exception \(DE\)", 0),
              "THIRD_PARTY_NOTICES.md: NewCM10-Regular GPL3+ FE + DE text")
        check(has(notice, r"GUST\s+Font\s+License") and has(third, r"GUST Font License", 0),
              "NOTICE and THIRD_PARTY_NOTICES.md: GUST Font License")
        # DejaVu / Bitstream / Arev
        check(has(notice, r"DejaVu") and has(notice, r"Bitstream") and has(notice, r"Arev"),
              "NOTICE: DejaVu / Bitstream Vera / Arev")
        check(has(third, r"Bitstream Vera", 0) and has(third, r"Arev", 0) and has(third, r"Bitstream, Inc\.", 0),
              "THIRD_PARTY_NOTICES.md: DejaVu / Bitstream Vera / Arev text")
        # CC0 ICC profiles, WHATWG, W3C
        check(has(notice, r"ICC") and has(notice, r"Creative\s+Commons\s+Zero"),
              "NOTICE: ICC profiles under CC0")
        check(has(third, r"Creative Commons Zero v1\.0 Universal", 0) and has(third, r"CC0 1\.0 Universal", 0),
              "THIRD_PARTY_NOTICES.md: CC0 1.0 text")
        check(has(notice, r"WHATWG") and has(notice, r"Attribution\s+4\.0") and has(notice, r"BSD\s+3-Clause"),
              "NOTICE: WHATWG data under CC BY 4.0 / BSD-3-Clause")
        check(has(third, r"WHATWG", 0) and has(third, r"Creative Commons Attribution 4\.0 International", 0),
              "THIRD_PARTY_NOTICES.md: WHATWG / CC BY 4.0 text")
        check(has(notice, r"W3C\s+Document\s+License") and has(third, r"W3C Document license", 0),
              "NOTICE and THIRD_PARTY_NOTICES.md: W3C Document License")
        # Hayagriva
        check(has(notice, r"hayagriva\s+0\.10\.1") and has(notice, r"CC\s+BY-SA\s+3\.0")
              and "https://creativecommons.org/licenses/by-sa/3.0/" in notice
              and has(notice, r"CSL\s+citation\s+styles") and has(notice, r"locales"),
              "NOTICE: hayagriva 0.10.1 CSL styles/locales under CC BY-SA 3.0")
        check(has(third, r"Creative Commons BY-SA 3\.0 DEED License", 0)
              and has(third, r"hayagriva 0\.10\.1", 0)
              and has(third, r"Attribution-ShareAlike 3\.0", 0),
              "THIRD_PARTY_NOTICES.md: hayagriva CC BY-SA 3.0 attribution")
        # option-ext MPL-2.0
        check(has(notice, r"option-ext") and has(notice, r"MPL-2\.0"),
              "NOTICE: option-ext under MPL-2.0")
        check(has(third, r"option-ext", 0) and has(third, r"Mozilla Public License Version 2\.0", 0)
              and has(third, r"Source Code Form is subject to the terms of the Mozilla Public", 0),
              "THIRD_PARTY_NOTICES.md: option-ext MPL-2.0 text")
        # other embedded data crates and typst
        check(has(notice, r"Typst") and has(notice, r"0\.15\.1") and has(notice, r"typst-assets"),
              "NOTICE: Typst 0.15.1 and typst-assets attribution")
        check(has(notice, r"codespan-reporting") and has(notice, r"hypher") and has(notice, r"two-face")
              and has(notice, r"syntect") and has(notice, r"icu_"),
              "NOTICE: codespan-reporting and embedded data crates (hypher, two-face/syntect, icu_*_data)")
        # crate inventory
        check(has(third, r"^## 4\. Embedded Data & Transitive Rust Dependency Inventory", re.MULTILINE)
              and has(third, r"\| `hypher` \| 0\.1\.8 \|", 0) and has(third, r"\| `option-ext` \| 0\.2\.0 \|", 0)
              and has(third, r"\| `icu_properties_data` \| 2\.\d+\.\d+ \|", 0)
              and has(third, r"\| `syntect` \| 5\.3\.0 \|", 0) and has(third, r"\| `two-face` \| 0\.4\.5 \|", 0),
              "THIRD_PARTY_NOTICES.md: crate inventory section with embedded data crates")
        check(has(third, r"codespan-reporting", 0) and has(third, r"Linux default build", 0),
              "THIRD_PARTY_NOTICES.md: inventory lists codespan-reporting and the Linux default build group")
        # OpenSSL
        if args.require_openssl:
            check(has(notice, r"openssl-src") and has(notice, r"OpenSSL") and has(notice, r"vendor-openssl")
                  and has(notice, r"Apache\s+License,\s+Version\s+2\.0"),
                  "NOTICE: vendored OpenSSL (openssl-src, vendor-openssl, Apache-2.0)")
            check(has(third, r"^## 3\. Vendored OpenSSL", re.MULTILINE)
                  and has(third, r"openssl-src 300\.6\.1\+3\.6\.3", 0)
                  and has(third, r"OpenSSL 3\.6\.3", 0)
                  and has(third, r"Apache License\s+Version 2\.0", 0),
                  "THIRD_PARTY_NOTICES.md: vendored OpenSSL section (openssl-src, OpenSSL 3.6.3, Apache-2.0)")

    if failures:
        print("verify-notices: FAILED (%d problem(s), %d check(s) passed) in %s" % (len(failures), len(passed), target))
        for f in failures:
            print("  - " + f)
        return 1
    print("verify-notices: OK (%d checks passed%s) in %s" % (
        len(passed), ", OpenSSL required" if args.require_openssl else "", target))
    return 0


if __name__ == "__main__":
    sys.exit(main())
