# Third-Party Notices for typst-lens

`typst-lens` itself is licensed under the Apache License, Version 2.0 (see `LICENSE`). This file collects the third-party license texts, copyright notices and attributions that must accompany binary distributions of `typst-lens` 0.1.0. It is distributed together with `LICENSE` and `NOTICE` in source packages, in the release `.tar.xz` / `.zip` archives and in the GitHub Action installation directory, and is also available at the repository tag URL (`https://github.com/juvenile454/typst-lens/blob/v0.1.0/THIRD_PARTY_NOTICES.md`).

Everything below was derived from the exact crate sources that `Cargo.lock` pins (local Cargo registry cache, `index.crates.io`), not from memory. The integrity of the verbatim blocks is checked by `scripts/verify-notices.py` (SHA-256 of the bytes between the `BEGIN VERBATIM` / `END VERBATIM` markers).

## Contents

1. Verbatim `typst-assets 0.15.1` `NOTICE` (embedded fonts, ICC profiles, HTML/MathML data)
2. `hayagriva 0.10.1` NOTICE and CC BY-SA 3.0 CSL attribution (embedded citation styles and locales)
3. Vendored OpenSSL (`openssl-src` / OpenSSL 3.x, `--features vendor-openssl`)
4. Embedded Data & Transitive Rust Dependency Inventory (generated from `Cargo.lock`)

### Which parts apply to which build

| Build | What is embedded / linked |
|---|---|
| Default features (`embedded-fonts`) | All of sections 1, 2 and 4. The 31 font files of section 1 are only embedded with `embedded-fonts`; the ICC profiles, ICU segmentation data and HTML/MathML data of `typst-assets` are embedded in every build. |
| `--no-default-features` | Same as above without the 31 embedded font files. Sections 2 and 4 still apply. |
| `--features vendor-openssl` (static Linux musl release binaries) | Additionally OpenSSL 3.6.3 compiled from `openssl-src 300.6.1+3.6.3` (section 3). Default Linux builds link the system OpenSSL dynamically instead; it is not redistributed with `typst-lens`. |

## 1. `typst-assets 0.15.1` NOTICE (verbatim)

The block below is the complete, unmodified `NOTICE` file of `typst-assets 0.15.1` (1,552 lines, SHA-256 `80ac46fb7d70f1c30bf0c14d3408e6a6f0f9cc9997a00b592aa0d2c8a5243a9d`). It is placed in a code fence only so that Markdown renderers do not reflow it; the fence lines and the two marker lines are not part of the verbatim text. `typst-assets` is a dependency of `typst-kit`, `typst-library`, `typst-layout`, `typst-html` and others.

How the upstream notice maps to the files shipped in `typst-assets 0.15.1/files/`:

| Files | License (per the upstream NOTICE) |
|---|---|
| `fonts/LibertinusSerif-*.otf` (6 files) | SIL Open Font License 1.1; Copyright © 2012-2024 The Libertinus Project Authors, Reserved Font Names "Linux Libertine", "Biolinum", "STIX Fonts" |
| `fonts/NewCM*.otf` except `NewCM10-Regular.otf` (6 files) | GUST Font License 1.0 |
| `fonts/NewCM10-Regular.otf` | **Instead of** GUST: GNU GPL v3 or later plus Font Exception (FE) plus Distribution Exception (DE). This does not make `typst-lens` as a program GPL-licensed; the Font Exception / Distribution Exception govern documents and programs that embed or distribute the font. |
| `fonts/DejaVuSansMono*.ttf` (4 files) | Bitstream Vera / Arev / DejaVu Font Licenses |
| `fonts/Foxit*.pfb` (14 files) | Copyright 2014 PDFium Authors, BSD-3-Clause (copyright notice, conditions and disclaimer must be reproduced for binary distributions) |
| `icc/*-v4.icc` (`sGrey-v4.icc`, `sRGB-v4.icc`) | Creative Commons Zero v1.0 Universal |
| WHATWG-derived data in `html/data.rs` | CC BY 4.0 (text reproduced upstream) with BSD-3-Clause for portions incorporated into source code. Note: the upstream section heading says "Creative Commons Zero 4.0 International Public License", while the reproduced license text and the sentence below it say Creative Commons Attribution 4.0; the verbatim text below is authoritative. |
| W3C-derived data in `html/data.rs` and `mathml/data.rs` (WAI-ARIA 1.1 and Referrer Policy in `html/data.rs`; MathML Core in `mathml/data.rs`) | W3C Document License |

Not covered by an explicit entry in the upstream NOTICE (checked by searching the verbatim text): `files/icc/CMYK-to-XYZ.icc` (the NOTICE pattern is `files/icc/*-v4.icc`) and `files/icu/icu_cj_segment.postcard`. They are reported here for completeness; no license has been assumed for them.

~~~~text
<!-- BEGIN VERBATIM typst-assets-0.15.1 NOTICE -->
Licenses for third party components bundled by this project can be found below.

================================================================================
The SIL Open Font License Version 1.1 applies to:

* Libertinus Serif fonts in files/fonts/LibertinusSerif-*.otf
  Copyright © 2012-2024 The Libertinus Project Authors,
  with Reserved Font Name "Linux Libertine", "Biolinum", "STIX Fonts".

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
================================================================================

================================================================================
The GUST Font License Version 1.0 applies to:

* NewComputerModern fonts other than NewCM10-Regular in files/fonts/NewCM*.otf

% This is version 1.0, dated 22 June 2009, of the GUST Font License.
% (GUST is the Polish TeX Users Group, http://www.gust.org.pl)
%
% For the most recent version of this license see
% http://www.gust.org.pl/fonts/licenses/GUST-FONT-LICENSE.txt
% or
% http://tug.org/fonts/licenses/GUST-FONT-LICENSE.txt
%
% This work may be distributed and/or modified under the conditions
% of the LaTeX Project Public License, either version 1.3c of this
% license or (at your option) any later version.
%
% Please also observe the following clause:
% 1) it is requested, but not legally required, that derived works be
%    distributed only after changing the names of the fonts comprising this
%    work and given in an accompanying "manifest", and that the
%    files comprising the Work, as listed in the manifest, also be given
%    new names. Any exceptions to this request are also given in the
%    manifest.
%
%    We recommend the manifest be given in a separate file named
%    MANIFEST-<fontid>.txt, where <fontid> is some unique identification
%    of the font family. If a separate "readme" file accompanies the Work,
%    we recommend a name of the form README-<fontid>.txt.
%
% The latest version of the LaTeX Project Public License is in
% http://www.latex-project.org/lppl.txt and version 1.3c or later
% is part of all distributions of LaTeX version 2006/05/20 or later.
================================================================================

================================================================================
The terms below apply to:

* DejaVu fonts in files/fonts/DejaVu*.ttf
  (https://github.com/dejavu-fonts/dejavu-fonts)

Fonts are (c) Bitstream (see below). DejaVu changes are in public domain.
Glyphs imported from Arev fonts are (c) Tavmjong Bah (see below)


Bitstream Vera Fonts Copyright
------------------------------

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is
a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of the fonts accompanying this license ("Fonts") and associated
documentation files (the "Font Software"), to reproduce and distribute the
Font Software, including without limitation the rights to use, copy, merge,
publish, distribute, and/or sell copies of the Font Software, and to permit
persons to whom the Font Software is furnished to do so, subject to the
following conditions:

The above copyright and trademark notices and this permission notice shall
be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular
the designs of glyphs or characters in the Fonts may be modified and
additional glyphs or characters may be added to the Fonts, only if the fonts
are renamed to names not containing either the words "Bitstream" or the word
"Vera".

This License becomes null and void to the extent applicable to Fonts or Font
Software that has been modified and is distributed under the "Bitstream
Vera" names.

The Font Software may be sold as part of a larger software package but no
copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT,
TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME
FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING
ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF
THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE
FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome
Foundation, and Bitstream Inc., shall not be used in advertising or
otherwise to promote the sale, use or other dealings in this Font Software
without prior written authorization from the Gnome Foundation or Bitstream
Inc., respectively. For further information, contact: fonts at gnome dot
org.

Arev Fonts Copyright
------------------------------

Copyright (c) 2006 by Tavmjong Bah. All Rights Reserved.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the fonts accompanying this license ("Fonts") and
associated documentation files (the "Font Software"), to reproduce
and distribute the modifications to the Bitstream Vera Font Software,
including without limitation the rights to use, copy, merge, publish,
distribute, and/or sell copies of the Font Software, and to permit
persons to whom the Font Software is furnished to do so, subject to
the following conditions:

The above copyright and trademark notices and this permission notice
shall be included in all copies of one or more of the Font Software
typefaces.

The Font Software may be modified, altered, or added to, and in
particular the designs of glyphs or characters in the Fonts may be
modified and additional glyphs or characters may be added to the
Fonts, only if the fonts are renamed to names not containing either
the words "Tavmjong Bah" or the word "Arev".

This License becomes null and void to the extent applicable to Fonts
or Font Software that has been modified and is distributed under the
"Tavmjong Bah Arev" names.

The Font Software may be sold as part of a larger software package but
no copy of one or more of the Font Software typefaces may be sold by
itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL
TAVMJONG BAH BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the name of Tavmjong Bah shall not
be used in advertising or otherwise to promote the sale, use or other
dealings in this Font Software without prior written authorization
from Tavmjong Bah. For further information, contact: tavmjong @ free
. fr.

TeX Gyre DJV Math
-----------------
Fonts are (c) Bitstream (see below). DejaVu changes are in public domain.

Math extensions done by B. Jackowski, P. Strzelczyk and P. Pianowski
(on behalf of TeX users groups) are in public domain.

Letters imported from Euler Fraktur from AMSfonts are (c) American
Mathematical Society (see below).
Bitstream Vera Fonts Copyright
Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera
is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of the fonts accompanying this license (“Fonts”) and associated
documentation
files (the “Font Software”), to reproduce and distribute the Font Software,
including without limitation the rights to use, copy, merge, publish,
distribute,
and/or sell copies of the Font Software, and to permit persons  to whom
the Font Software is furnished to do so, subject to the following
conditions:

The above copyright and trademark notices and this permission notice
shall be
included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular
the designs of glyphs or characters in the Fonts may be modified and
additional
glyphs or characters may be added to the Fonts, only if the fonts are
renamed
to names not containing either the words “Bitstream” or the word “Vera”.

This License becomes null and void to the extent applicable to Fonts or
Font Software
that has been modified and is distributed under the “Bitstream Vera”
names.

The Font Software may be sold as part of a larger software package but
no copy
of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT,
TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME
FOUNDATION
BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL,
SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN
ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR
INABILITY TO USE
THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.
Except as contained in this notice, the names of GNOME, the GNOME
Foundation,
and Bitstream Inc., shall not be used in advertising or otherwise to promote
the sale, use or other dealings in this Font Software without prior written
authorization from the GNOME Foundation or Bitstream Inc., respectively.
For further information, contact: fonts at gnome dot org.

AMSFonts (v. 2.2) copyright

The PostScript Type 1 implementation of the AMSFonts produced by and
previously distributed by Blue Sky Research and Y&Y, Inc. are now freely
available for general use. This has been accomplished through the
cooperation
of a consortium of scientific publishers with Blue Sky Research and Y&Y.
Members of this consortium include:

Elsevier Science IBM Corporation Society for Industrial and Applied
Mathematics (SIAM) Springer-Verlag American Mathematical Society (AMS)

In order to assure the authenticity of these fonts, copyright will be
held by
the American Mathematical Society. This is not meant to restrict in any way
the legitimate use of the fonts, such as (but not limited to) electronic
distribution of documents containing these fonts, inclusion of these fonts
into other public domain or commercial font collections or computer
applications, use of the outline data to create derivative fonts and/or
faces, etc. However, the AMS does require that the AMS copyright notice be
removed from any derivative versions of the fonts which have been altered in
any way. In addition, to ensure the fidelity of TeX documents using Computer
Modern fonts, Professor Donald Knuth, creator of the Computer Modern faces,
has requested that any alterations which yield different font metrics be
given a different name.

$Id$
================================================================================

================================================================================
The Creative Commons Zero v1.0 Universal License applies to:

* The ICC profiles found in `files/icc/*-v4.icc`

CC0 1.0 Universal

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer
exclusive Copyright and Related Rights (defined below) upon the creator and
subsequent owner(s) (each and all, an "owner") of an original work of
authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for the
purpose of contributing to a commons of creative, cultural and scientific
works ("Commons") that the public can reliably and without fear of later
claims of infringement build upon, modify, incorporate in other works, reuse
and redistribute as freely as possible in any form whatsoever and for any
purposes, including without limitation commercial purposes. These owners may
contribute to the Commons to promote the ideal of a free culture and the
further production of creative, cultural and scientific works, or to gain
reputation or greater distribution for their Work in part through the use and
efforts of others.

For these and/or other purposes and motivations, and without any expectation
of additional consideration or compensation, the person associating CC0 with a
Work (the "Affirmer"), to the extent that he or she is an owner of Copyright
and Related Rights in the Work, voluntarily elects to apply CC0 to the Work
and publicly distribute the Work under its terms, with knowledge of his or her
Copyright and Related Rights in the Work and the meaning and intended legal
effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be
protected by copyright and related or neighboring rights ("Copyright and
Related Rights"). Copyright and Related Rights include, but are not limited
to, the following:

  i. the right to reproduce, adapt, distribute, perform, display, communicate,
  and translate a Work;

  ii. moral rights retained by the original author(s) and/or performer(s);

  iii. publicity and privacy rights pertaining to a person's image or likeness
  depicted in a Work;

  iv. rights protecting against unfair competition in regards to a Work,
  subject to the limitations in paragraph 4(a), below;

  v. rights protecting the extraction, dissemination, use and reuse of data in
  a Work;

  vi. database rights (such as those arising under Directive 96/9/EC of the
  European Parliament and of the Council of 11 March 1996 on the legal
  protection of databases, and under any national implementation thereof,
  including any amended or successor version of such directive); and

  vii. other similar, equivalent or corresponding rights throughout the world
  based on applicable law or treaty, and any national implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention of,
applicable law, Affirmer hereby overtly, fully, permanently, irrevocably and
unconditionally waives, abandons, and surrenders all of Affirmer's Copyright
and Related Rights and associated claims and causes of action, whether now
known or unknown (including existing as well as future claims and causes of
action), in the Work (i) in all territories worldwide, (ii) for the maximum
duration provided by applicable law or treaty (including future time
extensions), (iii) in any current or future medium and for any number of
copies, and (iv) for any purpose whatsoever, including without limitation
commercial, advertising or promotional purposes (the "Waiver"). Affirmer makes
the Waiver for the benefit of each member of the public at large and to the
detriment of Affirmer's heirs and successors, fully intending that such Waiver
shall not be subject to revocation, rescission, cancellation, termination, or
any other legal or equitable action to disrupt the quiet enjoyment of the Work
by the public as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason be
judged legally invalid or ineffective under applicable law, then the Waiver
shall be preserved to the maximum extent permitted taking into account
Affirmer's express Statement of Purpose. In addition, to the extent the Waiver
is so judged Affirmer hereby grants to each affected person a royalty-free,
non transferable, non sublicensable, non exclusive, irrevocable and
unconditional license to exercise Affirmer's Copyright and Related Rights in
the Work (i) in all territories worldwide, (ii) for the maximum duration
provided by applicable law or treaty (including future time extensions), (iii)
in any current or future medium and for any number of copies, and (iv) for any
purpose whatsoever, including without limitation commercial, advertising or
promotional purposes (the "License"). The License shall be deemed effective as
of the date CC0 was applied by Affirmer to the Work. Should any part of the
License for any reason be judged legally invalid or ineffective under
applicable law, such partial invalidity or ineffectiveness shall not
invalidate the remainder of the License, and in such case Affirmer hereby
affirms that he or she will not (i) exercise any of his or her remaining
Copyright and Related Rights in the Work or (ii) assert any associated claims
and causes of action with respect to the Work, in either case contrary to
Affirmer's express Statement of Purpose.

4. Limitations and Disclaimers.

  a. No trademark or patent rights held by Affirmer are waived, abandoned,
  surrendered, licensed or otherwise affected by this document.

  b. Affirmer offers the Work as-is and makes no representations or warranties
  of any kind concerning the Work, express, implied, statutory or otherwise,
  including without limitation warranties of title, merchantability, fitness
  for a particular purpose, non infringement, or the absence of latent or
  other defects, accuracy, or the present or absence of errors, whether or not
  discoverable, all to the greatest extent permissible under applicable law.

  c. Affirmer disclaims responsibility for clearing rights of other persons
  that may apply to the Work or any use thereof, including without limitation
  any person's Copyright and Related Rights in the Work. Further, Affirmer
  disclaims responsibility for obtaining any necessary consents, permissions
  or other rights required for any use of the Work.

  d. Affirmer understands and acknowledges that Creative Commons is not a
  party to this document and has no duty or obligation with respect to this
  CC0 or use of the Work.

For more information, please see
http://creativecommons.org/publicdomain/zero/1.0/
================================================================================

================================================================================
The Creative Commons Zero 4.0 International Public License as well as
BSD 3-Clause apply to:

* The parts of the data found in `files/html/data.rs` that were derived from
  https://html.spec.whatwg.org
  Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).

* The parts of the data found in `files/html/data.rs` that were derived from
  https://fetch.spec.whatwg.org
  Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).

This work is licensed under a Creative Commons Attribution 4.0 International
License. To the extent portions of it are incorporated into source code,
such portions in the source code are licensed under the BSD 3-Clause License instead.

- - - -

Creative Commons Attribution 4.0 International Public License

By exercising the Licensed Rights (defined below), You accept and agree
to be bound by the terms and conditions of this Creative Commons
Attribution 4.0 International Public License ("Public License"). To the
extent this Public License may be interpreted as a contract, You are
granted the Licensed Rights in consideration of Your acceptance of
these terms and conditions, and the Licensor grants You such rights in
consideration of benefits the Licensor receives from making the
Licensed Material available under these terms and conditions.


Section 1 -- Definitions.

  a. Adapted Material means material subject to Copyright and Similar
     Rights that is derived from or based upon the Licensed Material
     and in which the Licensed Material is translated, altered,
     arranged, transformed, or otherwise modified in a manner requiring
     permission under the Copyright and Similar Rights held by the
     Licensor. For purposes of this Public License, where the Licensed
     Material is a musical work, performance, or sound recording,
     Adapted Material is always produced where the Licensed Material is
     synched in timed relation with a moving image.

  b. Adapter's License means the license You apply to Your Copyright
     and Similar Rights in Your contributions to Adapted Material in
     accordance with the terms and conditions of this Public License.

  c. Copyright and Similar Rights means copyright and/or similar rights
     closely related to copyright including, without limitation,
     performance, broadcast, sound recording, and Sui Generis Database
     Rights, without regard to how the rights are labeled or
     categorized. For purposes of this Public License, the rights
     specified in Section 2(b)(1)-(2) are not Copyright and Similar
     Rights.

  d. Effective Technological Measures means those measures that, in the
     absence of proper authority, may not be circumvented under laws
     fulfilling obligations under Article 11 of the WIPO Copyright
     Treaty adopted on December 20, 1996, and/or similar international
     agreements.

  e. Exceptions and Limitations means fair use, fair dealing, and/or
     any other exception or limitation to Copyright and Similar Rights
     that applies to Your use of the Licensed Material.

  f. Licensed Material means the artistic or literary work, database,
     or other material to which the Licensor applied this Public
     License.

  g. Licensed Rights means the rights granted to You subject to the
     terms and conditions of this Public License, which are limited to
     all Copyright and Similar Rights that apply to Your use of the
     Licensed Material and that the Licensor has authority to license.

  h. Licensor means the individual(s) or entity(ies) granting rights
     under this Public License.

  i. Share means to provide material to the public by any means or
     process that requires permission under the Licensed Rights, such
     as reproduction, public display, public performance, distribution,
     dissemination, communication, or importation, and to make material
     available to the public including in ways that members of the
     public may access the material from a place and at a time
     individually chosen by them.

  j. Sui Generis Database Rights means rights other than copyright
     resulting from Directive 96/9/EC of the European Parliament and of
     the Council of 11 March 1996 on the legal protection of databases,
     as amended and/or succeeded, as well as other essentially
     equivalent rights anywhere in the world.

  k. You means the individual or entity exercising the Licensed Rights
     under this Public License. Your has a corresponding meaning.


Section 2 -- Scope.

  a. License grant.

       1. Subject to the terms and conditions of this Public License,
          the Licensor hereby grants You a worldwide, royalty-free,
          non-sublicensable, non-exclusive, irrevocable license to
          exercise the Licensed Rights in the Licensed Material to:

            a. reproduce and Share the Licensed Material, in whole or
               in part; and

            b. produce, reproduce, and Share Adapted Material.

       2. Exceptions and Limitations. For the avoidance of doubt, where
          Exceptions and Limitations apply to Your use, this Public
          License does not apply, and You do not need to comply with
          its terms and conditions.

       3. Term. The term of this Public License is specified in Section
          6(a).

       4. Media and formats; technical modifications allowed. The
          Licensor authorizes You to exercise the Licensed Rights in
          all media and formats whether now known or hereafter created,
          and to make technical modifications necessary to do so. The
          Licensor waives and/or agrees not to assert any right or
          authority to forbid You from making technical modifications
          necessary to exercise the Licensed Rights, including
          technical modifications necessary to circumvent Effective
          Technological Measures. For purposes of this Public License,
          simply making modifications authorized by this Section 2(a)
          (4) never produces Adapted Material.

       5. Downstream recipients.

            a. Offer from the Licensor -- Licensed Material. Every
               recipient of the Licensed Material automatically
               receives an offer from the Licensor to exercise the
               Licensed Rights under the terms and conditions of this
               Public License.

            b. No downstream restrictions. You may not offer or impose
               any additional or different terms or conditions on, or
               apply any Effective Technological Measures to, the
               Licensed Material if doing so restricts exercise of the
               Licensed Rights by any recipient of the Licensed
               Material.

       6. No endorsement. Nothing in this Public License constitutes or
          may be construed as permission to assert or imply that You
          are, or that Your use of the Licensed Material is, connected
          with, or sponsored, endorsed, or granted official status by,
          the Licensor or others designated to receive attribution as
          provided in Section 3(a)(1)(A)(i).

  b. Other rights.

       1. Moral rights, such as the right of integrity, are not
          licensed under this Public License, nor are publicity,
          privacy, and/or other similar personality rights; however, to
          the extent possible, the Licensor waives and/or agrees not to
          assert any such rights held by the Licensor to the limited
          extent necessary to allow You to exercise the Licensed
          Rights, but not otherwise.

       2. Patent and trademark rights are not licensed under this
          Public License.

       3. To the extent possible, the Licensor waives any right to
          collect royalties from You for the exercise of the Licensed
          Rights, whether directly or through a collecting society
          under any voluntary or waivable statutory or compulsory
          licensing scheme. In all other cases the Licensor expressly
          reserves any right to collect such royalties.


Section 3 -- License Conditions.

Your exercise of the Licensed Rights is expressly made subject to the
following conditions.

  a. Attribution.

       1. If You Share the Licensed Material (including in modified
          form), You must:

            a. retain the following if it is supplied by the Licensor
               with the Licensed Material:

                 i. identification of the creator(s) of the Licensed
                    Material and any others designated to receive
                    attribution, in any reasonable manner requested by
                    the Licensor (including by pseudonym if
                    designated);

                ii. a copyright notice;

               iii. a notice that refers to this Public License;

                iv. a notice that refers to the disclaimer of
                    warranties;

                 v. a URI or hyperlink to the Licensed Material to the
                    extent reasonably practicable;

            b. indicate if You modified the Licensed Material and
               retain an indication of any previous modifications; and

            c. indicate the Licensed Material is licensed under this
               Public License, and include the text of, or the URI or
               hyperlink to, this Public License.

       2. You may satisfy the conditions in Section 3(a)(1) in any
          reasonable manner based on the medium, means, and context in
          which You Share the Licensed Material. For example, it may be
          reasonable to satisfy the conditions by providing a URI or
          hyperlink to a resource that includes the required
          information.

       3. If requested by the Licensor, You must remove any of the
          information required by Section 3(a)(1)(A) to the extent
          reasonably practicable.

       4. If You Share Adapted Material You produce, the Adapter's
          License You apply must not prevent recipients of the Adapted
          Material from complying with this Public License.


Section 4 -- Sui Generis Database Rights.

Where the Licensed Rights include Sui Generis Database Rights that
apply to Your use of the Licensed Material:

  a. for the avoidance of doubt, Section 2(a)(1) grants You the right
     to extract, reuse, reproduce, and Share all or a substantial
     portion of the contents of the database;

  b. if You include all or a substantial portion of the database
     contents in a database in which You have Sui Generis Database
     Rights, then the database in which You have Sui Generis Database
     Rights (but not its individual contents) is Adapted Material; and

  c. You must comply with the conditions in Section 3(a) if You Share
     all or a substantial portion of the contents of the database.

For the avoidance of doubt, this Section 4 supplements and does not
replace Your obligations under this Public License where the Licensed
Rights include other Copyright and Similar Rights.


Section 5 -- Disclaimer of Warranties and Limitation of Liability.

  a. UNLESS OTHERWISE SEPARATELY UNDERTAKEN BY THE LICENSOR, TO THE
     EXTENT POSSIBLE, THE LICENSOR OFFERS THE LICENSED MATERIAL AS-IS
     AND AS-AVAILABLE, AND MAKES NO REPRESENTATIONS OR WARRANTIES OF
     ANY KIND CONCERNING THE LICENSED MATERIAL, WHETHER EXPRESS,
     IMPLIED, STATUTORY, OR OTHER. THIS INCLUDES, WITHOUT LIMITATION,
     WARRANTIES OF TITLE, MERCHANTABILITY, FITNESS FOR A PARTICULAR
     PURPOSE, NON-INFRINGEMENT, ABSENCE OF LATENT OR OTHER DEFECTS,
     ACCURACY, OR THE PRESENCE OR ABSENCE OF ERRORS, WHETHER OR NOT
     KNOWN OR DISCOVERABLE. WHERE DISCLAIMERS OF WARRANTIES ARE NOT
     ALLOWED IN FULL OR IN PART, THIS DISCLAIMER MAY NOT APPLY TO YOU.

  b. TO THE EXTENT POSSIBLE, IN NO EVENT WILL THE LICENSOR BE LIABLE
     TO YOU ON ANY LEGAL THEORY (INCLUDING, WITHOUT LIMITATION,
     NEGLIGENCE) OR OTHERWISE FOR ANY DIRECT, SPECIAL, INDIRECT,
     INCIDENTAL, CONSEQUENTIAL, PUNITIVE, EXEMPLARY, OR OTHER LOSSES,
     COSTS, EXPENSES, OR DAMAGES ARISING OUT OF THIS PUBLIC LICENSE OR
     USE OF THE LICENSED MATERIAL, EVEN IF THE LICENSOR HAS BEEN
     ADVISED OF THE POSSIBILITY OF SUCH LOSSES, COSTS, EXPENSES, OR
     DAMAGES. WHERE A LIMITATION OF LIABILITY IS NOT ALLOWED IN FULL OR
     IN PART, THIS LIMITATION MAY NOT APPLY TO YOU.

  c. The disclaimer of warranties and limitation of liability provided
     above shall be interpreted in a manner that, to the extent
     possible, most closely approximates an absolute disclaimer and
     waiver of all liability.


Section 6 -- Term and Termination.

  a. This Public License applies for the term of the Copyright and
     Similar Rights licensed here. However, if You fail to comply with
     this Public License, then Your rights under this Public License
     terminate automatically.

  b. Where Your right to use the Licensed Material has terminated under
     Section 6(a), it reinstates:

       1. automatically as of the date the violation is cured, provided
          it is cured within 30 days of Your discovery of the
          violation; or

       2. upon express reinstatement by the Licensor.

     For the avoidance of doubt, this Section 6(b) does not affect any
     right the Licensor may have to seek remedies for Your violations
     of this Public License.

  c. For the avoidance of doubt, the Licensor may also offer the
     Licensed Material under separate terms or conditions or stop
     distributing the Licensed Material at any time; however, doing so
     will not terminate this Public License.

  d. Sections 1, 5, 6, 7, and 8 survive termination of this Public
     License.


Section 7 -- Other Terms and Conditions.

  a. The Licensor shall not be bound by any additional or different
     terms or conditions communicated by You unless expressly agreed.

  b. Any arrangements, understandings, or agreements regarding the
     Licensed Material not stated herein are separate from and
     independent of the terms and conditions of this Public License.


Section 8 -- Interpretation.

  a. For the avoidance of doubt, this Public License does not, and
     shall not be interpreted to, reduce, limit, restrict, or impose
     conditions on any use of the Licensed Material that could lawfully
     be made without permission under this Public License.

  b. To the extent possible, if any provision of this Public License is
     deemed unenforceable, it shall be automatically reformed to the
     minimum extent necessary to make it enforceable. If the provision
     cannot be reformed, it shall be severed from this Public License
     without affecting the enforceability of the remaining terms and
     conditions.

  c. No term or condition of this Public License will be waived and no
     failure to comply consented to unless expressly agreed to by the
     Licensor.

  d. Nothing in this Public License constitutes or may be interpreted
     as a limitation upon, or waiver of, any privileges and immunities
     that apply to the Licensor or You, including from the legal
     processes of any jurisdiction or authority.

- - - -

BSD 3-Clause License

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

- - - -
================================================================================

================================================================================
The W3C Document license applies to

* The parts of the data found in `files/html/data.rs` that were derived from
  https://www.w3.org/TR/wai-aria-1.1/
  Copyright © 2017 World Wide Web Consortium.

* The parts of the data found in `files/html/data.rs` that were derived from
  https://www.w3.org/TR/referrer-policy/
  Copyright © 2017 World Wide Web Consortium.

* The parts of the data found in `files/mathml/data.rs` that were derived from
  https://www.w3.org/TR/mathml-core/
  Copyright © 2025 World Wide Web Consortium.

This work is being provided by the copyright holders under the following license.

# License

By obtaining and/or copying this work, you (the licensee) agree that you have read, understood, and will comply with the following terms and conditions.

Permission to copy, modify, and distribute this work, with or without modification, for any purpose and without fee or royalty is hereby granted, provided that you include the following on ALL copies of the work or portions thereof, including modifications:

- The full text of this NOTICE in a location viewable to users of the
  redistributed or derivative work.

- Any pre-existing intellectual property disclaimers, notices, or terms and
  conditions. If none exist, the W3C software and document short notice should
  be included.

- Notice of any changes or modifications, through a copyright statement on the
  new code or document such as "This software or document includes material
  copied from or derived from [title and URI of the W3C document].
  Copyright © [$year-of-document] World Wide Web Consortium.
  https://www.w3.org/copyright/software-license-2023/"

# Disclaimers

THIS WORK IS PROVIDED "AS IS," AND COPYRIGHT HOLDERS MAKE NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO, WARRANTIES OF MERCHANTABILITY OR FITNESS FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF THE SOFTWARE OR DOCUMENT WILL NOT INFRINGE ANY THIRD PARTY PATENTS, COPYRIGHTS, TRADEMARKS OR OTHER RIGHTS.

COPYRIGHT HOLDERS WILL NOT BE LIABLE FOR ANY DIRECT, INDIRECT, SPECIAL OR CONSEQUENTIAL DAMAGES ARISING OUT OF ANY USE OF THE SOFTWARE OR DOCUMENT.

The name and trademarks of copyright holders may NOT be used in advertising or publicity pertaining to the work without specific, written prior permission. Title to copyright in this work will at all times remain with copyright holders.
================================================================================

The license below applies to:

* Foxit fonts in files/fonts/Foxit*.pfb

Copyright 2014 PDFium Authors. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

================================================================================

================================================================================
The GNU General Public License version 3 or later plus Font Exception (FE) plus
Distribution Exception (DE) applies to:

* NewCM10-Regular font in files/fonts/NewCM10-Regular.otf

NewComputerModern License

All fonts are distributed under the GUST license except

NewCM10-Regular, all NewCMUncial, and all NewCM*Devanagari which are

distributed with GPL3 or later plus Font Exception (FE) plus
Distribution Exception (DE); see Section 7 of the GPL3 license below
and consult the documentation of NewCM for details.

GNU GENERAL PUBLIC LICENSE
Version 3, 29 June 2007

Copyright © 2007 Free Software Foundation, Inc. <https://fsf.org/>

Everyone is permitted to copy and distribute verbatim copies of this
license document, but changing it is not allowed.

Preamble

The GNU General Public License is a free, copyleft license for
software and other kinds of works.  The licenses for most software and
other practical works are designed to take away your freedom to share
and change the works. By contrast, the GNU General Public License is
intended to guarantee your freedom to share and change all versions of
a program--to make sure it remains free software for all its
users. We, the Free Software Foundation, use the GNU General Public
License for most of our software; it applies also to any other work
released this way by its authors. You can apply it to your programs,
too.

When we speak of free software, we are referring to freedom, not
price. Our General Public Licenses are designed to make sure that you
have the freedom to distribute copies of free software (and charge for
them if you wish), that you receive source code or can get it if you
want it, that you can change the software or use pieces of it in new
free programs, and that you know you can do these things.

To protect your rights, we need to prevent others from denying you
these rights or asking you to surrender the rights. Therefore, you
have certain responsibilities if you distribute copies of the
software, or if you modify it: responsibilities to respect the freedom
of others.

For example, if you distribute copies of such a program, whether
gratis or for a fee, you must pass on to the recipients the same
freedoms that you received. You must make sure that they, too, receive
or can get the source code. And you must show them these terms so they
know their rights.

Developers that use the GNU GPL protect your rights with two steps:
(1) assert copyright on the software, and (2) offer you this License
giving you legal permission to copy, distribute and/or modify it.

For the developers' and authors' protection, the GPL clearly explains
that there is no warranty for this free software. For both users' and
authors' sake, the GPL requires that modified versions be marked as
changed, so that their problems will not be attributed erroneously to
authors of previous versions.

Some devices are designed to deny users access to install or run
modified versions of the software inside them, although the
manufacturer can do so. This is fundamentally incompatible with the
aim of protecting users' freedom to change the software. The
systematic pattern of such abuse occurs in the area of products for
individuals to use, which is precisely where it is most
unacceptable. Therefore, we have designed this version of the GPL to
prohibit the practice for those products. If such problems arise
substantially in other domains, we stand ready to extend this
provision to those domains in future versions of the GPL, as needed to
protect the freedom of users.

Finally, every program is threatened constantly by software
patents. States should not allow patents to restrict development and
use of software on general-purpose computers, but in those that do, we
wish to avoid the special danger that patents applied to a free
program could make it effectively proprietary. To prevent this, the
GPL assures that patents cannot be used to render the program
non-free.

The precise terms and conditions for copying, distribution and modification follow.

TERMS AND CONDITIONS

0. Definitions.

“This License” refers to version 3 of the GNU General Public License.

“Copyright” also means copyright-like laws that apply to other kinds
of works, such as semiconductor masks.

“The Program” refers to any copyrightable work licensed under this
License. Each licensee is addressed as “you”. “Licensees” and
“recipients” may be individuals or organizations.

To “modify” a work means to copy from or adapt all or part of the work
in a fashion requiring copyright permission, other than the making of
an exact copy. The resulting work is called a “modified version” of
the earlier work or a work “based on” the earlier work.

A “covered work” means either the unmodified Program or a work based on the Program.

To “propagate” a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification), making available to the
public, and in some countries other activities as well.

To “convey” a work means any kind of propagation that enables other
parties to make or receive copies. Mere interaction with a user
through a computer network, with no transfer of a copy, is not
conveying.

An interactive user interface displays “Appropriate Legal Notices” to
the extent that it includes a convenient and prominently visible
feature that (1) displays an appropriate copyright notice, and (2)
tells the user that there is no warranty for the work (except to the
extent that warranties are provided), that licensees may convey the
work under this License, and how to view a copy of this License. If
the interface presents a list of user commands or options, such as a
menu, a prominent item in the list meets this criterion.

1. Source Code.

The “source code” for a work means the preferred form of the work for
making modifications to it. “Object code” means any non-source form of
a work.

A “Standard Interface” means an interface that either is an official
standard defined by a recognized standards body, or, in the case of
interfaces specified for a particular programming language, one that
is widely used among developers working in that language.

The “System Libraries” of an executable work include anything, other
than the work as a whole, that (a) is included in the normal form of
packaging a Major Component, but which is not part of that Major
Component, and (b) serves only to enable use of the work with that
Major Component, or to implement a Standard Interface for which an
implementation is available to the public in source code form. A
“Major Component”, in this context, means a major essential component
(kernel, window system, and so on) of the specific operating system
(if any) on which the executable work runs, or a compiler used to
produce the work, or an object code interpreter used to run it.

The “Corresponding Source” for a work in object code form means all
the source code needed to generate, install, and (for an executable
work) run the object code and to modify the work, including scripts to
control those activities. However, it does not include the work's
System Libraries, or general-purpose tools or generally available free
programs which are used unmodified in performing those activities but
which are not part of the work. For example, Corresponding Source
includes interface definition files associated with source files for
the work, and the source code for shared libraries and dynamically
linked subprograms that the work is specifically designed to require,
such as by intimate data communication or control flow between those
subprograms and other parts of the work.  The Corresponding Source
need not include anything that users can regenerate automatically from
other parts of the Corresponding Source.

The Corresponding Source for a work in source code form is that same work.

2. Basic Permissions.

All rights granted under this License are granted for the term of
copyright on the Program, and are irrevocable provided the stated
conditions are met. This License explicitly affirms your unlimited
permission to run the unmodified Program. The output from running a
covered work is covered by this License only if the output, given its
content, constitutes a covered work. This License acknowledges your
rights of fair use or other equivalent, as provided by copyright law.

You may make, run and propagate covered works that you do not convey,
without conditions so long as your license otherwise remains in
force. You may convey covered works to others for the sole purpose of
having them make modifications exclusively for you, or provide you
with facilities for running those works, provided that you comply with
the terms of this License in conveying all material for which you do
not control copyright. Those thus making or running the covered works
for you must do so exclusively on your behalf, under your direction
and control, on terms that prohibit them from making any copies of
your copyrighted material outside their relationship with you.

Conveying under any other circumstances is permitted solely under the
conditions stated below. Sublicensing is not allowed; section 10 makes
it unnecessary.

3. Protecting Users' Legal Rights From Anti-Circumvention Law.

No covered work shall be deemed part of an effective technological
measure under any applicable law fulfilling obligations under article
11 of the WIPO copyright treaty adopted on 20 December 1996, or
similar laws prohibiting or restricting circumvention of such
measures.

When you convey a covered work, you waive any legal power to forbid
circumvention of technological measures to the extent such
circumvention is effected by exercising rights under this License with
respect to the covered work, and you disclaim any intention to limit
operation or modification of the work as a means of enforcing, against
the work's users, your or third parties' legal rights to forbid
circumvention of technological measures.

4. Conveying Verbatim Copies.

You may convey verbatim copies of the Program's source code as you
receive it, in any medium, provided that you conspicuously and
appropriately publish on each copy an appropriate copyright notice;
keep intact all notices stating that this License and any
non-permissive terms added in accord with section 7 apply to the code;
keep intact all notices of the absence of any warranty; and give all
recipients a copy of this License along with the Program.

You may charge any price or no price for each copy that you convey,
and you may offer support or warranty protection for a fee.

5. Conveying Modified Source Versions.

You may convey a work based on the Program, or the modifications to produce it from the Program, in the form of source code under the terms of section 4, provided that you also meet all of these conditions:

• a) The work must carry prominent notices stating that you modified
  it, and giving a relevant date.

• b) The work must carry prominent notices stating that it is released
  under this License and any conditions added under section 7. This
  requirement modifies the requirement in section 4 to “keep intact
  all notices”.

• c) You must license the entire work, as a whole, under this License
  to anyone who comes into possession of a copy. This License will
  therefore apply, along with any applicable section 7 additional
  terms, to the whole of the work, and all its parts, regardless of
  how they are packaged. This License gives no permission to license
  the work in any other way, but it does not invalidate such
  permission if you have separately received it.

• d) If the work has interactive user interfaces, each must display
  Appropriate Legal Notices; however, if the Program has interactive
  interfaces that do not display Appropriate Legal Notices, your work
  need not make them do so.

A compilation of a covered work with other separate and independent
works, which are not by their nature extensions of the covered work,
and which are not combined with it such as to form a larger program,
in or on a volume of a storage or distribution medium, is called an
“aggregate” if the compilation and its resulting copyright are not
used to limit the access or legal rights of the compilation's users
beyond what the individual works permit. Inclusion of a covered work
in an aggregate does not cause this License to apply to the other
parts of the aggregate.

6. Conveying Non-Source Forms.

You may convey a covered work in object code form under the terms of
sections 4 and 5, provided that you also convey the machine-readable
Corresponding Source under the terms of this License, in one of these
ways:

• a) Convey the object code in, or embodied in, a physical product
  (including a physical distribution medium), accompanied by the
  Corresponding Source fixed on a durable physical medium customarily
  used for software interchange.

• b) Convey the object code in, or embodied in, a physical product
  (including a physical distribution medium), accompanied by a written
  offer, valid for at least three years and valid for as long as you
  offer spare parts or customer support for that product model, to
  give anyone who possesses the object code either (1) a copy of the
  Corresponding Source for all the software in the product that is
  covered by this License, on a durable physical medium customarily
  used for software interchange, for a price no more than your
  reasonable cost of physically performing this conveying of source,
  or (2) access to copy the Corresponding Source from a network server
  at no charge.

• c) Convey individual copies of the object code with a copy of the
  written offer to provide the Corresponding Source. This alternative
  is allowed only occasionally and noncommercially, and only if you
  received the object code with such an offer, in accord with
  subsection 6b.

• d) Convey the object code by offering access from a designated place
  (gratis or for a charge), and offer equivalent access to the
  Corresponding Source in the same way through the same place at no
  further charge. You need not require recipients to copy the
  Corresponding Source along with the object code. If the place to
  copy the object code is a network server, the Corresponding Source
  may be on a different server (operated by you or a third party) that
  supports equivalent copying facilities, provided you maintain clear
  directions next to the object code saying where to find the
  Corresponding Source. Regardless of what server hosts the
  Corresponding Source, you remain obligated to ensure that it is
  available for as long as needed to satisfy these requirements.

• e) Convey the object code using peer-to-peer transmission, provided
  you inform other peers where the object code and Corresponding
  Source of the work are being offered to the general public at no
  charge under subsection 6d.

A separable portion of the object code, whose source code is excluded
from the Corresponding Source as a System Library, need not be
included in conveying the object code work.

A “User Product” is either (1) a “consumer product”, which means any
tangible personal property which is normally used for personal,
family, or household purposes, or (2) anything designed or sold for
incorporation into a dwelling. In determining whether a product is a
consumer product, doubtful cases shall be resolved in favor of
coverage. For a particular product received by a particular user,
“normally used” refers to a typical or common use of that class of
product, regardless of the status of the particular user or of the way
in which the particular user actually uses, or expects or is expected
to use, the product. A product is a consumer product regardless of
whether the product has substantial commercial, industrial or
non-consumer uses, unless such uses represent the only significant
mode of use of the product.

“Installation Information” for a User Product means any methods,
procedures, authorization keys, or other information required to
install and execute modified versions of a covered work in that User
Product from a modified version of its Corresponding Source. The
information must suffice to ensure that the continued functioning of
the modified object code is in no case prevented or interfered with
solely because modification has been made.

If you convey an object code work under this section in, or with, or
specifically for use in, a User Product, and the conveying occurs as
part of a transaction in which the right of possession and use of the
User Product is transferred to the recipient in perpetuity or for a
fixed term (regardless of how the transaction is characterized), the
Corresponding Source conveyed under this section must be accompanied
by the Installation Information. But this requirement does not apply
if neither you nor any third party retains the ability to install
modified object code on the User Product (for example, the work has
been installed in ROM).

The requirement to provide Installation Information does not include a
requirement to continue to provide support service, warranty, or
updates for a work that has been modified or installed by the
recipient, or for the User Product in which it has been modified or
installed. Access to a network may be denied when the modification
itself materially and adversely affects the operation of the network
or violates the rules and protocols for communication across the
network.

Corresponding Source conveyed, and Installation Information provided,
in accord with this section must be in a format that is publicly
documented (and with an implementation available to the public in
source code form), and must require no special password or key for
unpacking, reading or copying.


7. Additional Terms.

Font Exception (FE):

As a special exception, if you create a document which uses this font,
and embed this font or unaltered portions of this font into the
document, this font does not by itself cause the resulting document to
be covered by the GNU General Public License. This exception does not
however invalidate any other reasons why the document might be covered
by the GNU General Public License. If you modify this font, you may
extend this exception to your version of the font, but you are not
obligated to do so. If you do not wish to do so, delete this exception
statement from your version.

Distribution Exception (DE)

If you distribute the fonts as they are in your program, and your
program follows a license compatible with GPL version 3 (or later) as
described in https://www.gnu.org/licenses/license-list.en.html these
fonts do not by themselves cause the resulting program to be covered
by the GNU General Public License. This exception does not however
invalidate any other reasons why the program might be covered by the
GNU General Public License. If however you distribute a copy of the
fonts that modifies either the glyphs (one or more) or the glyph-set
by adding or removing glyphs, this exception is invalidated and your
program has to follow GPL version 3 (or later).

8. Termination.

You may not propagate or modify a covered work except as expressly
provided under this License. Any attempt otherwise to propagate or
modify it is void, and will automatically terminate your rights under
this License (including any patent licenses granted under the third
paragraph of section 11).

However, if you cease all violation of this License, then your license
from a particular copyright holder is reinstated (a) provisionally,
unless and until the copyright holder explicitly and finally
terminates your license, and (b) permanently, if the copyright holder
fails to notify you of the violation by some reasonable means prior to
60 days after the cessation.

Moreover, your license from a particular copyright holder is
reinstated permanently if the copyright holder notifies you of the
violation by some reasonable means, this is the first time you have
received notice of violation of this License (for any work) from that
copyright holder, and you cure the violation prior to 30 days after
your receipt of the notice.

Termination of your rights under this section does not terminate the
licenses of parties who have received copies or rights from you under
this License. If your rights have been terminated and not permanently
reinstated, you do not qualify to receive new licenses for the same
material under section 10.

9. Acceptance Not Required for Having Copies.

You are not required to accept this License in order to receive or run
a copy of the Program. Ancillary propagation of a covered work
occurring solely as a consequence of using peer-to-peer transmission
to receive a copy likewise does not require acceptance. However,
nothing other than this License grants you permission to propagate or
modify any covered work. These actions infringe copyright if you do
not accept this License. Therefore, by modifying or propagating a
covered work, you indicate your acceptance of this License to do so.

10. Automatic Licensing of Downstream Recipients.

Each time you convey a covered work, the recipient automatically
receives a license from the original licensors, to run, modify and
propagate that work, subject to this License. You are not responsible
for enforcing compliance by third parties with this License.

An “entity transaction” is a transaction transferring control of an
organization, or substantially all assets of one, or subdividing an
organization, or merging organizations. If propagation of a covered
work results from an entity transaction, each party to that
transaction who receives a copy of the work also receives whatever
licenses to the work the party's predecessor in interest had or could
give under the previous paragraph, plus a right to possession of the
Corresponding Source of the work from the predecessor in interest, if
the predecessor has it or can get it with reasonable efforts.

You may not impose any further restrictions on the exercise of the
rights granted or affirmed under this License. For example, you may
not impose a license fee, royalty, or other charge for exercise of
rights granted under this License, and you may not initiate litigation
(including a cross-claim or counterclaim in a lawsuit) alleging that
any patent claim is infringed by making, using, selling, offering for
sale, or importing the Program or any portion of it.

11. Patents.

A “contributor” is a copyright holder who authorizes use under this
License of the Program or a work on which the Program is based. The
work thus licensed is called the contributor's “contributor version”.

A contributor's “essential patent claims” are all patent claims owned
or controlled by the contributor, whether already acquired or
hereafter acquired, that would be infringed by some manner, permitted
by this License, of making, using, or selling its contributor version,
but do not include claims that would be infringed only as a
consequence of further modification of the contributor version. For
purposes of this definition, “control” includes the right to grant
patent sublicenses in a manner consistent with the requirements of
this License.

Each contributor grants you a non-exclusive, worldwide, royalty-free
patent license under the contributor's essential patent claims, to
make, use, sell, offer for sale, import and otherwise run, modify and
propagate the contents of its contributor version.

In the following three paragraphs, a “patent license” is any express
agreement or commitment, however denominated, not to enforce a patent
(such as an express permission to practice a patent or covenant not to
sue for patent infringement). To “grant” such a patent license to a
party means to make such an agreement or commitment not to enforce a
patent against the party.

If you convey a covered work, knowingly relying on a patent license,
and the Corresponding Source of the work is not available for anyone
to copy, free of charge and under the terms of this License, through a
publicly available network server or other readily accessible means,
then you must either (1) cause the Corresponding Source to be so
available, or (2) arrange to deprive yourself of the benefit of the
patent license for this particular work, or (3) arrange, in a manner
consistent with the requirements of this License, to extend the patent
license to downstream recipients. “Knowingly relying” means you have
actual knowledge that, but for the patent license, your conveying the
covered work in a country, or your recipient's use of the covered work
in a country, would infringe one or more identifiable patents in that
country that you have reason to believe are valid.

If, pursuant to or in connection with a single transaction or
arrangement, you convey, or propagate by procuring conveyance of, a
covered work, and grant a patent license to some of the parties
receiving the covered work authorizing them to use, propagate, modify
or convey a specific copy of the covered work, then the patent license
you grant is automatically extended to all recipients of the covered
work and works based on it.

A patent license is “discriminatory” if it does not include within the
scope of its coverage, prohibits the exercise of, or is conditioned on
the non-exercise of one or more of the rights that are specifically
granted under this License. You may not convey a covered work if you
are a party to an arrangement with a third party that is in the
business of distributing software, under which you make payment to the
third party based on the extent of your activity of conveying the
work, and under which the third party grants, to any of the parties
who would receive the covered work from you, a discriminatory patent
license (a) in connection with copies of the covered work conveyed by
you (or copies made from those copies), or (b) primarily for and in
connection with specific products or compilations that contain the
covered work, unless you entered into that arrangement, or that patent
license was granted, prior to 28 March 2007.

Nothing in this License shall be construed as excluding or limiting
any implied license or other defenses to infringement that may
otherwise be available to you under applicable patent law.

12. No Surrender of Others' Freedom.

If conditions are imposed on you (whether by court order, agreement or
otherwise) that contradict the conditions of this License, they do not
excuse you from the conditions of this License. If you cannot convey a
covered work so as to satisfy simultaneously your obligations under
this License and any other pertinent obligations, then as a
consequence you may not convey it at all. For example, if you agree to
terms that obligate you to collect a royalty for further conveying
from those to whom you convey the Program, the only way you could
satisfy both those terms and this License would be to refrain entirely
from conveying the Program.

13. Use with the GNU Affero General Public License.

Notwithstanding any other provision of this License, you have
permission to link or combine any covered work with a work licensed
under version 3 of the GNU Affero General Public License into a single
combined work, and to convey the resulting work. The terms of this
License will continue to apply to the part which is the covered work,
but the special requirements of the GNU Affero General Public License,
section 13, concerning interaction through a network will apply to the
combination as such.

14. Revised Versions of this License.

The Free Software Foundation may publish revised and/or new versions
of the GNU General Public License from time to time. Such new versions
will be similar in spirit to the present version, but may differ in
detail to address new problems or concerns.

Each version is given a distinguishing version number. If the Program
specifies that a certain numbered version of the GNU General Public
License “or any later version” applies to it, you have the option of
following the terms and conditions either of that numbered version or
of any later version published by the Free Software Foundation. If the
Program does not specify a version number of the GNU General Public
License, you may choose any version ever published by the Free
Software Foundation.

If the Program specifies that a proxy can decide which future versions
of the GNU General Public License can be used, that proxy's public
statement of acceptance of a version permanently authorizes you to
choose that version for the Program.

Later license versions may give you additional or different
permissions. However, no additional obligations are imposed on any
author or copyright holder as a result of your choosing to follow a
later version.

15. Disclaimer of Warranty.

THERE IS NO WARRANTY FOR THE PROGRAM, TO THE EXTENT PERMITTED BY
APPLICABLE LAW. EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT
HOLDERS AND/OR OTHER PARTIES PROVIDE THE PROGRAM “AS IS” WITHOUT
WARRANTY OF ANY KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE. THE ENTIRE RISK AS TO THE QUALITY AND
PERFORMANCE OF THE PROGRAM IS WITH YOU. SHOULD THE PROGRAM PROVE
DEFECTIVE, YOU ASSUME THE COST OF ALL NECESSARY SERVICING, REPAIR OR
CORRECTION.

16. Limitation of Liability.

IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING
WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MODIFIES AND/OR
CONVEYS THE PROGRAM AS PERMITTED ABOVE, BE LIABLE TO YOU FOR DAMAGES,
INCLUDING ANY GENERAL, SPECIAL, INCIDENTAL OR CONSEQUENTIAL DAMAGES
ARISING OUT OF THE USE OR INABILITY TO USE THE PROGRAM (INCLUDING BUT
NOT LIMITED TO LOSS OF DATA OR DATA BEING RENDERED INACCURATE OR
LOSSES SUSTAINED BY YOU OR THIRD PARTIES OR A FAILURE OF THE PROGRAM
TO OPERATE WITH ANY OTHER PROGRAMS), EVEN IF SUCH HOLDER OR OTHER
PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

17. Interpretation of Sections 15 and 16.

If the disclaimer of warranty and limitation of liability provided
above cannot be given local legal effect according to their terms,
reviewing courts shall apply local law that most closely approximates
an absolute waiver of all civil liability in connection with the
Program, unless a warranty or assumption of liability accompanies a
copy of the Program in return for a fee.

END OF TERMS AND CONDITIONS

How to Apply These Terms to Your New Programs

If you develop a new program, and you want it to be of the greatest
possible use to the public, the best way to achieve this is to make it
free software which everyone can redistribute and change under these
terms.

To do so, attach the following notices to the program. It is safest to
    attach them to the start of each source file to most effectively
    state the exclusion of warranty; and each file should have at
    least the “copyright” line and a pointer to where the full notice
    is found.  <one line to give the program's name and a brief idea
    of what it does.> Copyright (C) <year> <name of author>

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>.

Also add information on how to contact you by electronic and paper
mail.  If the program does terminal interaction, make it output a
short notice like this when it starts in an interactive mode:

   <program>  Copyright (C) <year>  <name of author>
    This program comes with ABSOLUTELY NO WARRANTY; for details type `show w'.
    This is free software, and you are welcome to redistribute it
    under certain conditions; type `show c' for details.

The hypothetical commands `show w' and `show c' should show the
appropriate parts of the General Public License. Of course, your
program's commands might be different; for a GUI interface, you would
use an “about box”.

You should also get your employer (if you work as a programmer) or
school, if any, to sign a “copyright disclaimer” for the program, if
necessary. For more information on this, and how to apply and follow
the GNU GPL, see <https://www.gnu.org/licenses/>.

The GNU General Public License does not permit incorporating your
program into proprietary programs. If your program is a subroutine
library, you may consider it more useful to permit linking proprietary
applications with the library. If this is what you want to do, use the
GNU Lesser General Public License instead of this License. But first,
please read <https://www.gnu.org/licenses/why-not-lgpl.html>
================================================================================
<!-- END VERBATIM typst-assets-0.15.1 NOTICE -->
~~~~

## 2. `hayagriva 0.10.1`: NOTICE and CC BY-SA 3.0 CSL attribution

`hayagriva 0.10.1` is pulled in by `typst-library` with its default `archive` feature. It embeds 91 CSL citation styles (`archive/styles/*.cbor`) and 64 CSL locales (`archive/locales/*.cbor`) in the binary through `include_bytes!` (`src/csl/archive.rs`). Hayagriva's code is MIT OR Apache-2.0; the embedded CSL styles and locales are licensed under **Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0 Deed)**: <https://creativecommons.org/licenses/by-sa/3.0/>.

### 2.1 Upstream `NOTICE` (verbatim)

~~~~text
<!-- BEGIN VERBATIM hayagriva-0.10.1 NOTICE -->
Licenses for third party components used by this project can be found below.

================================================================================
The Creative Commons BY-SA 3.0 DEED License applies to:
* The CSL styles found in `tests/data/*`
* The CSL styles and locales found in `archive/`

https://creativecommons.org/licenses/by-sa/3.0/
<!-- END VERBATIM hayagriva-0.10.1 NOTICE -->
~~~~

### 2.2 Upstream attribution instructions (`hayagriva-0.10.1/README.md`, lines 279-291, verbatim)

~~~~markdown
## License

Hayagriva is licensed under a MIT / Apache 2.0 dual license.

Users and consumers of the library may choose which of those licenses they want
to apply whereas contributors have to accept that their code is in compliance
and distributed under the terms of both of these licenses.

Hayagriva includes CSL styles that are licensed as CC-BY-SA 3.0 Deed if the
`archive` feature is enabled. The file `styles.cbor.rkyv` is a collection of
these works and falls under this license. Retrieve attribution information by
deserializing it using the `styles` function and reading the `StyleInfo`
structs.
~~~~

Observation on this exact version: `hayagriva 0.10.1` does not contain a `styles.cbor.rkyv` file or a `StyleInfo` type (searched the whole crate: the only mentions of `rkyv` are in `README.md` and `CHANGELOG.md`). The README text is out of date; in this version each embedded style and locale is a separate CBOR file whose `info` map carries the attribution (authors, contributors, translators) and the `rights` license reference. Section 2.3 and 2.4 list that data, decoded directly from the embedded files.

### 2.3 Embedded CSL styles: attribution (91 files)

90 of the 91 styles declare `rights` = "This work is licensed under a Creative Commons Attribution-ShareAlike 3.0 License" (`http://creativecommons.org/licenses/by-sa/3.0/`). One style, `alphanumeric`, declares `MIT OR Apache-2.0` (it is Hayagriva's own). The CBOR files are a binary re-encoding of the original CSL XML styles; they are embedded unchanged in the `typst-lens` binary and are used only as data. Names and URIs are copied from each file's `info` map (e-mail addresses are omitted here).

| Style (`archive/styles/<name>.cbor`) | Title | Authors | Contributors | License |
|---|---|---|---|---|
| `alphanumeric` | Alphanumeric | Martin Haug; Laurenz Mädje |  | MIT OR Apache-2.0 |
| `american-anthropological-association` | American Anthropological Association | Sebastian Karcher | Mark Dingemanse | CC BY-SA 3.0 |
| `american-chemical-society` | ACS Guide 2022 revision | Julian Onions | Ivan Bushmarinov; Sebastian Karcher; Patrick O'Brien | CC BY-SA 3.0 |
| `american-geophysical-union` | American Geophysical Union | Julian Onions; Simon Kornblith | Bruce D'Arcus; Curtis M. Humphrey; Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Sebastian Karcher;  Brenton M. Wiernik | CC BY-SA 3.0 |
| `american-institute-of-aeronautics-and-astronautics` | American Institute of Aeronautics and Astronautics | Garrett Foster <http://sdoresearch.com> | Patrick O'Brien | CC BY-SA 3.0 |
| `american-institute-of-physics` | AIP Style Manual 4th edition | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky> | Patrick O'Brien | CC BY-SA 3.0 |
| `american-medical-association` | AMA Manual of Style 11th edition | Julian Onions <https://orcid.org/0000-0001-5192-6856> | Christian Pietsch <https://orcid.org/0000-0001-8778-1273>; Daniel W. Chan <https://orcid.org/0000-0002-8082-2316>; Patrick O'Brien; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | CC BY-SA 3.0 |
| `american-meteorological-society` | American Meteorological Society | Carl J. Schreck, III | Rintze Zelle <http://twitter.com/rintzezelle>; Patrick O'Brien <https://citationstyler.com/> | CC BY-SA 3.0 |
| `american-physics-society` | American Physical Society | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Brenton M. Wiernik | Anna C. Véron | CC BY-SA 3.0 |
| `american-physiological-society` | American Physiological Society | Michael Berkowitz | Sebastian Karcher; Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Patrick O'Brien | CC BY-SA 3.0 |
| `american-political-science-association` | APSA Style Manual revised 2018 edition | Julian Onions | Sebastian Karcher; Patrick O'Brien; Aaron Guerra | CC BY-SA 3.0 |
| `american-society-for-microbiology` | American Society for Microbiology | Julian Onions | Rintze Zelle <http://twitter.com/rintzezelle>; Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Charles Parnot <http://twitter.com/cparnot>; Patrick O'Brien | CC BY-SA 3.0 |
| `american-society-of-civil-engineers` | American Society of Civil Engineers | Rintze Zelle <http://twitter.com/rintzezelle> | Patrick O'Brien | CC BY-SA 3.0 |
| `american-society-of-mechanical-engineers` | American Society of Mechanical Engineers | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky> | Patrick O'Brien | CC BY-SA 3.0 |
| `american-sociological-association` | ASA Style Guide 6th/7th edition | Julian Onions | Patrick O'Brien | CC BY-SA 3.0 |
| `angewandte-chemie` | Angewandte Chemie International Edition | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky> | Sebastian Karcher; Patrick O'Brien | CC BY-SA 3.0 |
| `annual-reviews-author-date` | Annual Reviews (author-date) | Michael Berkowitz | Julian Onions; Rintze Zelle <http://twitter.com/rintzezelle>; Sebastian Karcher; Aurimas Vinckevicius; Brenton Wiernik | CC BY-SA 3.0 |
| `annual-reviews` | Annual Reviews (sorted by order of appearance) | Michael Berkowitz | Julian Onions; Rintze Zelle <http://twitter.com/rintzezelle>; Sebastian Karcher; Aurimas Vinckevicius | CC BY-SA 3.0 |
| `apa` | APA Style 7th edition | Brenton M. Wiernik <https://orcid.org/0000-0001-9560-6336>; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `associacao-brasileira-de-normas-tecnicas` | Associação Brasileira de Normas Técnicas (Português - Brasil) | Juliana Geyna Régis | Lucas Mation; Eduardo Michelotti Bettoni; Paulo Augusto Nascimento; Iuri Gavronski; José Antonio Meira da Rocha <http://meiradarocha.jor.br>; Mario José; Pedro P. Palazzo <https://palazzo.pt>; Daniel Corrêa Lobato | CC BY-SA 3.0 |
| `association-for-computing-machinery` | Association for Computing Machinery | Patrick O'Brien | Junliang Hu | CC BY-SA 3.0 |
| `biomed-central` | BioMed Central | Robert M Flight | Sebastian Karcher; Patrick O'Brien; Nour Edin Darwish | CC BY-SA 3.0 |
| `bmj` | BMJ | Sebastian Karcher | Sean Takats; Michael Berkowitz; Patrick O'Brien | CC BY-SA 3.0 |
| `bristol-university-press` | Bristol University Press | Patrick O'Brien |  | CC BY-SA 3.0 |
| `cell` | Cell | Adam Mark | Julian Onions; Aurimas Vinckevicius; Patrick O'Brien | CC BY-SA 3.0 |
| `chicago-author-date-17th-edition` | Chicago Manual of Style 17th edition (author-date) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `chicago-author-date` | Chicago Manual of Style 18th edition (author-date) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `chicago-fullnote-bibliography` | Chicago Manual of Style 17th edition (full note) | Julian Onions | Simon Kornblith; Elena Razlogova; Frank Bennett; Andrew Dunning <https://orcid.org/0000-0003-0464-5036>; Sebastian Karcher; Brenton M. Wiernik | CC BY-SA 3.0 |
| `chicago-note-bibliography` | Chicago Manual of Style 17th edition (note) | Julian Onions | Simon Kornblith; Elena Razlogova; Frank Bennett; Andrew Dunning <https://orcid.org/0000-0003-0464-5036>; Sebastian Karcher; Brenton M. Wiernik | CC BY-SA 3.0 |
| `chicago-notes-bibliography-subsequent-author-title-17th-edition` | Chicago Manual of Style 17th edition (notes and bibliography, subsequent author-title) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `chicago-notes-bibliography` | Chicago Manual of Style 18th edition (notes and bibliography) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `chicago-shortened-notes-bibliography` | Chicago Manual of Style 18th edition (shortened notes and bibliography) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `china-national-standard-gb-t-7714-2015-author-date` | China National Standard GB/T 7714-2015 (author-date, 中文) | 牛耕田 | Zeping Lee | CC BY-SA 3.0 |
| `china-national-standard-gb-t-7714-2015-note` | China National Standard GB/T 7714-2015 (note, 中文) | 牛耕田 | Zeping Lee | CC BY-SA 3.0 |
| `china-national-standard-gb-t-7714-2015-numeric` | China National Standard GB/T 7714-2015 (numeric, 中文) | 牛耕田 | Zeping Lee | CC BY-SA 3.0 |
| `chinese-gb7714-2005-numeric` | China National Standard GB/T 7714-2005 (numeric, 中文) | heromyth | Zeping Lee | CC BY-SA 3.0 |
| `copernicus-publications` | Copernicus Publications | Julian Onions | Didier Voisin; Patrick O'Brien; Johannes Wagner | CC BY-SA 3.0 |
| `council-of-science-editors-author-date` | Council of Science Editors, Name-Year 9th edition (author-date) | Patrick O'Brien |  | CC BY-SA 3.0 |
| `council-of-science-editors-brackets` | Council of Science Editors, Citation-Sequence (numeric, brackets) | Pavel Giverts |  | CC BY-SA 3.0 |
| `cse-citation-sequence-brackets-8th-edition` | CSE Manual: Scientific Style and Format 8th edition (citation-sequence, brackets) | Pavel Giverts |  | CC BY-SA 3.0 |
| `cse-name-year` | CSE Manual: Scientific Style and Format 9th edition (name-year) | Patrick O'Brien |  | CC BY-SA 3.0 |
| `current-opinion` | Current Opinion journals | David M. Kaplan |  | CC BY-SA 3.0 |
| `deutsche-gesellschaft-fur-psychologie` | Deutsche Gesellschaft für Psychologie 5. Auflage (Deutsch) | Daniel Hirsbrunner | Michael Zaugg; Patrick O'Brien; Tobias Stocker; Marius Steffen | CC BY-SA 3.0 |
| `deutsche-sprache` | Deutsche Sprache (Deutsch) | Philipp Zumstein |  | CC BY-SA 3.0 |
| `elsevier-harvard` | Elsevier (author-date/Harvard, with titles) | David Kaplan | Simon Kornblith; Bruce D'Arcus; Curtis M. Humphrey; Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Sebastian Karcher | CC BY-SA 3.0 |
| `elsevier-vancouver` | Elsevier - NLM/Vancouver (citation-sequence) | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky> |  | CC BY-SA 3.0 |
| `elsevier-with-titles` | Elsevier (numeric, with titles) | Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky> | Rintze Zelle <http://twitter.com/rintzezelle> | CC BY-SA 3.0 |
| `frontiers` | Frontiers journals | Sebastian Karcher | Julian Onions; Patrick O'Brien | CC BY-SA 3.0 |
| `future-medicine` | Future Medicine journals | Patrick O'Bien |  | CC BY-SA 3.0 |
| `future-science-group` | Future Science Group | Sebastian Karcher | Sean Takats; Michael Berkowitz; Patrick O'Brien | CC BY-SA 3.0 |
| `gost-r-7-0-5-2008-numeric` | Russian GOST R 7.0.5-2008 (numeric) | Yurkin Maxim <http://sites.google.com/site/yurkin/> | Andrew Voynov <https://codeberg.org/Andrew15-5> | CC BY-SA 3.0 |
| `harvard-cite-them-right` | Cite Them Right 12th edition (author-date/Harvard) | Patrick O'Brien |  | CC BY-SA 3.0 |
| `ieee` | IEEE Reference Guide version 11.29.2023 | Michael Berkowitz | Julian Onions; Rintze Zelle <http://twitter.com/rintzezelle>; Stephen Frank <http://www.zotero.org/sfrank>; Sebastian Karcher; Giuseppe Silano <http://giuseppesilano.net>; Patrick O'Brien; Brenton M. Wiernik; Oliver Couch; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | CC BY-SA 3.0 |
| `institute-of-physics-numeric` | Institute of Physics (numeric) | Sebastian Karcher |  | CC BY-SA 3.0 |
| `iso690-author-date-en` | ISO-690 (author-date, English) | Laure Mellifluo; Raphael Grolimund; Michel Hardegger |  | CC BY-SA 3.0 |
| `iso690-numeric-en` | ISO-690 (numeric, English) | Laure Mellifluo; Raphael Grolimund; Michel Hardegger |  | CC BY-SA 3.0 |
| `karger-journals` | Karger journals | Sebastian Karcher | Sean Takats; Michael Berkowitz; Patrick O'Brien | CC BY-SA 3.0 |
| `mary-ann-liebert-vancouver` | Mary Ann Liebert - NLM/Vancouver | Patrick O'Brien |  | CC BY-SA 3.0 |
| `mhra-notes` | MHRA Style Guide 4th edition (notes) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `modern-humanities-research-association-notes` | Modern Humanities Research Association 4th edition (notes) | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `modern-humanities-research-association` | Modern Humanities Research Association, 4th edition (note with bibliography) | Rintze Zelle <https://orcid.org/0000-0003-1779-8883>; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Patrick O'Brien | CC BY-SA 3.0 |
| `modern-language-association-8th-edition` | Modern Language Association 8th edition | Sebastian Karcher |  | CC BY-SA 3.0 |
| `modern-language-association` | MLA Handbook 9th edition (in-text citations) | Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | Patrick O'Brien | CC BY-SA 3.0 |
| `multidisciplinary-digital-publishing-institute` | Multidisciplinary Digital Publishing Institute | Sebastian Karcher | Patrick O'Brien; Johan van der Molen Moris; Szilárd Enyedi | CC BY-SA 3.0 |
| `nature` | Nature | Michael Berkowitz | Patrick O'Brien | CC BY-SA 3.0 |
| `nlm-citation-sequence-superscript` | NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence, superscript) | Michael Berkowitz; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | Petr Hlustik <https://orcid.org/0000-0002-1951-0671>; Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Charles Parnot <https://orcid.org/0000-0002-7346-5883>; Sean Takats <https://orcid.org/0000-0002-7851-5069> | CC BY-SA 3.0 |
| `nlm-citation-sequence` | NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence) | Michael Berkowitz; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> | Petr Hlustik <https://orcid.org/0000-0002-1951-0671>; Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Charles Parnot <https://orcid.org/0000-0002-7346-5883>; Sean Takats <https://orcid.org/0000-0002-7851-5069> | CC BY-SA 3.0 |
| `pensoft-journals` | Pensoft Journals | Brian Stucky; Teodor Georgiev |  | CC BY-SA 3.0 |
| `plos` | Public Library of Science | Sebastian Karcher | Patrick O'Brien | CC BY-SA 3.0 |
| `royal-society-of-chemistry` | Royal Society of Chemistry | Julian Onions | Ivan Bushmarinov; Steven R. Kirk; Patrick O'Brien | CC BY-SA 3.0 |
| `sage-vancouver` | SAGE - NLM/Vancouver | Michael Berkowitz | Sean Takats; Sebastian Karcher | CC BY-SA 3.0 |
| `sist02` | SIST02 (日本語) | Shoji Takahashi <http://www.mendeley.com/profiles/shoji-takahashi3/> | Eriko Amano <http://www.mendeley.com/profiles/eriko-amano/> | CC BY-SA 3.0 |
| `spie-journals` | SPIE journals | Yurkin Maxim <http://sites.google.com/site/yurkin/> |  | CC BY-SA 3.0 |
| `springer-basic-author-date` | Springer - Basic (author-date) | Jens Allmer <http://jens.allmer.de> | Sebastian Karcher | CC BY-SA 3.0 |
| `springer-basic-brackets` | Springer - Basic (numeric, brackets) | Charles Parnot <http://twitter.com/cparnot> |  | CC BY-SA 3.0 |
| `springer-fachzeitschriften-medizin-psychologie` | Springer - Fachzeitschriften Medizin Psychologie (Deutsch) | Philipp Zumstein <https://github.com/zuphilip> |  | CC BY-SA 3.0 |
| `springer-humanities-author-date` | Springer - Humanities (author-date) | Sebastian Karcher | Julian Onions; Richard Karnesky <http://arc.nucapt.northwestern.edu/Richard_Karnesky>; Charles Parnot <http://twitter.com/cparnot> | CC BY-SA 3.0 |
| `springer-lecture-notes-in-computer-science` | Springer - Lecture Notes in Computer Science | Ammar Memari | Mikko Ronkko | CC BY-SA 3.0 |
| `springer-mathphys-brackets` | Springer - MathPhys (numeric, brackets) | Charles Parnot <http://twitter.com/cparnot> |  | CC BY-SA 3.0 |
| `springer-socpsych-author-date` | Springer - SocPsych (author-date) | Charles Parnot <http://twitter.com/cparnot> |  | CC BY-SA 3.0 |
| `springer-vancouver-brackets` | Springer - NLM/Vancouver (citation-sequence, brackets) | Charles Parnot <http://twitter.com/cparnot> | Patrick O'Brien | CC BY-SA 3.0 |
| `taylor-and-francis-chicago-author-date` | Taylor & Francis Journals Standard Reference Style Guide: Chicago author-date version 2.0 | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |  | CC BY-SA 3.0 |
| `taylor-and-francis-national-library-of-medicine` | Taylor & Francis - NLM/Vancouver (citation-sequence, brackets) | Sebastian Karcher | Patrick O'Brien | CC BY-SA 3.0 |
| `the-institution-of-engineering-and-technology` | The Institution of Engineering and Technology | Sebastian Karcher |  | CC BY-SA 3.0 |
| `the-lancet` | The Lancet | Sebastian Karcher |  | CC BY-SA 3.0 |
| `thieme-german` | Thieme-German (Deutsch) | Sebastian Karcher | Michael Berkowitz; Sean Takats; Christoph Mann; Patrick O'Brien | CC BY-SA 3.0 |
| `trends-journals` | Trends journals | Adam Zeilinger | Julian Onions; Rintze Zelle <http://twitter.com/rintzezelle>; Stephen Frank <http://www.zotero.org/sfrank>; Michael Berkowitz; Thomas Kluyver; Patrick O'Brien | CC BY-SA 3.0 |
| `turabian-author-date` | Turabian 9th edition (author-date) | Tony Chuang | J. David Stark <https://www.jdavidstark.com/> | CC BY-SA 3.0 |
| `turabian-fullnote-bibliography-8th-edition` | Turabian 8th edition (full note) | Elena Razlogova | Sebastian Karcher; Brenton M. Wiernik | CC BY-SA 3.0 |
| `vancouver-superscript` | Vancouver (superscript) | Michael Berkowitz | Sean Takats; Sebastian Karcher | CC BY-SA 3.0 |
| `vancouver` | Vancouver | Michael Berkowitz | Sean Takats; Sebastian Karcher | CC BY-SA 3.0 |

### 2.4 Embedded CSL locales: attribution (64 files)

All 64 locales declare CC BY-SA 3.0 (`http://creativecommons.org/licenses/by-sa/3.0/`). Translators are copied from each file's `info` map (7 files list none).

| Locale (`archive/locales/<name>.cbor`) | Translators |
|---|---|
| `af-ZA` | (none listed) |
| `ar` | Mazen Amria; abdealikhurrum; Dr. Ayman Saleh |
| `bal-PK` | عثمان |
| `bg-BG` | Valeriya Simeonova <http://www.mendeley.com/profiles/valeriya-simeonova/> |
| `brh-PK` | عثمان |
| `ca-AD` | anidal; javimat; jotaemi |
| `cs-CZ` | nosaal; Andrew Dunning <https://orcid.org/0000-0003-0464-5036>; libora; Michal Hoftich |
| `cy-GB` | (none listed) |
| `da-DK` | Niels Erik Wille; Jonas Nyrup; hafnius; mufalab |
| `de-AT` | Till A. Heilmann; Georg Duffner; Sebastian Karcher; Sylvester Keil; jakov; Frank Bennett; Patrick O'Brien; Nicolas Chachereau |
| `de-CH` | Till A. Heilmann; Sylvester Keil; jakov; Sebastian Karcher; Patrick O'Brien; Nicolas Chachereau |
| `de-DE` | Till A. Heilmann; Ulrich; Rintze M. Zelle; Sebastian Karcher; jakov; Patrick O'Brien; Nicolas Chachereau |
| `el-GR` | thanasis57; dimtamb; Patrick O'Brien |
| `en-GB` | Andrew Dunning <https://orcid.org/0000-0003-0464-5036>; Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Rintze M. Zelle <https://orcid.org/0000-0003-1779-8883> |
| `en-US` | Andrew Dunning <https://orcid.org/0000-0003-0464-5036>; Sebastian Karcher <https://orcid.org/0000-0001-8249-7388>; Rintze M. Zelle <https://orcid.org/0000-0003-1779-8883>; Denis Meier; Brenton M. Wiernik <https://orcid.org/0000-0001-9560-6336> |
| `es-CL` | Scott Sadowsky <http://sadowsky.cl/> |
| `es-ES` | javimat |
| `es-MX` | Juan Ignacio Flores Salgado <https://www.mendeley.com/profiles/juan-ignacio-flores-salgado/> |
| `et-EE` | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |
| `eu` | Amaraun; Miren BZ |
| `fa-IR` | Hamed Heydari; abdealikhurrum |
| `fi-FI` | Janne Huovari; snissine; villelahtinen; Juhana Venäläinen; Tuomas Hietala; Luukas Pörtfors |
| `fr-CA` | Grégoire Colly; Collectif Zotero francophone |
| `fr-FR` | Grégoire Colly; Collectif Zotero francophone |
| `gl-ES` | Manuel Magán; David Cotelo Varela; Andrea Real |
| `he-IL` | roypeled1; dinkame |
| `hi-IN` | Neha Srivastava |
| `hr-HR` | tvrbanec |
| `hu-HU` | Miklos Vajna; Simon Farády |
| `hy-AM` | Hayk M. Kocharyan <https://orcid.org/0000-0002-1370-3325>; Marat M. Yavrumyan <https://orcid.org/0000-0002-9722-0653>; Armenian Language Technology Research Laboratory <https://github.com/RLALT> |
| `id-ID` | faizhabibullah; Deden Habibi; xbypass; mzaini30; rusli3 |
| `is-IS` | dadamaster; styrmirm; magnimarels |
| `it-IT` | Filippo Vomiero |
| `ja-JP` | Shoji Takahashi; cmplstofB |
| `km-KH` | (none listed) |
| `ko-KR` | (none listed) |
| `la` | Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |
| `lij-IT` | Jean Maillard |
| `lt-LT` | Valdemaras Klumbys |
| `lv-LV` | Andris Lupgins; Kristiāns Francis Cagulis; Andrew Dunning <https://orcid.org/0000-0003-0464-5036> |
| `mn-MN` | (none listed) |
| `ms-MY` | Fareed Sairi; Farah Diba Abu Bakar |
| `nb-NO` | Guttorm Flatabø; Stian Øby Johansen |
| `nl-NL` | Rintze M. Zelle <http://twitter.com/rintzezelle>; K. Avonts |
| `nn-NO` | Guttorm Flatabø; Stian Øby Johansen |
| `pa-PK` | عثمان |
| `pl-PL` | pAo; Michal; Pendzoncymisio; Natalia L; Kacper Kłosowski |
| `pt-BR` | José Antonio Meira da Rocha; Meira da Rocha; Renato Cirino; André Luiz Appel <https://orcid.org/0000-0002-9608-803X>; Isabelly Silva |
| `pt-PT` | Jonadabe PT; André Luiz Appel <https://orcid.org/0000-0002-9608-803X> |
| `ro-RO` | Nicolae Turcan; Alin Andrei Bălașa; Dorin Jorea |
| `ru-RU` | Alexei Kouprianov |
| `sk-SK` | Tomáš Ferianc; kohafan; Peter Kubala |
| `sl-SI` | Kristof Ostir; ratek1; Uroš Mikanovič |
| `sr-Cyrl-RS` | (none listed) |
| `sr-Latn-RS` | Nikola N. Grubor <nikola-grubor.github.io/> |
| `sr-RS` | (none listed) |
| `sv-SE` | torfeur; Sylvester Keil; Sebastian Karcher; Ulf Harnhammar |
| `th-TH` | Dusit Laohasinnarong; Watcharakorn Kaobath |
| `tl-PH` | leen p |
| `tr-TR` | ekizyener; Binici; cengiza; Muhammet Tarakçı; A. Harun Korkmaz |
| `uk-UA` | Bohdana Ivahnenko |
| `vi-VN` | dowens76; Hung Quoc Vo; Tran Quang Cuong |
| `zh-CN` | rongls; sati-bodhi; Heromyth; Zeping Lee; 韩小土; 韩敏义 |
| `zh-TW` | sati-bodhi |

### 2.5 What CC BY-SA 3.0 means here

The embedded styles and locales are re-encoded copies of CSL files; the attribution above and the license URI <https://creativecommons.org/licenses/by-sa/3.0/> accompany them. ShareAlike applies to the style/locale data and adaptations of it, not to the `typst-lens` program code (upstream Hayagriva makes the same distinction: the code stays MIT OR Apache-2.0). This is a plain-language reading by the maintainers, not legal advice.

`citationberg 0.7.0` (the CSL parser used by Hayagriva) ships a `NOTICE` that lists CC BY-SA 3.0 for CSL test data under `tests/`; those test files are not part of the published crate and are not embedded in `typst-lens`. Its text is reproduced in section 4.6.

## 3. Vendored OpenSSL (`openssl-src` / OpenSSL 3.x, `--features vendor-openssl`)

When built with `--features vendor-openssl` (`typst-kit/vendor-openssl`; used for the static Linux musl release binaries), which enables `openssl/vendored`, so `openssl-sys` compiles and statically links the OpenSSL sources bundled in the `openssl-src 300.6.1+3.6.3` crate, i.e. **OpenSSL 3.6.3** (`openssl/VERSION.dat`: `MAJOR=3`, `MINOR=6`, `PATCH=3`, released 9 Jun 2026). OpenSSL 3.x is licensed under the **Apache License, Version 2.0**; the crate ships it as `openssl/LICENSE.txt` (reproduced verbatim below). The crate contains no separate `NOTICE` file. The Rust build glue in `openssl-src` is `MIT OR Apache-2.0` (Copyright (c) 2014 Alex Crichton; texts in section 4.6). Default builds do not compile OpenSSL: they link the system library dynamically through `openssl-sys 0.9.118`, which is then not redistributed by `typst-lens`.

~~~~text
<!-- BEGIN VERBATIM openssl-src-300.6.1+3.6.3 openssl/LICENSE.txt -->

                                 Apache License
                           Version 2.0, January 2004
                        https://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS
<!-- END VERBATIM openssl-src-300.6.1+3.6.3 openssl/LICENSE.txt -->
~~~~

## 4. Embedded Data & Transitive Rust Dependency Inventory (generated from `Cargo.lock`)

### 4.1 Method and scope

`Cargo.lock` pins 373 packages: `typst-lens` itself plus 372 third-party crates from crates.io. For every one of them the license expression was read from the `Cargo.toml` of the exact pinned version in the Cargo registry cache; license files were read from the same directories. Two crates (`anstyle-wincon 3.0.12`, `once_cell_polyfill 1.70.2`; neither is linked on Linux) were not in the local cache; their license expression comes from the crates.io API metadata, whose checksum matches the `Cargo.lock` entry. Build scope was determined with `cargo tree --locked --offline -e normal,build` for `x86_64-unknown-linux-gnu` and `x86_64-unknown-linux-musl` (identical sets) with and without `--features vendor-openssl`, plus a reachability walk over the `Cargo.lock` dependency graph from the non-dev dependencies of `typst-lens`.

| Scope | Crates | Meaning |
|---|---|---|
| **Linux default** | 323 | Linked into Linux builds with default features (also with `vendor-openssl`). |
| **`vendor-openssl` only** | 1 | Additional crate compiled only with `--features vendor-openssl` (`openssl-src`). |
| **Other targets / inactive features** | 39 | In `Cargo.lock` and reachable from non-dev dependencies, but not part of the Linux build graph (Windows, macOS, UEFI or other target-specific or optional-feature dependencies). They may be linked into non-Linux release binaries. |
| **Development only** | 9 | Only reachable through `[dev-dependencies]` (tests). Not part of any distributed binary; listed for completeness. |
| **Total third-party** | 372 | |

The `typst` crates (`typst`, `typst-eval`, `typst-html`, `typst-kit`, `typst-layout`, `typst-library`, `typst-macros`, `typst-realize`, `typst-svg`, `typst-syntax`, `typst-timing`, `typst-utils`, `typst-assets`) are all version `0.15.1` and Apache-2.0 (`Cargo.toml` of each). Their crates carry no separate license file (except `typst-assets`), so the Typst license is the Apache-2.0 text in this repository's `LICENSE`.

### 4.2 Crates that embed data (not only code)

| Crate | Version | Embedded data | License of code | Where the data licenses are reproduced |
|---|---|---|---|---|
| `typst-assets` | 0.15.1 | 31 fonts, 3 ICC profiles, ICU CJ segmentation data, HTML/MathML tables | Apache-2.0 | Section 1 |
| `hayagriva` | 0.10.1 | 91 CSL styles, 64 CSL locales (CC BY-SA 3.0) | MIT OR Apache-2.0 | Section 2 |
| `hypher` | 0.1.8 | 48 compiled hyphenation pattern tries derived from TeX patterns (various licenses) | MIT OR Apache-2.0 | Section 4.4 |
| `two-face` | 0.4.5 | Sublime syntax definitions (59 license files) and 11 color themes with their own licenses | MIT OR Apache-2.0 | Section 4.3 |
| `syntect` | 5.3.0 | Syntax-highlighting engine used by Typst's `raw` blocks; the crate's bundled `assets/*.packdump` belong to its `default-syntaxes` / `default-themes` features, which `typst-library` does not enable (features used: `parsing`, `regex-fancy`, `plist-load`, `yaml-load`, ...) | MIT | Section 4.6 (MIT) |
| `icu_collator_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `icu_locale_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `icu_locale_fallback_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `icu_normalizer_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `icu_properties_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `icu_segmenter_data` | 2.4.0 | Unicode / CLDR derived data compiled into Rust code | Unicode-3.0 | Section 4.6 (Unicode-3.0) |
| `unicode-bidi` | 0.3.18 | Unicode character property tables | MIT OR Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-bidi-mirroring` | 0.4.0 | Unicode character property tables | MIT/Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-ccc` | 0.4.0 | Unicode character property tables | MIT/Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-ident` | 1.0.27 | Unicode character property tables | (MIT OR Apache-2.0) AND Unicode-3.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-math-class` | 0.1.0 | Unicode character property tables | MIT OR Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-normalization` | 0.1.26 | Unicode character property tables | (MIT OR Apache-2.0) AND Unicode-3.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-properties` | 0.1.5 | Unicode character property tables | (MIT OR Apache-2.0) AND Unicode-3.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-script` | 0.5.9 | Unicode character property tables | MIT OR Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-segmentation` | 1.14.0 | Unicode character property tables | MIT OR Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-vo` | 0.1.0 | Unicode character property tables | MIT/Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `unicode-width` | 0.1.14 | Unicode character property tables | MIT OR Apache-2.0 | Section 4.6 (`LICENSE-UNICODE` / MIT / Apache-2.0) |
| `option-ext` | 0.2.0 | None (code only); **MPL-2.0**, used unmodified. Pulled in via `typst-kit` -> `dirs` -> `dirs-sys`. | MPL-2.0 | Section 4.6 (MPL-2.0, verbatim) |
| `codespan-reporting` | 0.11.1 | None (code only); used directly by `typst-lens` for diagnostics | Apache-2.0 | Apache-2.0 (`LICENSE`) |

Source availability for the MPL-2.0 component: `option-ext 0.2.0` is used unmodified; its source is available from <https://github.com/soc/option-ext> and from <https://crates.io/crates/option-ext/0.2.0>. The MPL-2.0 text is reproduced in section 4.6; MPL-2.0 applies only to `option-ext`'s own files.

### 4.3 `two-face 0.4.5`: licenses of the embedded syntax definitions and themes (verbatim)

`two-face 0.4.5` (used by `typst-library` with `syntect-fancy`) embeds `bat`'s Sublime syntax definitions and themes. Its license files for these assets are stored in the crate as `generated/acknowledgements_full.bin` (zlib-compressed `syntect` dump). The 70 entries below (59 syntax and 11 theme license files) were decoded from that file of the pinned crate and are reproduced verbatim (line endings normalized to LF); the heading is the relative path inside the `bat` asset tree. The same material is published at <https://github.com/CosmicHorrorDev/two-face/blob/v0.4.5/generated/acknowledgements_full.md>. Code of `two-face` and `bat`: MIT OR Apache-2.0.

#### `syntaxes/01_Packages/Rust/LICENSE.txt`

~~~~text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/AWK/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2012-2014 John Nilsson

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Ada/LICENSE`

~~~~text
MIT License

Copyright (c) 2020 Simon Rowe

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Apache/LICENSE`

~~~~text
Copyright (c) 2012, Colin T.A. Gray
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

The views and conclusions contained in the software and documentation are those
of the authors and should not be interpreted as representing official policies,
either expressed or implied, of this project.
~~~~

#### `syntaxes/02_Extra/AsciiDoc/LICENSE`

~~~~text
The MIT License

Copyright 2014 Matt Neuburg <http://www.apeth.net/matt/default.html>
Copyright 2015 Jakub Jirutka <jakub@jirutka.cz> and the Asciidoctor Project.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/CFML/LICENSE.md`

~~~~text
The MIT License (MIT)

Copyright (c) 2015

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/CMake/LICENSE`

~~~~text
MIT License

Copyright (c) 2012-2020 The Sublime CMake authors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/CoffeeScript/LICENSE`

~~~~text
MIT License

Copyright (c) 2019 sustained

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Crontab/LICENSE`

~~~~text
MIT License

Copyright (c) 2018 Varun Nayyar
Copyright (c) 2019 Michael Lyons

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Crontab/cron_descriptor/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2016 Adam Schubert

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Crystal/LICENSE`

~~~~text
Copyright 2014-2015 Manas Technology Solutions.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

#### `syntaxes/02_Extra/Dart/LICENSE`

~~~~text
Copyright (c) 2020

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE
OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Docker/LICENSE`

~~~~text
The MIT License (MIT)

Copyright 2014 Asbjorn Enge

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/DotENV/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2016 Zayn Ali

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

~~~~

#### `syntaxes/02_Extra/Elixir/LICENSE`

~~~~text
MIT License

Copyright (c) 2017 Po Chen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Elm/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013-2014 Alex Neslusan

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Email/LICENSE.md`

~~~~text
The MIT License (MIT)

Copyright (c) 2020 Mario Zaizar

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Fish/LICENSE`

~~~~text
MIT License

Copyright (c) 2017 Phidica Veia

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Groff/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013 carsonoid

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/HTML (Twig)/LICENSE`

~~~~text
Copyright (c) 2014, Andrew Fricke
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* The names of its contributors may not be used to endorse or promote products
  derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

#### `syntaxes/02_Extra/JavaScript (Babel)/LICENSE`

~~~~text
Copyright (c) 2015 Andres Suarez

MIT License

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Jsonnet/LICENSE`

~~~~text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "{}"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright {yyyy} {name of copyright owner}

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
~~~~

#### `syntaxes/02_Extra/Julia/LICENSE`

~~~~text
MIT License

Copyright (c) 2016-2021 Viktor Qvarfordt and other contributors
https://github.com/JuliaLang/julia-sublime/contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Kotlin/LICENSE`

~~~~text

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2012-2014 Vladimir Kostyukov

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
~~~~

#### `syntaxes/02_Extra/LLVM/LICENSE.txt`

~~~~text
Copyright (c) 2013 Peter Zotov  <whitequark@whitequark.org>

MIT License

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Lean/LICENSE`

~~~~text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

~~~~

#### `syntaxes/02_Extra/LiveScript/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2012 Paul Miller (http://paulmillr.com/), Jeremy Ashkenas

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/MediaWiki/license.md`

~~~~text
## License:
Copyright (c) 2012 Anton S. Gnidenko (aka tosher)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software,
and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF
CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

## External licenses
This project uses code from other open source projects which may include licenses of their own.
~~~~

#### `syntaxes/02_Extra/NSIS/LICENSE`

~~~~text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "{}"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2014 Sublime HQ Pty Ltd

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
~~~~

#### `syntaxes/02_Extra/Nginx/LICENSE.md`

~~~~text
The MIT License (MIT)
=====================

The MIT License (MIT)

Copyright (c) 2014 Brandon Wamboldt

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Ninja/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2015 K. Adam Christensen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Nix/LICENSE`

~~~~text
The MIT License (MIT)
Copyright (c) 2016 Wout Mertens

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Org mode/LICENSE`

~~~~text
Copyright (c) 2014, Jez Cope
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

#### `syntaxes/02_Extra/PowerShell/LICENSE`

~~~~text
Copyright (c) Microsoft Corporation

All rights reserved.

MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Protobuf/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013-2014 Yuxi Evan You

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Puppet/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2014 Peter Souter

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/PureScript/NOTICE`

~~~~text
Copyright (c) 2017 b123400

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/QML/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013 Sergey Kozlov

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Robot/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2016 Andriy Hrytskiv Tatu Aalto

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/SCSS_Sass/LICENSE`

~~~~text
MIT License

Copyright (c) 2018 Koen Lageveen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/SLS/LICENSE`

~~~~text
   Sublime Text - syntax highlighting and snippets

   Copyright 2014-2015 SaltStack Team

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.

~~~~

#### `syntaxes/02_Extra/Slim/LICENSE`

~~~~text
The MIT License

Copyright (c) 2014 Slim Team

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Stylus/LICENSE`

~~~~text
Stylus Package for Sublime Text
Copyright (c) 2011-2013 Billy Moon <billy@itaccess.org>

Includes Stylus Language Definition for Sublime Text
Copyright (c) 2013 Dmitriy Kubyshkin <dmitriy@kubyshkin.ru>

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/SublimeEthereum/LICENSE`

~~~~text
MIT License

Copyright (c) 2015+ uniqpath

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Svelte/LICENSE`

~~~~text
MIT License

Copyright (c) 2018 Cornelius Ukena

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Swift/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2014 Matthew Alexander <matt@queg.net>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/SystemVerilog/LICENSE`

~~~~text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "{}"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright 2014 Clams

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
~~~~

#### `syntaxes/02_Extra/TOML/LICENSE`

~~~~text
MIT License

Copyright (c) 2021 Jason Williams

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Terraform/LICENSE`

~~~~text
MIT License

Copyright (c) 2016 Alex Louden

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/TypeScript/LICENSE`

~~~~text
Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "{}"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright {yyyy} {name of copyright owner}

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.

~~~~

#### `syntaxes/02_Extra/VimL/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2014 Salvatore Gentile

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Vue/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013-2016 Evan You

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/Zig/LICENSE`

~~~~text
The MIT License (Expat)

Copyright (c) 2018 Jeff Fowler

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.

~~~~

#### `syntaxes/02_Extra/cmd-help/LICENSE.txt`

~~~~text
MIT License

Copyright (c) 2022-2024 Víctor González Prieto

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/gnuplot/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2014 hesstobi

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/hosts/LICENSE.md`

~~~~text
MIT License (MIT)
=====================

The MIT License (MIT)

Copyright (c) 2015 Brandon Wamboldt

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `syntaxes/02_Extra/http-request-response/LICENSE`

~~~~text
MIT License

Copyright (c) 2021 Keith Hall

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/varlink/LICENSE`

~~~~text
MIT License

Copyright (c) 2019 

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `syntaxes/02_Extra/vscode-wgsl/LICENSE`

~~~~text
MIT License

Copyright (c) 2021 Bartłomiej Maryńczak

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/1337-Scheme/LICENSE`

~~~~text
MIT License

Copyright (c) 2017 Mark Herpich

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/Coldark/LICENSE`

~~~~text
MIT License

Copyright (c) 2020 Armand Philippot

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/Nord-sublime/LICENSE`

~~~~text
MIT License (MIT)

Copyright (c) 2016-present Sven Greb <development@svengreb.de> (https://www.svengreb.de)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/Solarized/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2016 Koen Lageveen

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/TwoDark/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013 Gadzhi Kharkharov

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### `themes/dracula-sublime/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013-present Dracula Theme

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/gruvbox/LICENSE`

~~~~text
MIT License

Copyright (c) 2020 Subhaditya Nath

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/onehalf/LICENSE.txt`

~~~~text
MIT License

Copyright (c) 2019 Son A. Pham <sp@sonpham.me>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/sublime-monokai-extended/LICENSE`

~~~~text
The MIT License (MIT)

Copyright (c) 2013-2016, Jon Schlinkert.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

#### `themes/sublime-snazzy/LICENSE`

~~~~text
MIT License

Copyright (c) 2024 greggb

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

#### `themes/zenburn/LICENSE`

~~~~text
Copyright (c) 2014, Colin T.A. Gray
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

The views and conclusions contained in the software and documentation are those
of the authors and should not be interpreted as representing official policies,
either expressed or implied, of this project.
~~~~

### 4.4 `hypher 0.1.8`: licenses of the embedded hyphenation patterns

`hypher` compiles 48 TeX hyphenation pattern files (`patterns/hyph-*.tex`) into the tries stored in the crate (`tries/*.bin`) that `typst-layout` embeds. The `hypher` code is MIT OR Apache-2.0; the pattern files carry their own licenses (the crate README names LPPL, MPL, MIT and BSD-3). The pattern sources are not part of the published crate. They were fetched from the upstream repository at the commit recorded in the crate's `.cargo_vcs_info.json` (`d81cc506416bffef2a75ee2dc969d4b41bc36613`, tag `v0.1.8`) and the leading comment header of each file (copyright and license statements; at most the first 80 lines) is reproduced verbatim below.

#### `patterns/hyph-af.tex`

~~~~text
% title: Hyphenation patterns for Afrikaans
% copyright: Copyright (C) 2013 Tilla Fick and Chris Swanepoel
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Afrikaans
%     tag: af
% version: 1.0 (September 2013)
% authors:
%     -
%         name: Tilla Fick
%         contact: fickm (at) unisa.ac.za
%     -
%         name: Chris Swanepoel
%         contact: swanecj (at) unisa.ac.za
%     -
%         email: hyphen (at) rekenaar (dot) net
% licence:
%     name: LPPL
%     version: 1.3
%     or_later: true
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
%     typesetting:
%         left: 1
%         right: 2
% changes:
%     - 2013-10-08 Latest change
% texlive:
%     encoding: ec
%     babelname: afrikaans
%     message: Afrikaans hyphenation patterns
%     description: |-
%         Hyphenation patterns for Afrikaans in T1/EC and UTF-8 encodings.
%         OpenOffice includes older patterns created by a different author,
%         but the patterns packaged with TeX are considered superior in quality.
% ==========================================
% These patterns were generated with Opatgen from a lexicon
% of 183 000 syllabified Afrikaans words.
%
% Define lefthyphenmin to one and righthyphenmin to two
% (although righthyphenmin could technically be made one,
%  in almost all cases a value of two gives better results)
%
~~~~

#### `patterns/hyph-as.tex`

~~~~text
% title: Hyphenation patterns for Assamese
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Assamese
%     tag: as
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: assamese
%     message: Assamese hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-be.tex`

~~~~text
% title: Hyphenation patterns for Belarusian
% copyright: Copyright (C) 2016 Maksim Salau
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/hyphenation/hyph-be
% language:
%     name: Belarusian
%     tag: be
% version: 1.01 (October 2016)
% authors:
%   -
%     name: Maksim Salau
%     contact: maksim.salau (at) gmail.com
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% licence:
%     name: MIT
%     url: https://opensource.org/licenses/MIT
%     text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
% changes:
%     - Version 1.01 <2016/10/03> Added YAML header
%     - Version 1.00 <2016/09/29> Initial version
% texlive:
%     encoding: t2a
%     babelname: belarusian
%     message: Belarusian hyphenation patterns
%     description:
%         Belarusian hyphenation patterns in T2A and UTF-8 encodings
% ==========================================
%
% Many thanks to Aleś Bułojčyk <alex73mail@gmail.com> and
% Sviatlana Liasovich <xelj.gjkz@bk.ru> for their work on
% Belarusian hyphenation dictionary for OpenOffice.
% http://extensions.services.openoffice.org/en/project/dict-be-official
%
% Створана адпаведна правілаў, зацверджаных законам
% ад 23 лiпеня 2008 г. No 420-З
% Аб Правiлах беларускай арфаграфii i пунктуацыi
% http://academy.edu.by/files/zak_420-3.pdf
%
% РАЗДЗЕЛ I. АРФАГРАФIЯ
% ГЛАВА 8 ПРАВIЛЫ ПЕРАНОСУ
% § 41. Правiлы пераносу простых, складаных, складанаскарочаных слоў,
%       умоўных графiчных скарачэнняў i iншых знакаў
%
% Based on rules approved by the law No 420-3 dated 23 July 2008
% About Belarusian orthography and punctuation
%
~~~~

#### `patterns/hyph-bg.tex`

~~~~text
% copyright: Copyright (C) 2000, 2004, 2017 Anton Zinoviev
% title: Hyphenation patterns for Bulgarian
% version: 21 October 2017
% language:
%     name: Bulgarian
%     tag: bg
% notice: >
%     This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
%     The Bulgarian patterns used to come from another file,
%     by Georgi Boshnakov, named bghyphen.tex
% authors:
%     -
%         name: Anton Zinoviev
%         contact: anton:lml.bas.bg
% licence:
%     text: > # Seems equivalent to 3-clause BSD
%         This software may be used, modified, copied, distributed, and sold,
%         both in source and binary form provided that the above copyright
%         notice and these terms are retained. The name of the author may not
%         be used to endorse or promote products derived from this software
%         without prior permission.  THIS SOFTWARE IS PROVIDES "AS IS" AND
%         ANY EXPRESS OR IMPLIED WARRANTIES ARE DISCLAIMED.  IN NO EVENT
%         SHALL THE AUTHOR BE LIABLE FOR ANY DAMAGES ARISING IN ANY WAY OUT
%         OF THE USE OF THIS SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes: See below
% texlive:
%     encoding: t2a
%     message: Bulgarian hyphenation patterns
%     description: Hyphenation patterns for Bulgarian in T2A and UTF-8 encodings.
%     babelname: bulgarian
% ==========================================
% Copyright (C) 2000,2004,2017 by Anton Zinoviev <anton@lml.bas.bg>
%
% This software may be used, modified, copied, distributed, and sold,
% both in source and binary form provided that the above copyright
% notice and these terms are retained. The name of the author may not
% be used to endorse or promote products derived from this software
% without prior permission.  THIS SOFTWARE IS PROVIDES "AS IS" AND
% ANY EXPRESS OR IMPLIED WARRANTIES ARE DISCLAIMED.  IN NO EVENT
% SHALL THE AUTHOR BE LIABLE FOR ANY DAMAGES ARISING IN ANY WAY OUT
% OF THE USE OF THIS SOFTWARE.
%
% Bulgarian hyphenation patterns
%
% Generated by ./hyph-bg.sh --safe-morphology --standalone-tex
%
% Both left and right hyphenmins should be set to 2.
%
% % Automated Bulgarian Hyphenation
% % Anton Zinoviev
% % 21 October 2017
% 
% Principles of the Bulgarian hyphenation
% =======================================
% 
% One specificity of the Bulgarian language is that the average length
% of the words is greater than in English.  When typesetting a Bulgarian
% text, hyphenation is more important than when typesetting an English
% text.  Knuth's algorithm for line-breaking is such that in most
% English paragraphs no hyphenation will be used.  With a Bulgarian
% text, however, even the Knuth's algorithm will use hyphenation in most
% paragraphs.  Hyphenation becomes an absolute necessity if we want to
% obtain nice, justified paragraphs when using a software with dumb
% line-breaking algorithm, such as LibreOffice.
% 
% According to Decree 936 of the Council of Ministers promulgated on 27
% November 1950, the Institute for Bulgarian Language at the Bulgarian
% Academy of Sciences is authorised to publish the rules of the
% orthography of the Bulgarian language (within certain limits).
% 
% Hyphenation rules between 1945 and 1983
% ---------------------------------------
% 
% Between 1945 and 1983 Bulgarian used syllable hyphenation with two
% morphological exceptions: hyphenation is preferred between a prefix
~~~~

#### `patterns/hyph-bn.tex`

~~~~text
% title: Hyphenation patterns for Bengali
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Bengali
%     tag: bn
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: bengali
%     message: Bengali hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-ca.tex`

~~~~text
% This is a modified version of `cahyph.tex' for use with Typst's hypher. The
% `n` compatibility command has been removed and the ^^ notation has been
% resolved. We also removed non-pattern exceptions. The original file has been
% retrieved from
% https://ftp.uni-bayreuth.de/packages/TeX/languages/hyphenation/cahyph.tex on
% February 27, 2024. The modification has been made by Martin Haug on the same
% day.
%
% Hyphenation patterns for Catalan.
% This is version 1.11
% Compiled by Gon\c{c}al Badenes and Francina Turon,
%       December 1991-January 1995.
%
% Copyright (C) 1991-2003 Gon\c{c}al Badenes
%
% -----------------------------------------------------------------
% IMPORTANT NOTICE:
%
% This program can be redistributed and/or modified under the terms
% of the LaTeX Project Public License Distributed from CTAN
% archives in directory macros/latex/base/lppl.txt; either
% version 1 of the License, or any later version.
% -----------------------------------------------------------------
%
%%% ====================================================================
%%%  @TeX-hyphen-file{
%%%     author          = "Gon\c{c}al Badenes",
%%%     version         = "1.11",
%%%     date            = "15 July 2003",
%%%     time            = "15:08:12 CET",
%%%     filename        = "cahyph.tex",
%%%     email           = "g.badenes@ieee.org",
%%%     codetable       = "ISO/ASCII",
%%%     keywords        = "TeX, hyphen, catalan",
%%%     supported       = "yes",
%%%     abstract        = "Catalan hyphenation patterns",
%%%     docstring       = "This file contains the hyphenation patterns
%%%                        for the catalan language",
%%%  }
%%% ====================================================================
%
% NOTICE: Version 1.11 is identical to version 1.10 (issued on January 17,
%         1995) except for the updated copyright notice above.
%
% The macros used were created for ghyph31.tex by Bernd Raichle (see the
% German hyphenation pattern files for further details)
%
% This patterns have been created using standard, conservative
% hyphenation rules for catalan. The results have refined running them
% through patgen. In that way, the number of hits has been increased.
%
% These rules produce no wrong patterns (Results checked against the
% ``Diccionari Ortogr\`afic i de Pron\'uncia'', Enciclop\`edia
% Catalana. The percentage of valid hyphen misses is lower than 1%
%
% Some of the patterns below represent combinations that never
% happen in Catalan. We have tried to keep them to a minimum.
%
% *** IMPORTANT ***
% \lefthyphenmin and \righthyphenmin should be set to 2 and 2
% respectively. If you set them below these values incorrect breaks
% will happen (specially at the beginning of foreign words and words
% which begin with some prefixes).
% *** IMPORTANT ***
%
% Please report any problem you might have to the authors!!!
%
~~~~

#### `patterns/hyph-cs-sojka.tex`

~~~~text
% Authors: Petr Sojka <sojka (at) fi.muni.cz>, Ondrej Sojka <454904 (at) mail.muni.cz>
% 
% Version: 2021-07-21
% Czechoslovak hyphenation patterns
% Generated with correct optimized parameters (cs-sojka-correctoptimized.par)
% For further information, see TUGboat issue with proceedings of TUG 2021
% For source code, see github.com/tensojka/cshyphen
%
%
% MIT License
% Copyright (c) 2019 Sojka
% Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
% The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
%
~~~~

#### `patterns/hyph-da.tex`

~~~~text
% title: Hyphenation patterns for Danish
% copyright: Copyright (C) 1994 Frank Jensen
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Danish
%     tag: da
% version: 2011-01-11
% authors:
%   -
%     name: Frank Jensen
%     contact: frank.jensen (at) hugin.com
% licence:
%     - This file is available under any of these licences:
%     -
%         name: LPPL
%         version: 1.3
%         or_later: true
%         url: http://www.latex-project.org/lppl/lppl-1-3.html
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 2011-01-11 - remove support for OT1 encoding
% texlive:
%     encoding: ec
%     babelname: danish
%     legacy_patterns: dkhyph.tex
%     message: Danish hyphenation patterns
%     description: Hyphenation patterns for Danish in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-de-1996.tex`

~~~~text
% title: German Hyphenation Patterns (Reformed Orthography, 2006)
%
% notice: TeX-Trennmuster für die reformierte (2006) deutsche Rechtschreibung
%
% version: 2024-02-28
%
% authors:
%   -
%     name:    Deutschsprachige Trennmustermannschaft
%     contact: trennmuster@dante.de
%
% copyright: Copyright (c) 2013-2024
%            Stephan Hennig, Werner Lemberg, Günter Milde,
%            Sander van Geloven, Georg Pfeiffer, Gisbert W. Selke,
%            Tobias Wendorf, Keno Wehr
%
% licence:
%     name: MIT
%     url:  https://opensource.org/licenses/mit-license.php
%     text: >
%           Permission is hereby granted, free of charge, to any person
%           obtaining a copy of this software and associated documentation
%           files (the “Software”), to deal in the Software without
%           restriction, including without limitation the rights to use,
%           copy, modify, merge, publish, distribute, sublicense, and/or
%           sell copies of the Software, and to permit persons to whom the
%           Software is furnished to do so, subject to the following
%           conditions:
%
%           The above copyright notice and this permission notice shall be
%           included in all copies or substantial portions of the Software.
%
%           THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%           EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%           OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%           NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%           HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%           WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%           FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%           OTHER DEALINGS IN THE SOFTWARE.
%
% source: https://repo.or.cz/w/wortliste.git?a=commit;h=304aaa2188a75e57afe36bad0443d90a9c715b8e
%
% language:
%     name: German, reformed spelling
%     tag:  de-1996
%
% hyphenmins:
%     generation:
%         left:  2
%         right: 2
%     typesetting:
%         left:  2
%         right: 2
%
% texlive:
%     encoding: ec
%     babelname: ngerman
%     use_old_patterns_comment: Kept for the sake of backward compatibility, but newer and better patterns by WL are available.
%     legacy_patterns: dehyphn.tex
%     message: German hyphenation patterns (reformed orthography)
%     package: german
%
% ===========================================================================
~~~~

#### `patterns/hyph-el-monoton.tex`

~~~~text
% title: Hyphenation patterns for Modern Greek, monotonic
% copyright: Copyright (C) 2008-2011 Dimitrios Filippou
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Modern Greek, monotonic spelling
%     tag: el-monoton
% version: 5.0
% authors:
%   -
%     name: Dimitrios Filippou
%     contact: dimitrios.filippou (at) riotinto.com
% licence:
%     name: LPPL
%     url: https://latex-project.org/lppl/
% hyphenmins:
%     typesetting:
%         left: 1
%         right: 1
% changes:
%     - Created:       June 6, 2008
%     - Last modified: Sept. 12, 2011
% texlive:
%     babelname: monogreek
%     use_old_patterns_comment: Old patterns work in a different way, one-to-one conversion from UTF-8 is not possible.
%     legacy_patterns: grmhyph5.tex
%     message: Hyphenation patterns for uni-accent (monotonic) Modern Greek
%     package: greek
% ==========================================
% This file was first created by mechanical translation from
% GRMhyph5.tex via "elhyph-utf8 -m -c" (version 0.1 by Peter
% Heslin -- p.j.heslin at durham dot ac dot uk). Some additions
% were also made by hand.
%
% Created by Dimitrios Filippou with some ideas borrowed from
% Yannis Haralambous, Kostis Dryllerakis and Claudio Beccari.
% Mojca Miklavec adapted it for the "hyph-utf8" package.
%
% These hyphenation patterns are explained in "modern.pdf", which
% can be found in the "elhyphen" or "hyphenation-greek" package.
%
% Documentation in English can be found in: D. Filippou,
% "Hyphenation patterns for Ancient and Modern Greek," in
% "TeX, XML, and Digital Typography" (A. Syropoulos et al.,
% eds.), Lecture Notes in Computer Science 3130, Springer-Verlag
% Berlin-Heidelberg, 2004. ISBN 3-540-22801-2.
%
~~~~

#### `patterns/hyph-en-us.tex`

~~~~text
% title: Hyphenation patterns for American English
% copyright: Copyright (C) 1990, 2004, 2005 Gerard D.C. Kuiken
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: English, American spelling
%     tag: en-us
% version: 2005-05-30
% authors:
%   -
%     name: Gerard D.C. Kuiken
% licence:
%     text: >
%         Copying and distribution of this file, with or without modification,
%         are permitted in any medium without royalty provided the copyright
%         notice and this notice are preserved.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 3
% changes:
%     March 1, 1990 Initial release
%     May 30, 2005 Added copyright notice, no patterns change.
% texlive:
%     encoding: ascii
%     babelname: usenglishmax
%     legacy_patterns: ushyphmax.tex
%     message: Hyphenation patterns for American English
%     package: english
% known_bugs:
%     de-mo-c-rat: 'instead of dem-o-crat (see GitHub issue #15)'
% ==========================================
%
% ushyphmax.tex -- patterns for more hyphenation pattern memory (12000+).
% Also known as ushyphen.max.
%
% Needs extended pattern memory.
% Hyphenation trie becomes 7283 with 377 ops.
%
% These patterns are based on the Hyphenation Exception Log
% published in TUGboat, Volume 10 (1989), No. 3, pp. 337-341,
% and a large number of incorrectly hyphenated words not yet published.
% If added to Liang's before the closing bracket } of \patterns,
% the patterns run errorfree as far as known at this moment.
%
% These patterns find all admissible hyphens of the words in
% the Exception Log.  ushyph2.tex is a smaller set.
%
% Please send bugs or suggestions to tex-live (at) tug.org.
%
% 2005-05-30 (karl): in the past, ushyphmax.tex was a file containing
% only the additional patterns, without the \patterns command, etc.
% This turned out not to be very useful, since in practice the TeX
% distributions need one self-contained file for a language.  Therefore,
% ushyphmax.tex now contains both the additional patterns from
% Dr. Kuiken, and the original patterns and hyphenations from Knuth's
% hyphen.tex.
%
% The Plain TeX hyphenation tables.
~~~~

#### `patterns/hyph-es.tex`

~~~~text
% copyright: Copyright (C) 1993, 1997 Javier Bezos, 2001-2019 Javier Bezos, CervanTeX
% title: Hyphenation patterns for Spanish
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Spanish
%     tag: es
% version: 5.0 2019-09-24
% authors:
%   -
%     name: Javier Bezos
% licence:
%     name: MIT/X11
%     url: https://opensource.org/licenses/MIT
%     text: >
%         Permission is hereby granted, free of charge, to any person obtaining a copy
%         of this software and associated documentation files (the "Software"), to deal
%         in the Software without restriction, including without limitation the rights
%         to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
%         copies of the Software, and to permit persons to whom the Software is
%         furnished to do so, subject to the following conditions:
%
%         The above copyright notice and this permission notice shall be included in
%         all copies or substantial portions of the Software.
%
%         THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
%         IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
%         FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
%         AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
%         LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
%         OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
%         SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     synonyms:
%         - espanol
%     encoding: ec
%     babelname: spanish
%     legacy_patterns: eshyph.tex
%     message: Spanish hyphenation patterns
%     description: Hyphenation patterns for Spanish in T1/EC and UTF-8 encodings.
% ==========================================
%
% For further info, bug reports and comments:
%
%       https://github.com/jbezos/tex-hyphen-spanish
%
% I would like to thanks Francesc Carmona for his permission
% to steal parts of his work without restrictions. For his
% patterns, (c) by Francesc Carmona
%
%
%
% _____________________________________________________________
% Javier Bezos                | http://www.cervantex.es/
% .............................................................
% TeX y tipografia            | http://www.texnia.com/
%
~~~~

#### `patterns/hyph-et.tex`

~~~~text
% title: Hyphenation patterns for Estonian
% copyright: Copyright (C) 2004-2015 Enn Saar
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Estonian
%     tag: et
% authors:
%   -
%     name: Enn Saar
%     contact: saar (at) aai.ee
% licence:
%     - This file is dual-licensed under both these licences, at your discretion:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
% 
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
% 
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LPPL
%         version: 1.3
%         or_later: true
%         status: author-maintained
%         url: http://www.latex-project.org/lppl.txt
% changes:
%     - 2004-04-13 latest changes
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 3
% texlive:
%     encoding: ec
%     babelname: estonian
%     legacy_patterns: ethyph.tex
%     message: Estonian hyphenation patterns
%     description: Hyphenation patterns for Estonian in T1/EC and UTF-8 encodings.
%
% ==========================================
% The patterns were generated long ago by applying patgen to
% an Estonian dictionary; a few patterns were added later manually 
% to prohibit aa-bits type cases. 
%
~~~~

#### `patterns/hyph-fi-x-school.tex`

~~~~text
% title: Hyphenation patterns for Finnish according to the method taught in schools
% copyright: Copyright (C) 2020 Teemu Likonen, Arthur Rosendahl
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Finnish, school hyphenation
%     tag: fi-x-school
% version: 1.0 2021-03-21
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% authors:
%     -
%         name: Teemu Likonen
%     -
%         name: Arthur Rosendahl
%         contact: arthur (at) hyphenation (dot) org
% licence:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
% changes:
%     - April 2020 Initial development work
%     - 21 March 2021 First public release
% texlive:
%     encoding: ec
%     message: Finnish hyphenation patterns for school
%     package: finnish
%     babelname: schoolfinnish
% ==========================================
%
~~~~

#### `patterns/hyph-fr.tex`

~~~~text
% title: Hyphenation patterns for French
% copyright: Copyright (C) 1994-2002 Daniel Flipo, Bernard Gaulle, 2016 Arthur Reutenauer
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: French
%     tag: fr
% version: V2.13 2016/05/12
% authors:
%     -
%         name: Daniel Flipo
%     -
%         name: Bernard Gaulle
%         note: deceased
%     -
%         name: Arthur Reutenauer
%         contact: arthur (at) reutenauer.eu
%     -
%         email: cesure-l (at) gutenberg (dot} eu (dot) org
% licence:
%     name: MIT
%     url: https://opensource.org/licenses/MIT
%     text: >
%         Permission is hereby granted, free of charge, to any person obtaining
%         a copy of this software and associated documentation files (the
%         "Software"), to deal in the Software without restriction, including
%         without limitation the rights to use, copy, modify, merge, publish,
%         distribute, sublicense, and/or sell copies of the Software, and to
%         permit persons to whom the Software is furnished to do so, subject to
%         the following conditions:
%
%         The above copyright notice and this permission notice shall be
%         included in all copies or substantial portions of the Software.
%
%         THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%         EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
%         MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%         NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS
%         BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN
%         ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
%         CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
%         SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     synonyms:
%         - patois
%         - francais
%     encoding: ec
%     babelname: french
%     legacy_patterns: frhyph.tex
%     message: French hyphenation patterns
%     description: Hyphenation patterns for French in T1/EC and UTF-8 encodings.
% ==========================================
%%%%%%%% The most famous good guys who worked hard to obtain something usable.
% Jacques Desarmenien, Universite de Strasbourg :
%          -  << how to run TeX in a French environment: hyphenation, fonts,
%             typography. >> in Tugboat, 5 (1984) 91-102. and TeX85 conference
%          -  << La division par ordinateur des mots francais :
%             application a TeX >> in TSI vol. 5 No 4, 1986 (C) AFCET-
%                                                             Gauthier-Villars
% Norman Buckle, UQAH (nb; many additions)
% Michael Ferguson, INRS-Telecommunications (mjf) June 1988
% Justin Bur, Universite de Montreal (jbb; checked against original list)
%                    all patterns including apostrophe missing from nb list
% after that, GUTenberg  and specially Daniel Flipo and Bernard Gaulle
% did their best effort to improve the list of patterns.
%
%
~~~~

#### `patterns/hyph-gl.tex`

~~~~text
% Original file obtained from:
% https://github.com/hyphenation/tex-hyphen/blob/master/hyph-utf8/tex/generic/hyph-utf8/patterns/tex/hyph-gl.tex
%
% title: Hyphenation patterns for Galician
% copyright: Copyright (C) 2006, 2007, 2008, 2010 Javier A. Múgica
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Galician
%     tag: gl
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% version: 2.4 2010/04/23
% authors:
%   -
%     name: Javier A. Múgica
%     contact: javier (at) digi21.eu
% licence:
%     name: Unlicence
%     url: https://unlicense.org/
% texlive:
%     encoding: ec
%     babelname: galician
%     legacy_patterns: glhyph.tex
%     message: Galician hyphenation patterns
%     description: Hyphenation patterns for Galician in T1/EC and UTF-8 encodings.
% ==========================================
% Generated with the mkpattern utility (v. 1.2), on 2010/04/23
% The original source file were glpatter-utf8.tex
% This is a generated file
%
% Note that there is no 'j' nor 'y' in Galician
~~~~

#### `patterns/hyph-gu.tex`

~~~~text
% title: Hyphenation patterns for Gujarati
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Gujarati
%     tag: gu
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: gujarati
%     message: Gujarati hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-hi.tex`

~~~~text
% title: Hyphenation patterns for Hindi
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Hindi
%     tag: hi
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: hindi
%     message: Hindi hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-hr.tex`

~~~~text
% title: Hyphenation patterns for Croatian
% copyright: Copyright (C) 1994, 1996, 2011, 2015 Igor Marinović
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Croatian
%     tag: hr
% authors:
%   -
%     name: Igor Marinović
%     contact: marinowski (at) gmail.com
% licence:
%     - This file is available under any of these licences:
%     -
%         name: LPPL
%         version: 1
%         or_later: true
%         url: http://www.latex-project.org/lppl/lppl-1-0.html
%     -
%         text: >
%             Permission is hereby granted, free of charge, to any person obtaining
%             a copy of this file and any associated documentation
%             (the "Data Files") to deal in the Data Files
%             without restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, and/or sell copies of
%             the Data Files, and to permit persons to whom the Data Files
%             are furnished to do so, provided that
%             (a) this copyright and permission notice appear with all copies 
%             of the Data Files,
%             (b) this copyright and permission notice appear in associated 
%             documentation, and
%             (c) there is clear notice in each modified Data File
%             as well as in the documentation associated with the Data File(s)
%             that the data has been modified.
%             
%             THE DATA FILES ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
%             ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
%             WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT OF THIRD PARTY RIGHTS.
%             IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
%             NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
%             DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
%             DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
%             TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
%             PERFORMANCE OF THE DATA FILES.
%             
%             Except as contained in this notice, the name of a copyright holder
%             shall not be used in advertising or otherwise to promote the sale,
%             use or other dealings in these Data Files without prior
%             written authorization of the copyright holder.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - Late 1994 first version
%     - Beginning of 1996 much more improved version (date of last change: 19.03.1996).
%     - In summer 2008 patterns incorporated into hyph-utf8 and renamed from hrhyph.tex to hyph-hr.tex.
%     - 06.06.2011 LPPL licence added.
% texlive:
%     encoding: ec
%     babelname: croatian
%     legacy_patterns: hrhyph.tex
%     message: Croatian hyphenation patterns
%     description: Hyphenation patterns for Croatian in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-hu.tex`

~~~~text
% title: Hyphenation patterns for Hungarian
% copyright: Copyright (C) 2003 Bence Nagy
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Hungarian
%     tag: hu
% version: 2011-08-15
% authors:
%   -
%     name: Bence Nagy
%     contact: bence.nagy (at) gmail.com
% licence:
%     - This file is available under any of these licences, at your option:
%     -
%         name: MPL
%         version: 1.1
%         initial_developer: Bence Nagy
%         contributors:
%             - Bence Nagy
%         url: https://www.mozilla.org/en-US/MPL/1.1/
%     -
%         name: GPL
%         version: 2.0
%         url: http://www.gnu.org/licenses/old-licenses/gpl-2.0.html
%     -
%         name: LGPL
%         version: 2.1
%         url: http://www.gnu.org/licenses/old-licenses/lgpl-2.1.html
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     encoding: ec
%     babelname: hungarian
%     legacy_patterns: huhyphn.tex
%     message: Hungarian hyphenation patterns
%     description: Hyphenation patterns for Hungarian in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-is.tex`

~~~~text
% title: Hyphenation patterns for Icelandic
% copyright: Copyright (C) 1988, 2004 Jörgen Pind
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Icelandic
%     tag: is
% authors:
%   -
%     name: Jörgen Pind
%     affiliation: Institute of Lexicography, Univ. of Iceland
%     contact: jorgen (at) lexis.hi.is
% licence:
%     name: LPPL
%     version: 1.2
%     or_later: true
%     url: http://www.latex-project.org/lppl.txt
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - Nov 2 1988: Latest pattern change
%     - Mar 2 2004: Uploaded a new version to CTAN, with a clarified license
%           statement, at the request of the author, Jörgen Pind.
%           Kristinn Gylfason (kristgy@ieee.org)
% texlive:
%     encoding: ec
%     babelname: icelandic
%     legacy_patterns: icehyph.tex
%     message: Icelandic hyphenation patterns
%     description: Hyphenation patterns for Icelandic in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-it.tex`

~~~~text
% title: Hyphenation patterns for Italian
% copyright: Copyright (C) 2008-2011 Claudio Beccari
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Italian
%     tag: it
% version: 4.9 2014/04/22
% authors:
%   -
%     name: Claudio Beccari
%     contact: claudio.beccari (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: LPPL
%         version: 1.3
%         or_later: true
%         url: http://www.latex-project.org/lppl.txt
%         status: maintained
%         maintainer: Claudio Beccari, e-mail claudio dot beccari at gmail dot com
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 2014-04-22 - Add few patterns involving `h'
%     - 2011-08-16 - Change the licence from GNU LGPL into LPPL v1.3.
%     - 2010-05-24 - Fix for Italian patterns for proper hyphenation of -ich and Ljubljana.
%     - 2008-06-09 - Import of original ithyph.tex into hyph-utf8 package.
%     - 2008-03-08 - (last change in ithyph.tex)
% texlive:
%     encoding: ascii
%     babelname: italian
%     legacy_patterns: ithyph.tex
%     message: Italian hyphenation patterns
%     description: |-
%         Hyphenation patterns for Italian in ASCII encoding.
%         Compliant with the Recommendation UNI 6461 on hyphenation
%         issued by the Italian Standards Institution
%         (Ente Nazionale di Unificazione UNI).
% ==========================================
%
% These hyphenation patterns for the Italian language are supposed to comply
% with the Recommendation UNI 6461 on hyphenation issued by the Italian
% Standards Institution (Ente Nazionale di Unificazione UNI).  No guarantee
% or declaration of fitness to any particular purpose is given and any
% liability is disclaimed.
%
~~~~

#### `patterns/hyph-ka.tex`

~~~~text
% title: Hyphenation patterns for Georgian
% copyright: Copyright (C) 2013 Levan Shoshiashvili
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: http://tex.tsu.ge
% language:
%     name: Georgian
%     tag: ka
% version: 0.3 (April 2013)
% authors:
%   -
%     name: Levan Shoshiashvili
%     contact: shoshia (at) hotmail.com
% licence:
%     name: LPPL
%     version: 1.3
%     or_later: true
%     url: http://www.latex-project.org/lppl.txt
% hyphenmins:
%     typesetting:
%         left: 1
%         right: 2
% changes:
%     - 2013-04-15, version 0.3 Patterns regenerated with lefthyphenmin=1
%     - 2013-03-01, version 0.2 Hyphenation patterns are regenerated from new wordlist
%           (bigger wordlist, 150K words total, some words are fixed)
%     - 2013-02-25, version 0.1 First release
% texlive:
%     encoding: t8m
%     babelname: georgian
%     message: Georgian hyphenation patterns
%     description: Hyphenation patterns for Georgian in T8M, T8K and UTF-8 encodings.
% ==========================================
% Generated using patgen2.
%
~~~~

#### `patterns/hyph-kmr.tex`

~~~~text
% title: Hyphenation patterns for Kurmanji (Northern Kurdish)
%     – as spoken in Turkey and by the Kurdish diaspora in Europe
% copyright: Copyright (C) 2009 Jörg Knappen, Medeni Shemdê
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% version: 1.0
% language:
%     name: Kurmanji, Northern Kurdish
%     tag: kmr
% authors:
%   -
%     name: Jörg Knappen
%     contact: jknappen (at) web.de
%   -
%     name: Medeni Shemdê
% licence:
%     name: LPPL
%     version: 1.3
%     status: maintained
%     maintainer: Jörg Knappen
%     url: https://latex-project.org/lppl/lppl-1-3.html
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 2009-06-29 last_modified
% texlive:
%     encoding: ec
%     babelname: kurmanji
%     legacy_patterns: kmrhyph.tex
%     message: Kurmanji hyphenation patterns
%     description: |-
%         Hyphenation patterns for Kurmanji (Northern Kurdish) as spoken in
%         Turkey and by the Kurdish diaspora in Europe, in T1/EC and UTF-8
%         encodings.
% ==========================================
% The patterns are generated by patgen from a word list of approx. 2500
% hyphenated words provided by Medeni Shemdê
%
~~~~

#### `patterns/hyph-kn.tex`

~~~~text
% title: Hyphenation patterns for Kannada
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Kannada
%     tag: kn
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: kannada
%     message: Kannada hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-la.tex`

~~~~text
% title: Hyphenation patterns for modern and medieval Latin
% copyright: Copyright (C) 1999-2016 Claudio Beccari
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Latin
%     tag: la
% version: 3.201 2016-08-28
% authors:
%   -
%     name: Claudio Beccari
%     contact: claudio.beccari (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the “Software”), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LPPL
%         version: 1
%         or_later: true
%         url: https://latex-project.org/lppl/
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     -
%         date: 1999
%         version: 1.0
%         author: Claudio Beccari
%         description: First public release
%     -
%         date: 2007-04-16
%         version: 3.1
%         author: Claudio Beccari
%     -
%         date: 2010-05-31
%         author: Claudio Beccari
%         description: Removal of OT1 support
%     -
%         date: 2010-06-01
%         version: 3.2
%         author: Claudio Beccari
%         description: Removal of pattern 2'2
%     -
%         date: 2014-06-04
%         version: 3.2a
%     -
%         date: 2016-08-28
%         version: 3.201
%         author: Claudio Beccari
%         description: updated header with MIT licence notice;
%                   added few missing patterns
% texlive:
%     encoding: ec
%     babelname: latin
%     legacy_patterns: lahyph.tex
%     message: Latin hyphenation patterns
~~~~

#### `patterns/hyph-lt.tex`

~~~~text
% title: Hyphenation patterns for Lithuanian
% copyright: Copyright (C) 1992 Sigitas Tolušis, Yannis Haralambous
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: http://www.vtex.lt/tex/littex/index.html
% language:
%     name: Lithuanian
%     tag: lt
% authors:
%   -
%     name: Vytas Statulevičius
%     contact: vytas (at) vtex.lt
%   -
%     name: Sigitas Tolušis
%     contact: sigitas (at) vtex.lt
%   -
%     name: Yannis Haralambous
%     contact: yannis.haralambous (at) telecom-bretagne.eu
% licence:
%     name: MIT
%     url: https://opensource.org/licenses/MIT
%     text: >
%         Permission is hereby granted, free of charge, to any person
%         obtaining a copy of this software and associated documentation
%         files (the "Software"), to deal in the Software without
%         restriction, including without limitation the rights to use,
%         copy, modify, merge, publish, distribute, sublicense, and/or sell
%         copies of the Software, and to permit persons to whom the
%         Software is furnished to do so, subject to the following
%         conditions:
%
%         The above copyright notice and this permission notice shall be
%         included in all copies or substantial portions of the Software.
%
%         THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%         EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%         OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%         NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%         HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%         WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%         FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%         OTHER DEALINGS IN THE SOFTWARE.
% changes:
%     - First version in LT encoding (modified T1): Vytas Statulevičius <vytas at vtex.lt>
%           and Yannis Haralambous (Vilnius, March 4, 1992)
%     - Conversion into Latin 7 and aditional support files (babel, fonts):
%           Sigitas Tolušis <sigitas at vtex.lt> (2002-11-20)
%     - Adaptation for hyph-utf8: Mojca & Arthur (see below), October 2008
% hyphenmins:
%     generation:
%         left: 2
%         right: 2
% texlive:
%     encoding: l7x
%     babelname: lithuanian
%     message: Lithuanian hyphenation patterns
%     description: |-
%         Hyphenation patterns for Lithuanian in L7X and UTF-8 encodings.
%         \lefthyphenmin and \righthyphenmin have to be at least 2.
%
% ==========================================
% A note about lefthyphenmin/righthyphenmin (by Sigitas, February 2009):
%
% At the moment the lefthyphenmin & righthyphenmin are both set to 2.
% The Lithuanian patterns were build earlier then the latest grammatical rules
% took place in 1997. At that time it was forbidden to leave one character at boundary.
% One may change it to one now, but from typographical point of view there is no need to do
% any changes. Even more, changing lefthyphen and righthyphen to 1 requires
% to review and maybe rebuild the patterns file.
%
~~~~

#### `patterns/hyph-ml.tex`

~~~~text
% title: Hyphenation patterns for Malayalam
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Malayalam
%     tag: ml
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: malayalam
%     message: Malayalam hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-mn.tex`

~~~~text
% title: Hyphenation patterns for Mongolian, Cyrillic script
% copyright: Copyright (C) 2007-2015 by Dorjgotov Batmunkh
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Mongolian, Cyrillic script
%     tag: mn-cyrl
% version: v1.2 2008/03/23
% authors:
%   -
%     name: Dorjgotov Batmunkh
%     affiliation: National University of Mongolia
%     contact: bataak (at) gmail.com
% licence:
%     - This file is available under any of the following licenses:
%     -
%         name: LPPL
%         version: 1.3
%         or_later: true
%         url: http://www.latex-project.org/lppl/lppl-1-3.txt
%     -
%        name: MIT
%        url: https://opensource.org/licenses/MIT
%        text: >
%             Permission is hereby granted, free of charge, to any person obtaining a copy
%             of this software and associated documentation files (the "Software"), to deal
%             in the Software without restriction, including without limitation the rights
%             to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the Software is
%             furnished to do so, subject to the following conditions:
%             
%             The above copyright notice and this permission notice shall be included in
%             all copies or substantial portions of the Software.
%             
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
%             IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
%             FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
%             AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
%             LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
%             OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
%             THE SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 2008/03/23 v1.2
%     - 2008/06/08 Patterns added to hyph-utf8
%     - 2015/12/05 Patterns released under the MIT license
% texlive:
%     encoding: t2a
%     babelname: mongolian
%     legacy_patterns: mnhyphn.tex
%     message: (New) Mongolian hyphenation patterns
%     package: mongolian
% ==========================================
% Special thanks to: Jim Hefferon and Robin Fairbairns
%
% There are few basic rules in mongolian
%
% 1. If there is a consonant then it can use hyphen before it.
%    And if there're two consonants then it can use hyphen before second consonant.
%    Are there three consonants then it can put hyphen before third consonant,
%    also are there four consonants then it can use hyphen before fourth consonant.
% 2. In the case of hardsign or softsign, it's possible to hyphen after these signs.
%    For instance, байгуулъ-я, үзүүль-е
% 3. However one vowel can be belong to a syllable, it's not possible to use hyphen.
%
~~~~

#### `patterns/hyph-mr.tex`

~~~~text
% title: Hyphenation patterns for Marathi
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Marathi
%     tag: mr
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences, at your option:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: marathi
%     message: Marathi hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-nl.tex`

~~~~text
% title: Hyphenation patterns for Dutch
% copyright: Copyright (C) 1996 Piet Tutelaers
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Dutch
%     tag: nl
% version: 1.1 (November 1996)
% licence:
%     name: LPPL
%     version: 1
%     or_later: true
%     url: https://latex-project.org/lppl/
% authors:
%     -
%         name: Piet Tutelaers
%         contact: P.T.H.Tutelaers (at) tue.nl
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - Version 1.1 November 1996
%     - Copyright changed March 2000
% texlive:
%     encoding: ec
%     babelname: dutch
%     legacy_patterns: nehyph96.tex
%     message: Dutch hyphenation patterns
%     description: |-
%         Hyphenation patterns for Dutch in T1/EC and UTF-8 encodings.
%         These patterns don't handle cases like 'menuutje' > 'menu-tje',
%         and don't hyphenate words that have different hyphenations according
%         to their meaning.
% known_bugs:
%     xi-ii: 'when we’d expect xiii for a roman number (see GitHub issue #29)'
% ==========================================
% PURPOSE: 8-bit hyphenation patterns for TeX based upon the new Dutch
%          spelling, officially since 1 August 1996. These patterns follow
%          the new hyphenation rules in the ‘Woordenlijst Nederlandse
%          Taal, SDU Uitgevers, Den Haag 1995’ (the so called ‘Groene
%          Boekje’) described in section 5.2 (Het afbreekteken).
%
%          The main differences with our earlier patterns based upon the
%          CELEX dictionary are:
%           (1) provide 8-bit patterns based upon the T1 character encoding
%               (the encoding for DC/EC compatible TeX fonts)
%           (2) don’t hyphenate if this results in a syllable of one letter
%               before or after the hyphen (hence hyphens in a-drenaline,
%               studi-o, mensa-pen and vide-oachtig are invalid)
%           (3) handle words derived from other languages (‘bastaard
%               woorden’) according to the new rules
%
%          Like the CELEX patterns these patterns don’t hyphenate:
%           (4) in a changing syllable (menuutje can not be hyphenated as
%               menu-tje)
%           (5) in words that have different hyphenations according to
%               there meaning (buur-tje/buurt-je)
%
~~~~

#### `patterns/hyph-no.tex`

~~~~text
% title: Hyphenation patterns for Norwegian
% copyright: Copyright (C) 2004, 2005 Rune Kleveland, Ole Michael Selberg
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Norwegian, norsk
%     tag: "no"
% version: 2012-05-18
%     Patterns of January 25, 2005, with later additions and changes
% authors:
%     - name: Rune Kleveland
%     - name: Ole Michael Selberg
% licence:
%     - text: >
%         Copying and distribution of this file, with or without modification,
%         is permitted in any medium without royalty provided the copyright
%         notice and this notice are preserved.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     use_old_loader: true
%     message: Norwegian hyphenation patterns
% ==========================================
% The following was written when this file was called nohyphbx.tex: [AR, 2016-05-21]
%
% Please send bugs or suggestions to tex-live (at) tug.org.
%
% Based on nohyphb.tex, originally generated by a script
% written by Rune Kleveland from dictionaries available from
% http://folk.uio.no/runekl/dictionary.html.
%
% Renamed nohyphbx.tex and adjusted manually by Ole Michael Selberg
% to prevent numerous wrong hyphenations, especially in compounds.
%
% In Kleveland's nohyphb.tex there were 26017 patterns. The present
% version of the revised nohyphbx.tex with UTF-8 encoding, which has
% been renamed hyph-no.tex, contains 27448 patterns --- plus
% 108 exceptions in the \hyphenation-list.
%
% Changes from the CTAN version of 2007-02-07: 299 new patterns.
% Some old patterns have been deleted or changed.
%
% To load these hyphenation patterns the parameters
% of TeX must have the following minimum values:
%   trie_size = 33757
%   trie_op_size = 852
% (The corresponding values for nohyphb.tex are
%   trie_size = 31900    trie_op_size = 636)
% If you want to load more than one set of hyphenation patterns
% the parameters must be set to a value larger than or equal to
% the sum of all required values for each set.
%
% Notes on other Norwegian hyphenation pattern files, from Dag Langmyhr,
% tex-live mail of 29 Jun 2005 11:26:21 +0200.
% nohyph.tex -- manually created by Ivar Aavatsmark and others;
%   hyphenate according to pre-1973 rules; no longer recommended for use.
%   (Sometimes also known as nohyph1.tex.)
% nohyph2.tex -- created by Dag and a student; the present file,
%   nohyphbx.tex, is more extensive and is recommended.
%
~~~~

#### `patterns/hyph-or.tex`

~~~~text
% title: Hyphenation patterns for Oriya
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Odia, Oriya
%     tag: or
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the “Software”), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: oriya
%     message: Oriya hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-pa.tex`

~~~~text
% title: Hyphenation patterns for Panjabi
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Panjabi, Punjabi
%     tag: pa
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the “Software”), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: panjabi
%     message: Panjabi hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-pl.tex`

~~~~text
% title: Hyphenation patterns for Polish
% copyright: Copyright (C) 1987-1995 Hanna Kołodziejska, Bogusław Jackowski, Marek Ryćko
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Polish
%     tag: pl
% version: 3.0a, Wednesday, May 17th, 1995
% authors:
%   -
%     name: Hanna Kołodziejska
%   -
%     name: Bogusław Jackowski
%     contact: b_jackowski (at) gust.org.pl
%   -
%     name: Marek Ryćko
%     contact: marek (at) do.com.pl
% licence:
%     - This file is made available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the “Software”), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     - text: >
%         This macro file belongs to the public domain
%         under the conditions specified by the author of TeX:
%
%            “Macro files like PLAIN.TEX should not be changed in any way,
%             except with respect to preloaded fonts,
%             unless the changes are authorized by the authors of the macros.”
%
%                                                   Donald E. Knuth
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - The first version of the patterns was developed
%           by Hanna Kołodziejska (1987).
%     - The adaptation to the LeX format (see below) and extensive modification
%           were done by Bogusław Jackowski & Marek Ryćko (1987--1989).
%     - The hyphenation rules were further improved and adapted to the
%           TeX 3.x requirements by Hanna Kołodziejska (1991).
%     - Lone-standing version (3.0a) of patterns was prepared (under pressure
%           from LaTeX users) by Bogusław Jackowski and Marek Ryćko, following
%           Mariusz Olko's suggestions, 1995.
%     - The LeX format mentioned above was the first version of the adaptation
%           of TeX to the Polish language. The next version is called MeX.
% texlive:
%     encoding: qx
%     babelname: polish
%     legacy_patterns: plhyph.tex
%     message: Polish hyphenation patterns
%     description: |-
%         Hyphenation patterns for Polish in QX and UTF-8 encodings.
%         These patterns are also used by Polish TeX formats MeX and LaMeX.
%
~~~~

#### `patterns/hyph-pt.tex`

~~~~text
% title: Hyphenation patterns for Portuguese
% copyright: Copyright (C) 1987, 1994, 1996, 2015 Pedro J. de Rezende, 1996, 2015 J. Joao Dias Almeida, 2024 Leonardo Araujo and Aline Benevides
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Portuguese
%     tag: pt
% version: 1.4 2024-07-13
% authors:
%   -
%     name: Pedro J. de Rezende
%     contact: rezende (at) ic.unicamp.br
%   -
%     name: J. Joao Dias Almeida
%     contact: jj (at) di.uminho.pt
%   -
%     name: Leonardo Araujo
%     contact: leolca (at) gmail.com
%   -
%     name: Aline Benevides
%     contact: benevides.aline12 (at) gmail.com
% licence:
%     name: BSD 3-clause licence
%     url: https://opensource.org/licenses/BSD-3-Clause
%     text: >
%         Redistribution and use in source and binary forms, with or without
%         modification, are permitted provided that the following conditions
%         are met:
%         * Redistributions of source code must retain the above copyright
%           notice, this list of conditions and the following disclaimer.
%         * Redistributions in binary form must reproduce the above copyright
%           notice, this list of conditions and the following disclaimer in the
%           documentation and/or other materials provided with the
%           distribution.
%         * Neither the name of the University of Campinas, of the University
%           of Minho nor the names of its contributors may be used to endorse
%           or promote products derived from this software without specific
%           prior written permission.
% 
%         THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
%         "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
%         LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
%         A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL PEDRO J. DE
%         REZENDE OR J.JOAO DIAS ALMEIDA BE LIABLE FOR ANY DIRECT, INDIRECT,
%         INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
%         BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS
%         OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED
%         AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
%         LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY
%         WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
%         POSSIBILITY OF SUCH DAMAGE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 3
% changes:
%     - Version 1.4 Release date: 13/07/2024 Leonardo Araujo and Aline Benevides
%     - Version 1.3 Release date: 12/08/2015 Pedro J. de Rezende and J. Joao Dias Almeida
%     - Version 1.2 Release date: 07/21/1996 Pedro J. de Rezende and J. Joao Dias Almeida
%     - Version 1.1 Release date: 04/12/1994 Pedro J. de Rezende
%     - Version 1.0 Release date: 02/13/1987 Pedro J. de Rezende
% texlive:
%     synonyms:
%         - portuges
%     encoding: ec
%     babelname: portuguese
%     legacy_patterns: pthyph.tex
%     message: Portuguese hyphenation patterns
%     description: Hyphenation patterns for Portuguese in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-ru.tex`

~~~~text
% title: Hyphenation patterns for Russian
% copyright: Copyright (C) 1999-2003 Alexander I. Lebedev
% notice:
%     This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Russian
%     tag: ru
% version: 2003/03/10
% authors:
%     -
%         name: Alexander I. Lebedev
%         contact: swan (at) scon155.phys.msu.su
% licence:
%     name: LPPL
%     version: 1.2
%     or_later: true
%     url: https://latex-project.org/lppl/
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     encoding: t2a
%     babelname: russian
%     use_old_patterns_comment: The old system allows choosing patterns and encodings manually. That mechanism needs to be implemented first in this package, so we still fall back on old system.
%     legacy_patterns: ruhyphen.tex
%     message: Russian hyphenation patterns
%     description: |-
%         Hyphenation patterns for Russian in T2A and UTF-8 encodings.
%         For 8-bit engines, the 'ruhyphen' package provides a number of
%         different pattern sets, as well as different (8-bit) encodings, that
%         can be chosen at format-generation time.  The UTF-8 version only
%         provides the default pattern set.  A mechanism similar to the one used
%         for 8-bit patterns may be implemented in the future.
% ==========================================
% Patterns were generated with patgen from a 990,000-word list and then
% manually corrected.
%
% The program consists of the files ruhyphal.tex, cyryoal.tex and two
% document files README.ruhyphal and hyphen.rules.  The file cyryoal.tex
% can be regenerated using mkcyryo script (a part of ruhyphen package)
% and the latest release of rus-ispell dictionaries
% <ftp://scon155.phys.msu.su/pub/russian/ispell/>.
~~~~

#### `patterns/hyph-sa.tex`

~~~~text
% title: Hyphenation patterns for Sanskrit and Prakrit, Latin transliteration,
%     and Devanāgari, Bengali, Gujarati, Kannada, Malayalam, and Telugu scripts
% copyright: Copyright (C) 2006-2011 Yves Codet
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Sanskrit
%     tag: sa
% version: 0.6
% authors:
%   -
%     name: Yves Codet
%     contact: ycodet (at) club-internet.fr
% licence:
%     text: You may freely use, copy, modify and/or distribute this file.
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
%     typesetting:
%         left: 1
%         right: 3
% changes:
%     - Created:        April 1st, 2005
%     - First release:  June 8th, 2006
%     - Revised:        September 14th, 2011
% texlive:
%     babelname: sanskrit
%     message: Sanskrit hyphenation patterns
%     description: |-
%         Hyphenation patterns for Sanskrit and Prakrit in transliteration,
%         and in Devanagari, Bengali, Kannada, Malayalam and Telugu scripts
%         for Unicode engines.
% ==========================================
% Created by Yves Codet. Special thanks to Jonathan Kew and Benjamin Varghese who provided very useful informations.
%
%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
~~~~

#### `patterns/hyph-sh-cyrl.tex`

~~~~text
% title: Hyphenation patterns for Serbo-Croatian, Cyrillic script
% copyright: Copyright (C) 1990, 2008 Dejan Muhamedagić
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Serbocroatian, Cyrillic script
%     tag: sh-cyrl
% version: 2.02 Jun 22, 2008
% authors:
%   -
%     name: Dejan Muhamedagić
%     contact: dejan (at) hello-penguin.com
% licence:
%     name: LPPL
%     version: 1
%     or_later: true
%     url: https://latex-project.org/lppl/
% hyphenmins:
%     generation:
%         left: 1
%         right: 2
%     typesetting:
%         left: 2 # But 1 is also possible
%         right: 2
% texlive:
%     encoding: t2a
%     babelname: serbianc
%     legacy_patterns: srhyphc.tex
%     message: Serbian hyphenation patterns in Cyrillic script
%     package: serbian
% ==========================================
% Osnovni skup paterna dobijen je na osnovu fonoloških osobina
% srpskohrvatskog jezika.  Pravila i preporuke sam preuzeo iz:
%
% M. Pešikan, J. Jerković, M. Pižurica:
% Pravopis srpskoga jezika
% Matica srpska, Novi Sad, 1995.
%
% U drugom delu se nalaze izuzeci od fonoloških pravila bazirani
% na boljem psihološkom prelomu reči. Izradjen je korišćenjem
% sledećih rečnika:
%
% Rečnik srpskohrvatskoga književnog jezika
% Matica srpska, Matica hrvatska, Novi Sad, Zagreb, 1967-1976.
%
% Milan Vujaklija: Leksikon stranih reči i izraza
% Prosveta, Beograd, 1992.
%
~~~~

#### `patterns/hyph-sk.tex`

~~~~text
% title: Hyphenation patterns for Slovak
% copyright: Copyright (C) 1992 Jana Chlebíková
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% version: 2.0 1992-04-24
% language:
%     name: Slovak
%     tag: sk
% authors:
%   -
%     name: Jana Chlebíková
%     affiliation: Department of Informatics Education, Comenius University, 842 15 Bratislava, Slovakia 
%     contact: chlebikj (at) dcs.fmph.uniba.sk
% licence:
%     name: GPL
%     version: 2
%     or_later: true
%     url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 3
% texlive:
%     encoding: ec
%     babelname: slovak
%     legacy_patterns: skhyph.tex
%     message: Slovak hyphenation patterns
%     description: |-
%         Hyphenation patterns for Slovak in T1/EC and UTF-8 encodings.
%         Original patterns 'skhyphen' are still distributed in the 'csplain'
%         package and loaded with ISO Latin 2 encoding (IL2).
%
~~~~

#### `patterns/hyph-sl.tex`

~~~~text
% title: Hyphenation patterns for Slovenian
% copyright: Copyright (C) 1990 Matjaž Vrečko
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Slovenian
%     tag: sl
% version: 2.3
% authors:
%   -
%     name: Matjaž Vrečko
%     affiliation: TeXCeX
%     contact: matjaz (at) mg-soft.si
% licence:
%     - This file is available under any of these licences:
%     -
%         name: LPPL
%         version: 1
%         or_later: true
%         url: http://www.latex-project.org/lppl/lppl-1-0.html
%     -
%         name: MIT
%         url: https://opensource.org/licences/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 1990       First version of `hyphen.si' (Matjaž Vrečko, TeXCeX)
%
%     - >
%         Some cosmetic changes done later on, but none of these apply any more;
%         the patterns are still the same as they were originally:
%     - 1994-05-17 Use of code page 852 in patterns (Leon Žlajpah)
%     - 1995-04-06 Release of `sihyph21.tex'
%     - 1995-06-20 >
%             Added \slovenehyphenmins
%             Release of `sihyph22.tex'
%     - 1997-15-04 >
%             Some changes concerning "c, "s, "z and ...
%             Release of `sihyph23.tex'
%     - 2007-01-20 >
%             `sihyph23.tex' renamed to `slhyph.tex'
%             (sl is the proper language code for Slovenian)
% texlive:
%     synonyms:
%         - slovene
%     encoding: ec
%     babelname: slovenian
%     legacy_patterns: sihyph.tex
%     message: Slovenian hyphenation patterns
%     description: Hyphenation patterns for Slovenian in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-sq.tex`

~~~~text
% title: Hyphenation patterns for Albanian
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
%
% version: 2025-01-10
%
% changes:
%     - 2020-09-21: Initial version
%     - 2025-01-10: Removed duplicates
%
% authors:
%     -
%         name: Claudio Beccari
%         contact: claudio.beccari@gmail.com
%     -
%         name: Sabina Koliqi
%         contact: sabina.kolici@enaip.piemonte.it
%     -
%         name: Arthur Rosendahl
%         contact: arthur@rosendahl.io
%
% copyright: >
%     Copyright (C) 2020 Claudio Beccari, Sabina Koliqi
%               (C) 2025 Arthur Rosendahl
%
% licence:
%     name: MIT
%     url:  http://opensource.org/licenses/mit-license.php
%     text: >
%           Permission is hereby granted, free of charge, to any person
%           obtaining a copy of this software and associated documentation
%           files (the “Software”), to deal in the Software without
%           restriction, including without limitation the rights to use,
%           copy, modify, merge, publish, distribute, sublicense, and/or
%           sell copies of the Software, and to permit persons to whom the
%           Software is furnished to do so, subject to the following
%           conditions:
%
%           The above copyright notice and this permission notice shall be
%           included in all copies or substantial portions of the Software.
%
%           THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND,
%           EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%           OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%           NONINFRINGEMENT.  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%           HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%           WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%           FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%           OTHER DEALINGS IN THE SOFTWARE.
%
% language:
%     name: Albanian
%     tag:  sq
%
% hyphenmins:
%     generation:
%         left:  1
%         right: 1
%     typesetting:
%         left:  2
%         right: 2
%
% texlive:
%     encoding: ec
%     babelname: albanian
%     message: Albanian hyphenation patterns
%     description: Hyphenation patterns for Albanian in UTF-8 and T1 encoding.
%
% =========================================================================
%
~~~~

#### `patterns/hyph-sv.tex`

~~~~text
% title: Hyphenation patterns for Swedish
% copyright: Copyright (C) 1994 Jan Michael Rynning
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Swedish
%     tag: sv
% version: 1994-03-03
% authors:
%   -
%     name: Jan Michael Rynning
%     contact: jmr (at) incolumitas.se
% licence:
%     name: LPPL
%     version: 1.2
%     or_later: true
% hyphenmins:
%     generation:
%         left: 1
%         right: 2
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 1991-01-08: First version available for anonymous FTP.
%     - 1991-08-08: Changed \aa to \aa0 at end of line, to stop TeX from
%           concatenating the patterns.
%     - 1991-09-03: Cleaned up lots of inconsistencies in the dictionary.
%           As a consequence, the patterns shrunk a lot.  Also added some 4000
%           one-syllable words, some of which were hyphenated by the old
%           patterns, and some 1500 compound words, about half of which were
%           incorrectly hyphenated by the old patterns.
%     - 1991-11-01: Added another some 6200 compound words, all of which were
%           incorrectly hyphenated by the old patterns.
%     - 1991-11-13: Added another some 6500 compound words, all of which were
%           incorrectly hyphenated by the old patterns.
%     - 1992-01-30: Changed macros to ^^, for use with LaTeX and dc fonts.
%     - 1994-03-03: The hyphenated dictionary now contains about 118,000 words.
%           The hyphenation now works much better for compound words.
%           Patgen parameters 1 2 20, 2 1 8, 1 4 7, 3 2 1, 1 10000 4.
% texlive:
%     encoding: ec
%     message: Swedish hyphenation patterns
%     legacy_patterns: svhyph.tex
%     description: Hyphenation patterns for Swedish in T1/EC and UTF-8 encodings.
%     babelname: swedish
% ==========================================
% These hyphenation patterns work quite well for simple words, but not
% quite as well for compound words.  I'm working on improving the quality,
% by adding more words.  If you know any Swedish words which are not
% correctly hypheneted using these patterns, or if you have questions or
% comments, please contact me:
%
% Jan Michael Rynning <jmr@incolumitas.se>
%
~~~~

#### `patterns/hyph-ta.tex`

~~~~text
% title: Hyphenation patterns for Tamil
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Tamil
%     tag: ta
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: tamil
%     message: Tamil hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-te.tex`

~~~~text
% title: Hyphenation patterns for Telugu
% copyright: Copyright (C) 2016 Santhosh Thottingal
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% source: https://github.com/santhoshtr/hyphenation/
% language:
%     name: Telugu
%     tag: te
% version: 0.9.0 2016-01-16
% authors:
%   -
%     name: Santhosh Thottingal
%     contact: santhosh.thottingal (at) gmail.com
% licence:
%     - This file is available under any of the following licences:
%     -
%         name: MIT
%         url: https://opensource.org/licenses/MIT
%         text: >
%             Permission is hereby granted, free of charge, to any person
%             obtaining a copy of this software and associated documentation
%             files (the "Software"), to deal in the Software without
%             restriction, including without limitation the rights to use,
%             copy, modify, merge, publish, distribute, sublicense, and/or sell
%             copies of the Software, and to permit persons to whom the
%             Software is furnished to do so, subject to the following
%             conditions:
%
%             The above copyright notice and this permission notice shall be
%             included in all copies or substantial portions of the Software.
%
%             THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
%             EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
%             OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
%             NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
%             HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
%             WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
%             FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
%             OTHER DEALINGS IN THE SOFTWARE.
%     -
%         name: LGPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/lgpl.html
%     -
%         name: GPL
%         version: 3
%         or_later: true
%         url: http://www.gnu.org/licenses/gpl.html
% hyphenmins:
%     generation:
%         left: 1
%         right: 1
% texlive:
%     babelname: telugu
%     message: Telugu hyphenation patterns
%     package: indic
%
~~~~

#### `patterns/hyph-tk.tex`

~~~~text
% title: Hyphenation patterns for Turkmen
% copyright: Copyright (C) 2010-2015 Nazar Annagurban
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Turkmen
%     tag: tk
% version: 0.1 16 March 2010
% authors:
%   -
%     name: Nazar Annagurban
%     contact: nazartm (at) gmail.com
% licence:
%     name: MIT
%     url: https://opensource.org/licenses/MIT
%     text: >
%         Permission is hereby granted, free of charge, to any person obtaining a copy
%         of this software and associated documentation files (the "Software"), to deal
%         in the Software without restriction, including without limitation the rights
%         to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
%         copies of the Software, and to permit persons to whom the Software is
%         furnished to do so, subject to the following conditions:
%         
%         The above copyright notice and this permission notice shall be included in
%         all copies or substantial portions of the Software.
%         
%         THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
%         IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
%         FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
%         AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
%         LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
%         OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
%         THE SOFTWARE.
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     encoding: ec
%     babelname: turkmen
%     message: Turkmen hyphenation patterns
%     description: Hyphenation patterns for Turkmen in T1/EC and UTF-8 encodings.
%
~~~~

#### `patterns/hyph-tr.tex`

~~~~text
% title: Hyphenation patterns for Turkish
% copyright: Copyright (C) 1987 Pierre A. MacKay, 2008, 2011 TUG
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Turkish
%     tag: tr
% authors:
%     -
%         name: Pierre A. MacKay
%     -
%         name: H. Turgut Uyar
%         contact: uyar (at) itu.edu.tr
%     -
%         name: S. Ekin Kocabas
%         contact: kocabas (at) stanford.edu
%     -
%         name: Mojca Miklavec
% licence:
%     name: LPPL
%     version: 1
%     or_later: true
%     url: https://latex-project.org/lppl/lppl-1-0.html
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% changes:
%     - 2008-06-25/27/28 - create this file by adapting Ottoman rules for modern Turkish
%     - 2011-08-10 - add LPPL licence with permission of Pierre A. MacKay
% texlive:
%     encoding: ec
%     babelname: turkish
%     legacy_patterns: tkhyph.tex
%     message: Turkish hyphenation patterns
%     description: |-
%         Hyphenation patterns for Turkish in T1/EC and UTF-8 encodings.
%         Auto-generated from a script included in the distribution.
%         The patterns for Turkish were first produced for the Ottoman Texts
%         Project in 1987 and were suitable for both Modern Turkish and Ottoman
%         Turkish in Latin script, however the required character set didn't fit
%         into EC encoding, so support for Ottoman Turkish had to be dropped to
%         keep compatibility with 8-bit engines.
% ==========================================
% This file is auto-generated from
% source/generic/hyph-utf8/languages/tr/generate_patterns_tr.rb
% that is part of hyph-utf8.
% Please don't modify this file; modify the generating script instead.
%
% Credits:
% - algorithm developed by P. A. MacKay for the Ottoman Texts Project in 1987
% - rules adapted for modern Turkish by H. Turgut Uyar <uyar at itu.edu.tr>
% - initiative to improve Turkish patterns by S. Ekin Kocabas <kocabas at stanford.edu>
% - script written by Mojca Miklavec <mojca.miklavec.lists at gmail.com> in June 2008
%
% See also:
% - http://mirror.ctan.org/language/turkish/hyphen/turk_hyf.c
% - http://www.tug.org/TUGboat/Articles/tb09-1/tb20mackay.pdf
%
% Differences with Ottoman patterns:
% - adapted for the use on modern TeX engines, using UTF-8 charactes
% - only letters for Modern Turkish + âîû (the first one often needed, the other two don't hurt)
% - (if needed, support for Ottoman Turkish might be provided separately under language code 'ota')
% 
~~~~

#### `patterns/hyph-uk.tex`

~~~~text
% title: Hyphenation patterns for Ukrainian
% copyright: Copyright (C) 1998-2001 Maksym Polyakov
% notice: This file is part of the hyph-utf8 package.
%     See http://www.hyphenation.org/tex for more information.
% language:
%     name: Ukrainian
%     tag: uk
% version: 2001/05/10
% authors:
%   -
%     name: Maksym Polyakov
%     contact: polyama (at) auburn.edu, mpoliak (at) i.com.ua
% licence:
%     name: LPPL
%     url: https://latex-project.org/lppl/
% hyphenmins:
%     typesetting:
%         left: 2
%         right: 2
% texlive:
%     encoding: t2a
%     babelname: ukrainian
%     use_old_patterns_comment: The old system allows choosing patterns and encodings manually. That mechanism needs to be implemented first in this package, so we still fall back on old system.
%     legacy_patterns: ukrhyph.tex
%     message: Ukrainian hyphenation patterns
%     description: |-
%         Hyphenation patterns for Ukrainian in T2A and UTF-8 encodings.
%         For 8-bit engines, the 'ukrhyph' package provides a number of
%         different pattern sets, as well as different (8-bit) encodings, that
%         can be chosen at format-generation time.  The UTF-8 version only
%         provides the default pattern set.  A mechanism similar to the one used
%         for 8-bit patterns may be implemented in the future.
%
~~~~

### 4.5 Crate inventory (all third-party crates in `Cargo.lock`)

License = SPDX expression from the crate's own `Cargo.toml` (`MIT/Apache-2.0` and `Apache-2.0 / MIT` are the older spellings of the same dual license). Where a crate offers a choice (`OR`), the notices below cover all offered texts that the crate ships.

#### 4.5.1 Linux default build: 323 crates

| Crate | Version | License |
|---|---|---|
| `adler2` | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| `aho-corasick` | 1.1.5 | Unlicense OR MIT |
| `anstream` | 1.0.1 | MIT OR Apache-2.0 |
| `anstyle` | 1.0.15 | MIT OR Apache-2.0 |
| `anstyle-parse` | 1.0.1 | MIT OR Apache-2.0 |
| `anstyle-query` | 1.1.6 | MIT OR Apache-2.0 |
| `approx` | 0.5.1 | Apache-2.0 |
| `ar_archive_writer` | 0.5.5 | Apache-2.0 WITH LLVM-exception |
| `arrayref` | 0.3.9 | BSD-2-Clause |
| `arrayvec` | 0.7.9 | MIT OR Apache-2.0 |
| `autocfg` | 1.5.1 | Apache-2.0 OR MIT |
| `az` | 1.3.0 | MIT/Apache-2.0 |
| `base64` | 0.22.1 | MIT OR Apache-2.0 |
| `base64` | 0.23.1 | MIT OR Apache-2.0 |
| `biblatex` | 0.12.0 | MIT OR Apache-2.0 |
| `bincode` | 1.3.3 | MIT |
| `bit-set` | 0.8.0 | Apache-2.0 OR MIT |
| `bit-vec` | 0.8.0 | Apache-2.0 OR MIT |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 |
| `bstr` | 1.14.0 | MIT OR Apache-2.0 |
| `bumpalo` | 3.20.4 | MIT OR Apache-2.0 |
| `by_address` | 1.2.1 | MIT OR Apache-2.0 |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT |
| `bytemuck_derive` | 1.12.1 | Zlib OR Apache-2.0 OR MIT |
| `byteorder-lite` | 0.1.0 | Unlicense OR MIT |
| `cc` | 1.14.0 | MIT OR Apache-2.0 |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `chinese-number` | 0.7.8 | MIT |
| `chinese-variant` | 1.1.6 | MIT |
| `chrono` | 0.4.46 | MIT OR Apache-2.0 |
| `ciborium` | 0.2.2 | Apache-2.0 |
| `ciborium-io` | 0.2.2 | Apache-2.0 |
| `ciborium-ll` | 0.2.2 | Apache-2.0 |
| `citationberg` | 0.7.0 | MIT OR Apache-2.0 |
| `clap` | 4.6.10 | MIT OR Apache-2.0 |
| `clap_builder` | 4.6.10 | MIT OR Apache-2.0 |
| `clap_derive` | 4.6.9 | MIT OR Apache-2.0 |
| `clap_lex` | 1.1.2 | MIT OR Apache-2.0 |
| `cobs` | 0.3.0 | MIT OR Apache-2.0 |
| `codespan-reporting` | 0.11.1 | Apache-2.0 |
| `codex` | 0.3.0 | Apache-2.0 |
| `color` | 0.3.3 | Apache-2.0 OR MIT |
| `color_quant` | 1.1.0 | MIT |
| `colorchoice` | 1.0.6 | MIT OR Apache-2.0 |
| `comemo` | 0.5.1 | MIT OR Apache-2.0 |
| `comemo-macros` | 0.5.1 | MIT OR Apache-2.0 |
| `core_maths` | 0.1.1 | MIT |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 |
| `crossbeam-deque` | 0.8.8 | MIT OR Apache-2.0 |
| `crossbeam-epoch` | 0.9.21 | MIT OR Apache-2.0 |
| `crossbeam-utils` | 0.8.23 | MIT OR Apache-2.0 |
| `csv` | 1.4.0 | Unlicense/MIT |
| `csv-core` | 0.1.13 | Unlicense/MIT |
| `data-url` | 0.3.2 | MIT OR Apache-2.0 |
| `deranged` | 0.5.9 | MIT OR Apache-2.0 |
| `dirs` | 6.0.0 | MIT OR Apache-2.0 |
| `dirs-sys` | 0.5.0 | MIT OR Apache-2.0 |
| `displaydoc` | 0.2.7 | MIT OR Apache-2.0 |
| `ecow` | 0.2.6 | MIT OR Apache-2.0 |
| `either` | 1.19.0 | MIT OR Apache-2.0 |
| `enum-ordinalize` | 4.4.2 | MIT |
| `enum-ordinalize-derive` | 4.4.2 | MIT |
| `env_proxy` | 0.4.1 | MIT OR Apache-2.0 |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT |
| `euclid` | 0.22.14 | MIT OR Apache-2.0 |
| `fancy-regex` | 0.16.2 | MIT |
| `fastrand` | 2.5.0 | Apache-2.0 OR MIT |
| `fdeflate` | 0.3.7 | MIT OR Apache-2.0 |
| `fearless_simd` | 0.4.1 | Apache-2.0 OR MIT |
| `fearless_simd` | 1.3.0 | Apache-2.0 OR MIT |
| `filetime` | 0.2.30 | MIT/Apache-2.0 |
| `find-msvc-tools` | 0.1.18 | MIT OR Apache-2.0 |
| `flate2` | 1.1.11 | MIT OR Apache-2.0 |
| `float-cmp` | 0.9.0 | MIT |
| `fnv` | 1.0.7 | Apache-2.0 / MIT |
| `foldhash` | 0.2.0 | Zlib |
| `font-types` | 0.11.3 | MIT OR Apache-2.0 |
| `fontconfig-parser` | 0.5.9 | MIT |
| `fontdb` | 0.23.0 | MIT |
| `foreign-types` | 0.3.2 | MIT/Apache-2.0 |
| `foreign-types-shared` | 0.1.1 | MIT/Apache-2.0 |
| `form_urlencoded` | 1.2.3 | MIT OR Apache-2.0 |
| `gif` | 0.14.2 | MIT OR Apache-2.0 |
| `glidesort` | 0.1.2 | MIT OR Apache-2.0 |
| `globset` | 0.4.22 | Unlicense OR MIT |
| `guillotiere` | 0.7.0 | MIT/Apache-2.0 |
| `half` | 2.7.1 | MIT OR Apache-2.0 |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 |
| `hayagriva` | 0.10.1 | MIT OR Apache-2.0 |
| `hayro` | 0.7.1 | Apache-2.0 OR MIT |
| `hayro-ccitt` | 0.3.0 | Apache-2.0 OR MIT |
| `hayro-ccitt` | 0.4.0 | Apache-2.0 OR MIT |
| `hayro-cmap` | 0.1.2 | Apache-2.0 OR MIT |
| `hayro-interpret` | 0.7.0 | Apache-2.0 OR MIT |
| `hayro-jbig2` | 0.3.1 | Apache-2.0 OR MIT |
| `hayro-jpeg2000` | 0.3.5 | Apache-2.0 OR MIT |
| `hayro-postscript` | 0.2.0 | Apache-2.0 OR MIT |
| `hayro-svg` | 0.7.0 | Apache-2.0 OR MIT |
| `hayro-syntax` | 0.7.2 | Apache-2.0 OR MIT |
| `heck` | 0.5.0 | MIT OR Apache-2.0 |
| `hypher` | 0.1.8 | MIT OR Apache-2.0 |
| `iana-time-zone` | 0.1.65 | MIT OR Apache-2.0 |
| `icu_collator` | 2.4.1 | Unicode-3.0 |
| `icu_collator_data` | 2.4.0 | Unicode-3.0 |
| `icu_collections` | 2.4.0 | Unicode-3.0 |
| `icu_locale` | 2.4.0 | Unicode-3.0 |
| `icu_locale_core` | 2.4.0 | Unicode-3.0 |
| `icu_locale_data` | 2.4.0 | Unicode-3.0 |
| `icu_locale_fallback` | 2.4.0 | Unicode-3.0 |
| `icu_locale_fallback_data` | 2.4.0 | Unicode-3.0 |
| `icu_normalizer` | 2.4.0 | Unicode-3.0 |
| `icu_normalizer_data` | 2.4.0 | Unicode-3.0 |
| `icu_properties` | 2.4.0 | Unicode-3.0 |
| `icu_properties_data` | 2.4.0 | Unicode-3.0 |
| `icu_provider` | 2.4.0 | Unicode-3.0 |
| `icu_provider_blob` | 2.4.0 | Unicode-3.0 |
| `icu_segmenter` | 2.4.0 | Unicode-3.0 |
| `icu_segmenter_data` | 2.4.0 | Unicode-3.0 |
| `idna` | 1.1.0 | MIT OR Apache-2.0 |
| `idna_adapter` | 1.2.2 | Apache-2.0 OR MIT |
| `image` | 0.25.10 | MIT OR Apache-2.0 |
| `image-webp` | 0.2.5 | MIT OR Apache-2.0 |
| `imagesize` | 0.14.0 | MIT |
| `indexmap` | 2.14.2 | Apache-2.0 OR MIT |
| `is_terminal_polyfill` | 1.70.2 | MIT OR Apache-2.0 |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `kamadak-exif` | 0.6.2 | BSD-2-Clause |
| `kurbo` | 0.13.1 | Apache-2.0 OR MIT |
| `libc` | 0.2.191 | MIT OR Apache-2.0 |
| `libm` | 0.2.16 | MIT |
| `linebender_resource_handle` | 0.1.1 | Apache-2.0 OR MIT |
| `linked-hash-map` | 0.5.6 | MIT/Apache-2.0 |
| `linux-raw-sys` | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `lipsum` | 0.9.1 | MIT |
| `litemap` | 0.8.3 | Unicode-3.0 |
| `lock_api` | 0.4.14 | MIT OR Apache-2.0 |
| `log` | 0.4.35 | MIT OR Apache-2.0 |
| `memchr` | 2.8.4 | Unlicense OR MIT |
| `memmap2` | 0.9.12 | MIT OR Apache-2.0 |
| `miniz_oxide` | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| `miniz_oxide` | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| `moxcms` | 0.8.2 | BSD-3-Clause OR Apache-2.0 |
| `mutate_once` | 0.1.2 | BSD-2-Clause |
| `native-tls` | 0.2.18 | MIT OR Apache-2.0 |
| `num-bigint` | 0.4.8 | MIT OR Apache-2.0 |
| `num-conv` | 0.2.2 | MIT OR Apache-2.0 |
| `num-integer` | 0.1.47 | MIT OR Apache-2.0 |
| `num-traits` | 0.2.19 | MIT OR Apache-2.0 |
| `object` | 0.39.1 | Apache-2.0 OR MIT |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 |
| `openssl` | 0.10.82 | Apache-2.0 |
| `openssl-macros` | 0.1.1 | MIT/Apache-2.0 |
| `openssl-probe` | 0.2.2 | MIT OR Apache-2.0 |
| `openssl-sys` | 0.9.118 | MIT |
| `option-ext` | 0.2.0 | MPL-2.0 |
| `palette` | 0.7.7 | MIT OR Apache-2.0 |
| `palette_derive` | 0.7.7 | MIT OR Apache-2.0 |
| `palette_math` | 0.7.7 | MIT OR Apache-2.0 |
| `parking_lot` | 0.12.5 | MIT OR Apache-2.0 |
| `parking_lot_core` | 0.9.12 | MIT OR Apache-2.0 |
| `paste` | 1.0.15 | MIT OR Apache-2.0 |
| `peniko` | 0.6.1 | Apache-2.0 OR MIT |
| `percent-encoding` | 2.3.2 | MIT OR Apache-2.0 |
| `phf` | 0.13.1 | MIT |
| `phf_generator` | 0.13.1 | MIT |
| `phf_macros` | 0.13.1 | MIT |
| `phf_shared` | 0.13.1 | MIT |
| `pic-scale` | 0.7.16 | BSD-3-Clause OR Apache-2.0 |
| `pico-args` | 0.5.0 | MIT |
| `pkg-config` | 0.3.34 | MIT OR Apache-2.0 |
| `plist` | 1.10.5 | MIT |
| `png` | 0.18.1 | MIT OR Apache-2.0 |
| `polycool` | 0.4.0 | MIT OR Apache-2.0 |
| `portable-atomic` | 1.15.0 | Apache-2.0 OR MIT |
| `postcard` | 1.2.0 | MIT OR Apache-2.0 |
| `potential_utf` | 0.1.6 | Unicode-3.0 |
| `powerfmt` | 0.2.1 | MIT OR Apache-2.0 |
| `ppv-lite86` | 0.2.21 | MIT OR Apache-2.0 |
| `proc-macro-hack` | 0.5.20+deprecated | MIT OR Apache-2.0 |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 |
| `psm` | 0.1.32 | MIT OR Apache-2.0 |
| `pxfm` | 0.2.1 | BSD-3-Clause OR Apache-2.0 |
| `quick-error` | 2.0.1 | MIT/Apache-2.0 |
| `quick-xml` | 0.38.4 | MIT |
| `quick-xml` | 0.42.0 | MIT |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `rand` | 0.8.8 | MIT OR Apache-2.0 |
| `rand_chacha` | 0.3.1 | MIT OR Apache-2.0 |
| `rand_core` | 0.6.4 | MIT OR Apache-2.0 |
| `rayon` | 1.12.0 | MIT OR Apache-2.0 |
| `rayon-core` | 1.13.0 | MIT OR Apache-2.0 |
| `read-fonts` | 0.39.2 | MIT OR Apache-2.0 |
| `regex` | 1.13.2 | MIT OR Apache-2.0 |
| `regex-automata` | 0.4.19 | MIT OR Apache-2.0 |
| `regex-syntax` | 0.8.12 | MIT OR Apache-2.0 |
| `roman-numerals-rs` | 3.1.0 | 0BSD OR CC0-1.0 |
| `roxmltree` | 0.21.3 | MIT OR Apache-2.0 |
| `rust_decimal` | 1.43.0 | MIT |
| `rustc-hash` | 2.1.4 | Apache-2.0 OR MIT |
| `rustix` | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `rustybuzz` | 0.20.1 | MIT |
| `ryu` | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| `same-file` | 1.0.6 | Unlicense/MIT |
| `scopeguard` | 1.2.0 | MIT OR Apache-2.0 |
| `semver` | 1.0.28 | MIT OR Apache-2.0 |
| `serde` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `serde_path_to_error` | 0.1.20 | MIT OR Apache-2.0 |
| `serde_spanned` | 0.6.9 | MIT OR Apache-2.0 |
| `serde_spanned` | 1.1.3 | MIT OR Apache-2.0 |
| `serde_yaml` | 0.9.34+deprecated | MIT OR Apache-2.0 |
| `shlex` | 2.0.1 | MIT OR Apache-2.0 |
| `simd-adler32` | 0.3.10 | MIT |
| `simplecss` | 0.2.2 | Apache-2.0 OR MIT |
| `siphasher` | 1.0.5 | MIT OR Apache-2.0 |
| `skrifa` | 0.42.1 | MIT OR Apache-2.0 |
| `slab` | 0.4.12 | MIT |
| `slotmap` | 1.1.1 | Zlib |
| `smallvec` | 1.16.6 | MIT OR Apache-2.0 |
| `spin` | 0.9.9 | MIT |
| `stable_deref_trait` | 1.2.1 | MIT OR Apache-2.0 |
| `stacker` | 0.1.25 | MIT OR Apache-2.0 |
| `strict-num` | 0.1.1 | MIT |
| `strsim` | 0.11.1 | MIT |
| `strum` | 0.27.2 | MIT |
| `strum_macros` | 0.27.2 | MIT |
| `svgtypes` | 0.16.2 | Apache-2.0 OR MIT |
| `syn` | 2.0.119 | MIT OR Apache-2.0 |
| `syn` | 3.0.10 | MIT OR Apache-2.0 |
| `synstructure` | 0.14.0 | MIT |
| `syntect` | 5.3.0 | MIT |
| `tar` | 0.4.46 | MIT OR Apache-2.0 |
| `termcolor` | 1.4.1 | Unlicense OR MIT |
| `thin-vec` | 0.2.21 | MIT OR Apache-2.0 |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 |
| `thiserror-impl` | 2.0.21 | MIT OR Apache-2.0 |
| `time` | 0.3.55 | MIT OR Apache-2.0 |
| `time-core` | 0.1.9 | MIT OR Apache-2.0 |
| `time-macros` | 0.2.32 | MIT OR Apache-2.0 |
| `tiny-skia-path` | 0.12.0 | BSD-3-Clause |
| `tinystr` | 0.8.5 | Unicode-3.0 |
| `tinyvec` | 1.13.3 | Zlib OR Apache-2.0 OR MIT |
| `toml` | 0.8.23 | MIT OR Apache-2.0 |
| `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_datetime` | 0.6.11 | MIT OR Apache-2.0 |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_edit` | 0.22.27 | MIT OR Apache-2.0 |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_write` | 0.1.2 | MIT OR Apache-2.0 |
| `toml_writer` | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 |
| `ttf-parser` | 0.25.1 | MIT OR Apache-2.0 |
| `two-face` | 0.4.5 | MIT OR Apache-2.0 |
| `typed-arena` | 2.0.2 | MIT |
| `typst` | 0.15.1 | Apache-2.0 |
| `typst-assets` | 0.15.1 | Apache-2.0 |
| `typst-eval` | 0.15.1 | Apache-2.0 |
| `typst-html` | 0.15.1 | Apache-2.0 |
| `typst-kit` | 0.15.1 | Apache-2.0 |
| `typst-layout` | 0.15.1 | Apache-2.0 |
| `typst-library` | 0.15.1 | Apache-2.0 |
| `typst-macros` | 0.15.1 | Apache-2.0 |
| `typst-realize` | 0.15.1 | Apache-2.0 |
| `typst-svg` | 0.15.1 | Apache-2.0 |
| `typst-syntax` | 0.15.1 | Apache-2.0 |
| `typst-timing` | 0.15.1 | Apache-2.0 |
| `typst-utils` | 0.15.1 | Apache-2.0 |
| `unic-langid` | 0.9.6 | MIT OR Apache-2.0 |
| `unic-langid-impl` | 0.9.6 | MIT OR Apache-2.0 |
| `unic-langid-macros` | 0.9.6 | MIT OR Apache-2.0 |
| `unic-langid-macros-impl` | 0.9.6 | MIT OR Apache-2.0 |
| `unicode-bidi` | 0.3.18 | MIT OR Apache-2.0 |
| `unicode-bidi-mirroring` | 0.4.0 | MIT/Apache-2.0 |
| `unicode-ccc` | 0.4.0 | MIT/Apache-2.0 |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `unicode-math-class` | 0.1.0 | MIT OR Apache-2.0 |
| `unicode-normalization` | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `unicode-properties` | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `unicode-script` | 0.5.9 | MIT OR Apache-2.0 |
| `unicode-segmentation` | 1.14.0 | MIT OR Apache-2.0 |
| `unicode-vo` | 0.1.0 | MIT/Apache-2.0 |
| `unicode-width` | 0.1.14 | MIT OR Apache-2.0 |
| `unsafe-libyaml` | 0.2.11 | MIT |
| `unscanny` | 0.1.0 | MIT OR Apache-2.0 |
| `ureq` | 2.12.1 | MIT OR Apache-2.0 |
| `url` | 2.5.9 | MIT OR Apache-2.0 |
| `usvg` | 0.47.0 | Apache-2.0 OR MIT |
| `utf16_iter` | 1.1.0 | Apache-2.0 OR MIT |
| `utf8_iter` | 1.1.0 | Apache-2.0 OR MIT |
| `utf8parse` | 0.2.2 | Apache-2.0 OR MIT |
| `utf_types` | 1.0.0 | Apache-2.0 OR MIT |
| `vcpkg` | 0.2.15 | MIT/Apache-2.0 |
| `vello_common` | 0.0.8 | Apache-2.0 OR MIT |
| `vello_cpu` | 0.0.8 | Apache-2.0 OR MIT |
| `version_check` | 0.9.5 | MIT/Apache-2.0 |
| `walkdir` | 2.5.1 | Unlicense/MIT |
| `wasmi` | 1.1.0 | MIT/Apache-2.0 |
| `wasmi_collections` | 1.1.0 | MIT/Apache-2.0 |
| `wasmi_core` | 1.1.0 | MIT/Apache-2.0 |
| `wasmi_ir` | 1.1.0 | MIT/Apache-2.0 |
| `wasmparser` | 0.239.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `weezl` | 0.1.12 | MIT OR Apache-2.0 |
| `winnow` | 0.7.15 | MIT |
| `winnow` | 1.0.5 | MIT |
| `write16` | 1.0.0 | Apache-2.0 OR MIT |
| `writeable` | 0.6.4 | Unicode-3.0 |
| `xattr` | 1.7.0 | MIT OR Apache-2.0 |
| `xmlwriter` | 0.1.0 | MIT |
| `yaml-rust` | 0.4.5 | MIT/Apache-2.0 |
| `yoke` | 0.8.4 | Unicode-3.0 |
| `yoke-derive` | 0.8.4 | Unicode-3.0 |
| `zerocopy` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| `zerocopy-derive` | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| `zerofrom` | 0.1.8 | Unicode-3.0 |
| `zerofrom-derive` | 0.1.8 | Unicode-3.0 |
| `zerotrie` | 0.2.5 | Unicode-3.0 |
| `zerovec` | 0.11.9 | Unicode-3.0 |
| `zerovec-derive` | 0.11.7 | Unicode-3.0 |
| `zlib-rs` | 0.6.9 | Zlib |
| `zmij` | 1.0.23 | MIT |
| `zune-core` | 0.5.4 | MIT OR Apache-2.0 OR Zlib |
| `zune-jpeg` | 0.5.15 | MIT OR Apache-2.0 OR Zlib |

#### 4.5.2 Only with `--features vendor-openssl`: 1 crates

| Crate | Version | License |
|---|---|---|
| `openssl-src` | 300.6.1+3.6.3 | MIT/Apache-2.0 |

#### 4.5.3 Not linked on Linux (other targets / inactive optional features): 39 crates

| Crate | Version | License |
|---|---|---|
| `android_system_properties` | 0.1.7 | MIT OR Apache-2.0 |
| `anstyle-wincon` | 3.0.12 | MIT OR Apache-2.0 |
| `core-foundation` | 0.10.1 | MIT OR Apache-2.0 |
| `core-foundation-sys` | 0.8.7 | MIT OR Apache-2.0 |
| `crunchy` | 0.2.4 | MIT |
| `errno` | 0.3.15 | MIT OR Apache-2.0 |
| `futures-core` | 0.3.34 | MIT OR Apache-2.0 |
| `futures-task` | 0.3.34 | MIT OR Apache-2.0 |
| `futures-util` | 0.3.34 | MIT OR Apache-2.0 |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 |
| `glifo` | 0.1.1 | Apache-2.0 OR MIT |
| `iana-time-zone-haiku` | 0.1.2 | MIT OR Apache-2.0 |
| `js-sys` | 0.3.107 | MIT OR Apache-2.0 |
| `libredox` | 0.1.25 | MIT |
| `once_cell_polyfill` | 1.70.2 | MIT OR Apache-2.0 |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| `redox_syscall` | 0.5.18 | MIT |
| `redox_users` | 0.5.3 | MIT |
| `rustversion` | 1.0.23 | MIT OR Apache-2.0 |
| `schannel` | 0.1.31 | MIT |
| `security-framework` | 3.7.0 | MIT OR Apache-2.0 |
| `security-framework-sys` | 2.17.0 | MIT OR Apache-2.0 |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 |
| `vello_common` | 0.0.9 | Apache-2.0 OR MIT |
| `wasm-bindgen` | 0.2.130 | MIT OR Apache-2.0 |
| `wasm-bindgen-macro` | 0.2.130 | MIT OR Apache-2.0 |
| `wasm-bindgen-macro-support` | 0.2.130 | MIT OR Apache-2.0 |
| `wasm-bindgen-shared` | 0.2.130 | MIT OR Apache-2.0 |
| `winapi-util` | 0.1.11 | Unlicense OR MIT |
| `windows-core` | 0.62.2 | MIT OR Apache-2.0 |
| `windows-implement` | 0.60.2 | MIT OR Apache-2.0 |
| `windows-interface` | 0.59.3 | MIT OR Apache-2.0 |
| `windows-link` | 0.101.0 | MIT OR Apache-2.0 |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 |
| `windows-result` | 0.4.1 | MIT OR Apache-2.0 |
| `windows-strings` | 0.5.1 | MIT OR Apache-2.0 |
| `windows-sys` | 0.101.0 | MIT OR Apache-2.0 |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 |

#### 4.5.4 Development only (tests; not distributed): 9 crates

| Crate | Version | License |
|---|---|---|
| `assert_cmd` | 2.2.2 | MIT OR Apache-2.0 |
| `difflib` | 0.4.0 | MIT |
| `float-cmp` | 0.10.0 | MIT |
| `normalize-line-endings` | 0.3.0 | Apache-2.0 |
| `predicates` | 3.1.4 | MIT OR Apache-2.0 |
| `predicates-core` | 1.0.10 | MIT OR Apache-2.0 |
| `predicates-tree` | 1.0.13 | MIT OR Apache-2.0 |
| `termtree` | 0.5.1 | MIT |
| `wait-timeout` | 0.2.1 | MIT/Apache-2.0 |

### 4.6 License texts and copyright notices

The Apache License 2.0 text used by every `Apache-2.0` crate (and by `typst-lens` itself) is the file `LICENSE` of this distribution. Below, every other license file that ships with a crate in the groups 4.5.1-4.5.3 is reproduced verbatim from one representative crate per distinct text (texts that differ only in copyright lines are shown once, together with all copyright lines found in the crates they cover). Apache-2.0 files that differ from the standard text only by formatting are not repeated; Apache-2.0 files that add the LLVM exception are reproduced.

#### 4.6 MPL-2.0

**MPL-2.0 text #1** from `option-ext 0.2.0` `LICENSE.txt`; also covers 1 file(s): option-ext 0.2.0 (`LICENSE.txt`).

Copyright lines in these files:

- `option-ext 0.2.0`: (c) under Patent Claims infringed by Covered Software in the absence of

~~~~text
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in 
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
~~~~

#### 4.6 Unicode

**Unicode text #2** from `icu_collator 2.4.1` `LICENSE`; also covers 27 file(s): icu_collator 2.4.1 (`LICENSE`), icu_collator_data 2.4.0 (`LICENSE`), icu_collections 2.4.0 (`LICENSE`), icu_locale 2.4.0 (`LICENSE`), icu_locale_core 2.4.0 (`LICENSE`), icu_locale_data 2.4.0 (`LICENSE`), icu_locale_fallback 2.4.0 (`LICENSE`), icu_locale_fallback_data 2.4.0 (`LICENSE`), icu_normalizer 2.4.0 (`LICENSE`), icu_normalizer_data 2.4.0 (`LICENSE`), icu_properties 2.4.0 (`LICENSE`), icu_properties_data 2.4.0 (`LICENSE`), icu_provider 2.4.0 (`LICENSE`), icu_provider_blob 2.4.0 (`LICENSE`), icu_segmenter 2.4.0 (`LICENSE`), icu_segmenter_data 2.4.0 (`LICENSE`), litemap 0.8.3 (`LICENSE`), potential_utf 0.1.6 (`LICENSE`), tinystr 0.8.5 (`LICENSE`), writeable 0.6.4 (`LICENSE`), yoke 0.8.4 (`LICENSE`), yoke-derive 0.8.4 (`LICENSE`), zerofrom 0.1.8 (`LICENSE`), zerofrom-derive 0.1.8 (`LICENSE`), zerotrie 0.2.5 (`LICENSE`), zerovec 0.11.9 (`LICENSE`), zerovec-derive 0.11.7 (`LICENSE`).

Copyright lines in these files:

- `icu_collator 2.4.1`: Copyright © 2020-2024 Unicode, Inc.
- `icu_collator_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_collections 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_locale 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_locale_core 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_locale_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_locale_fallback 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_locale_fallback_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_normalizer 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_normalizer_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_properties 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_properties_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_provider 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_provider_blob 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_segmenter 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `icu_segmenter_data 2.4.0`: Copyright © 2020-2024 Unicode, Inc.
- `litemap 0.8.3`: Copyright © 2020-2024 Unicode, Inc.
- `potential_utf 0.1.6`: Copyright © 2020-2024 Unicode, Inc.
- `tinystr 0.8.5`: Copyright © 2020-2024 Unicode, Inc.
- `writeable 0.6.4`: Copyright © 2020-2024 Unicode, Inc.
- `yoke 0.8.4`: Copyright © 2020-2024 Unicode, Inc.
- `yoke-derive 0.8.4`: Copyright © 2020-2024 Unicode, Inc.
- `zerofrom 0.1.8`: Copyright © 2020-2024 Unicode, Inc.
- `zerofrom-derive 0.1.8`: Copyright © 2020-2024 Unicode, Inc.
- `zerotrie 0.2.5`: Copyright © 2020-2024 Unicode, Inc.
- `zerovec 0.11.9`: Copyright © 2020-2024 Unicode, Inc.
- `zerovec-derive 0.11.7`: Copyright © 2020-2024 Unicode, Inc.

~~~~text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2020-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
~~~~

**Unicode text #3** from `unicode-ident 1.0.27` `LICENSE-UNICODE`; also covers 3 file(s): unicode-ident 1.0.27 (`LICENSE-UNICODE`), unicode-normalization 0.1.26 (`LICENSE-UNICODE`), unicode-properties 0.1.5 (`LICENSE-UNICODE`).

Copyright lines in these files:

- `unicode-ident 1.0.27`: Copyright © 1991-2023 Unicode, Inc.
- `unicode-normalization 0.1.26`: Copyright © 1991-2023 Unicode, Inc.
- `unicode-properties 0.1.5`: Copyright © 1991-2026 Unicode, Inc.

~~~~text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
~~~~

#### 4.6 MIT

**MIT text #4** from `adler2 2.0.1` `LICENSE-MIT`; also covers 138 file(s): adler2 2.0.1 (`LICENSE-MIT`), arrayvec 0.7.9 (`LICENSE-MIT`), autocfg 1.5.1 (`LICENSE-MIT`), az 1.3.0 (`LICENSE-MIT`), biblatex 0.12.0 (`LICENSE-MIT`), bit-set 0.8.0 (`LICENSE-MIT`), bit-vec 0.8.0 (`LICENSE-MIT`), bitflags 2.13.2 (`LICENSE-MIT`), bumpalo 3.20.4 (`LICENSE-MIT`), by_address 1.2.1 (`LICENSE-MIT`), cc 1.14.0 (`LICENSE-MIT`), cfg-if 1.0.5 (`LICENSE-MIT`), citationberg 0.7.0 (`LICENSE-MIT`), core-foundation 0.10.1 (`LICENSE-MIT`), core-foundation-sys 0.8.7 (`LICENSE-MIT`), data-url 0.3.2 (`LICENSE-MIT`), displaydoc 0.2.7 (`LICENSE-MIT`), either 1.19.0 (`LICENSE-MIT`), env_proxy 0.4.1 (`LICENSE-MIT`), equivalent 1.0.3 (`LICENSE-MIT`), errno 0.3.15 (`LICENSE-MIT`), euclid 0.22.14 (`LICENSE-MIT`), fastrand 2.5.0 (`LICENSE-MIT`), fearless_simd 0.4.1 (`LICENSE-MIT`), fearless_simd 1.3.0 (`LICENSE-MIT`), filetime 0.2.30 (`LICENSE-MIT`), find-msvc-tools 0.1.18 (`LICENSE-MIT`), flate2 1.1.11 (`LICENSE-MIT`), fnv 1.0.7 (`LICENSE-MIT`), font-types 0.11.3 (`LICENSE-MIT`), form_urlencoded 1.2.3 (`LICENSE-MIT`), futures-core 0.3.34 (`LICENSE-MIT`), futures-task 0.3.34 (`LICENSE-MIT`), futures-util 0.3.34 (`LICENSE-MIT`), getrandom 0.4.4 (`LICENSE-MIT`), glifo 0.1.1 (`LICENSE-MIT`), hashbrown 0.17.2 (`LICENSE-MIT`), hayagriva 0.10.1 (`LICENSE-MIT`), heck 0.5.0 (`LICENSE-MIT`), iana-time-zone 0.1.65 (`LICENSE-MIT`), iana-time-zone-haiku 0.1.2 (`LICENSE-MIT`), idna 1.1.0 (`LICENSE-MIT`), idna_adapter 1.2.2 (`LICENSE-MIT`), indexmap 2.14.2 (`LICENSE-MIT`), itoa 1.0.19 (`LICENSE-MIT`), js-sys 0.3.107 (`LICENSE-MIT`), kurbo 0.13.1 (`LICENSE-MIT`), libc 0.2.191 (`LICENSE-MIT`), linked-hash-map 0.5.6 (`LICENSE-MIT`), linux-raw-sys 0.12.1 (`LICENSE-MIT`), lock_api 0.4.14 (`LICENSE-MIT`), log 0.4.35 (`LICENSE-MIT`), memmap2 0.9.12 (`LICENSE-MIT`), num-bigint 0.4.8 (`LICENSE-MIT`), num-integer 0.1.47 (`LICENSE-MIT`), num-traits 0.2.19 (`LICENSE-MIT`), object 0.39.1 (`LICENSE-MIT`), once_cell 1.21.4 (`LICENSE-MIT`), openssl-probe 0.2.2 (`LICENSE-MIT`), openssl-src 300.6.1+3.6.3 (`LICENSE-MIT`), openssl-sys 0.9.118 (`LICENSE-MIT`), parking_lot 0.12.5 (`LICENSE-MIT`), parking_lot_core 0.9.12 (`LICENSE-MIT`), paste 1.0.15 (`LICENSE-MIT`), peniko 0.6.1 (`LICENSE-MIT`), percent-encoding 2.3.2 (`LICENSE-MIT`), pin-project-lite 0.2.19 (`LICENSE-MIT`), pkg-config 0.3.34 (`LICENSE-MIT`), png 0.18.1 (`LICENSE-MIT`), polycool 0.4.0 (`LICENSE-MIT`), portable-atomic 1.15.0 (`LICENSE-MIT`), postcard 1.2.0 (`LICENSE-MIT`), ppv-lite86 0.2.21 (`LICENSE-MIT`), proc-macro-hack 0.5.20+deprecated (`LICENSE-MIT`), proc-macro2 1.0.107 (`LICENSE-MIT`), quote 1.0.47 (`LICENSE-MIT`), rand 0.8.8 (`LICENSE-MIT`), rand_chacha 0.3.1 (`LICENSE-MIT`), rand_core 0.6.4 (`LICENSE-MIT`), rayon 1.12.0 (`LICENSE-MIT`), rayon-core 1.13.0 (`LICENSE-MIT`), read-fonts 0.39.2 (`LICENSE-MIT`), regex 1.13.2 (`LICENSE-MIT`), regex-automata 0.4.19 (`LICENSE-MIT`), regex-syntax 0.8.12 (`LICENSE-MIT`), rustc-hash 2.1.4 (`LICENSE-MIT`), rustix 1.1.6 (`LICENSE-MIT`), rustversion 1.0.23 (`LICENSE-MIT`), scopeguard 1.2.0 (`LICENSE-MIT`), semver 1.0.28 (`LICENSE-MIT`), serde 1.0.230 (`LICENSE-MIT`), serde_core 1.0.230 (`LICENSE-MIT`), serde_derive 1.0.230 (`LICENSE-MIT`), serde_json 1.0.157 (`LICENSE-MIT`), serde_path_to_error 0.1.20 (`LICENSE-MIT`), serde_yaml 0.9.34+deprecated (`LICENSE-MIT`), skrifa 0.42.1 (`LICENSE-MIT`), slab 0.4.12 (`LICENSE`), smallvec 1.16.6 (`LICENSE-MIT`), stable_deref_trait 1.2.1 (`LICENSE-MIT`), stacker 0.1.25 (`LICENSE-MIT`), syn 2.0.119 (`LICENSE-MIT`), syn 3.0.10 (`LICENSE-MIT`), tar 0.4.46 (`LICENSE-MIT`), tempfile 3.27.0 (`LICENSE-MIT`), thin-vec 0.2.21 (`LICENSE-MIT`), thiserror 2.0.21 (`LICENSE-MIT`), thiserror-impl 2.0.21 (`LICENSE-MIT`), unic-langid 0.9.6 (`LICENSE-MIT`), unic-langid-impl 0.9.6 (`LICENSE-MIT`), unic-langid-macros 0.9.6 (`LICENSE-MIT`), unic-langid-macros-impl 0.9.6 (`LICENSE-MIT`), unicode-bidi 0.3.18 (`LICENSE-MIT`), unicode-ident 1.0.27 (`LICENSE-MIT`), unicode-normalization 0.1.26 (`LICENSE-MIT`), unicode-properties 0.1.5 (`LICENSE-MIT`), unicode-segmentation 1.14.0 (`LICENSE-MIT`), unicode-width 0.1.14 (`LICENSE-MIT`), unsafe-libyaml 0.2.11 (`LICENSE-MIT`), url 2.5.9 (`LICENSE-MIT`), usvg 0.47.0 (`LICENSE-MIT`), utf16_iter 1.1.0 (`LICENSE-MIT`), utf8_iter 1.1.0 (`LICENSE-MIT`), utf8parse 0.2.2 (`LICENSE-MIT`), utf_types 1.0.0 (`LICENSE-MIT`), vcpkg 0.2.15 (`LICENSE-MIT`), vello_common 0.0.8 (`LICENSE-MIT`), vello_common 0.0.9 (`LICENSE-MIT`), vello_cpu 0.0.8 (`LICENSE-MIT`), wasm-bindgen 0.2.130 (`LICENSE-MIT`), wasm-bindgen-macro 0.2.130 (`LICENSE-MIT`), wasm-bindgen-macro-support 0.2.130 (`LICENSE-MIT`), wasm-bindgen-shared 0.2.130 (`LICENSE-MIT`), write16 1.0.0 (`LICENSE-MIT`), xattr 1.7.0 (`LICENSE-MIT`), zerocopy 0.8.66 (`LICENSE-MIT`), zerocopy-derive 0.8.66 (`LICENSE-MIT`), zmij 1.0.23 (`LICENSE-MIT`).

Copyright lines in these files:

- `arrayvec 0.7.9`: Copyright (c) Ulrik Sverdrup "bluss" 2015-2023
- `autocfg 1.5.1`: Copyright (c) 2018 Josh Stone
- `az 1.3.0`: Copyright © 2019–2026 Trevor Spiteri
- `bit-set 0.8.0`: Copyright (c) 2023 The Rust Project Developers
- `bit-vec 0.8.0`: Copyright (c) 2023 The Rust Project Developers
- `bitflags 2.13.2`: Copyright (c) 2014 The Rust Project Developers
- `bumpalo 3.20.4`: Copyright (c) 2019 Nick Fitzgerald
- `by_address 1.2.1`: Copyright (c) 2017 Matt Brubeck
- `cc 1.14.0`: Copyright (c) 2014 Alex Crichton
- `cfg-if 1.0.5`: Copyright (c) 2014 Alex Crichton
- `core-foundation 0.10.1`: Copyright (c) 2012-2013 Mozilla Foundation
- `core-foundation-sys 0.8.7`: Copyright (c) 2012-2013 Mozilla Foundation
- `data-url 0.3.2`: Copyright (c) 2013-2025 The rust-url developers
- `either 1.19.0`: Copyright (c) 2015
- `env_proxy 0.4.1`: Copyright (c) 2010 The Rust Project Developers
- `equivalent 1.0.3`: Copyright (c) 2016--2023
- `errno 0.3.15`: Copyright (c) 2014 Chris Wong
- `euclid 0.22.14`: Copyright (c) 2012-2013 Mozilla Foundation
- `fearless_simd 0.4.1`: Copyright (c) 2018 Raph Levien
- `filetime 0.2.30`: Copyright (c) 2014 Alex Crichton
- `find-msvc-tools 0.1.18`: Copyright (c) 2014 Alex Crichton
- `flate2 1.1.11`: Copyright (c) 2014-2026 Alex Crichton
- `fnv 1.0.7`: Copyright (c) 2017 Contributors
- `font-types 0.11.3`: Copyright (c) 2019 Colin Rothfels
- `form_urlencoded 1.2.3`: Copyright (c) 2013-2016 The rust-url developers
- `futures-core 0.3.34`: Copyright (c) 2016 Alex Crichton
- `futures-core 0.3.34`: Copyright (c) 2017 The Tokio Authors
- `futures-task 0.3.34`: Copyright (c) 2016 Alex Crichton
- `futures-task 0.3.34`: Copyright (c) 2017 The Tokio Authors
- `futures-util 0.3.34`: Copyright (c) 2016 Alex Crichton
- `futures-util 0.3.34`: Copyright (c) 2017 The Tokio Authors
- `getrandom 0.4.4`: Copyright (c) 2018-2026 The rust-random Project Developers
- `getrandom 0.4.4`: Copyright (c) 2014 The Rust Project Developers
- `glifo 0.1.1`: Copyright 2025 the Vello Authors
- `hashbrown 0.17.2`: Copyright (c) 2016 Amanieu d'Antras
- `heck 0.5.0`: Copyright (c) 2015 The Rust Project Developers
- `iana-time-zone 0.1.65`: Copyright (c) 2020 Andrew D. Straw
- `iana-time-zone-haiku 0.1.2`: Copyright (c) 2020 Andrew D. Straw
- `idna 1.1.0`: Copyright (c) 2013-2025 The rust-url developers
- `idna_adapter 1.2.2`: Copyright (c) The rust-url developers
- `indexmap 2.14.2`: Copyright (c) 2016--2017
- `js-sys 0.3.107`: Copyright (c) 2014 Alex Crichton
- `kurbo 0.13.1`: Copyright (c) 2018 Raph Levien
- `libc 0.2.191`: Copyright (c) The Rust Project Developers
- `linked-hash-map 0.5.6`: Copyright (c) 2015 The Rust Project Developers
- `lock_api 0.4.14`: Copyright (c) 2016 The Rust Project Developers
- `log 0.4.35`: Copyright (c) 2014 The Rust Project Developers
- `memmap2 0.9.12`: Copyright (c) 2020 Yevhenii Reizner
- `memmap2 0.9.12`: Copyright (c) 2015 Dan Burkert
- `num-bigint 0.4.8`: Copyright (c) 2014 The Rust Project Developers
- `num-integer 0.1.47`: Copyright (c) 2014 The Rust Project Developers
- `num-traits 0.2.19`: Copyright (c) 2014 The Rust Project Developers
- `object 0.39.1`: Copyright (c) 2015 The Gimli Developers
- `openssl-probe 0.2.2`: Copyright (c) 2014 Alex Crichton
- `openssl-src 300.6.1+3.6.3`: Copyright (c) 2014 Alex Crichton
- `openssl-sys 0.9.118`: Copyright (c) 2014 Alex Crichton
- `parking_lot 0.12.5`: Copyright (c) 2016 The Rust Project Developers
- `parking_lot_core 0.9.12`: Copyright (c) 2016 The Rust Project Developers
- `peniko 0.6.1`: Copyright (c) 2018 Raph Levien
- `percent-encoding 2.3.2`: Copyright (c) 2013-2025 The rust-url developers
- `pkg-config 0.3.34`: Copyright (c) 2014 Alex Crichton
- `png 0.18.1`: Copyright (c) 2015 nwin
- `polycool 0.4.0`: Copyright (c) 2018 Raph Levien
- `postcard 1.2.0`: Copyright (c) 2019 Anthony James Munns
- `ppv-lite86 0.2.21`: Copyright (c) 2019 The CryptoCorrosion Contributors
- `proc-macro-hack 0.5.20+deprecated`: Copyright (c) 2018 David Tolnay
- `rand 0.8.8`: Copyright 2018 Developers of the Rand project
- `rand 0.8.8`: Copyright (c) 2014 The Rust Project Developers
- `rand_chacha 0.3.1`: Copyright 2018 Developers of the Rand project
- `rand_chacha 0.3.1`: Copyright (c) 2014 The Rust Project Developers
- `rand_core 0.6.4`: Copyright 2018 Developers of the Rand project
- `rand_core 0.6.4`: Copyright (c) 2014 The Rust Project Developers
- `rayon 1.12.0`: Copyright (c) 2010 The Rust Project Developers
- `rayon-core 1.13.0`: Copyright (c) 2010 The Rust Project Developers
- `read-fonts 0.39.2`: Copyright (c) 2019 Colin Rothfels
- `regex 1.13.2`: Copyright (c) 2014 The Rust Project Developers
- `regex-automata 0.4.19`: Copyright (c) 2014 The Rust Project Developers
- `regex-syntax 0.8.12`: Copyright (c) 2014 The Rust Project Developers
- `scopeguard 1.2.0`: Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers
- `skrifa 0.42.1`: Copyright (c) 2019 Colin Rothfels
- `slab 0.4.12`: Copyright (c) 2019 Carl Lerche
- `smallvec 1.16.6`: Copyright (c) 2018 The Servo Project Developers
- `stable_deref_trait 1.2.1`: Copyright (c) 2017 Robert Grosse
- `stacker 0.1.25`: Copyright (c) 2014 Alex Crichton
- `tar 0.4.46`: Copyright (c) The tar-rs Project Contributors
- `tempfile 3.27.0`: Copyright (c) 2015 Steven Allen
- `unicode-bidi 0.3.18`: Copyright (c) 2015 The Rust Project Developers
- `unicode-normalization 0.1.26`: Copyright (c) 2015 The Rust Project Developers
- `unicode-properties 0.1.5`: Copyright (c) 2015 The Rust Project Developers
- `unicode-segmentation 1.14.0`: Copyright (c) 2015 The Rust Project Developers
- `unicode-width 0.1.14`: Copyright (c) 2015 The Rust Project Developers
- `url 2.5.9`: Copyright (c) 2013-2025 The rust-url developers
- `usvg 0.47.0`: Copyright 2017 the Resvg Authors
- `utf16_iter 1.1.0`: Copyright Mozilla Foundation
- `utf8_iter 1.1.0`: Copyright Mozilla Foundation
- `utf8parse 0.2.2`: Copyright (c) 2016 Joe Wilm
- `utf_types 1.0.0`: Copyright Mozilla Foundation
- `vcpkg 0.2.15`: Copyright (c) 2017 Jim McGrath
- `vello_common 0.0.8`: Copyright 2020 the Vello Authors
- `vello_cpu 0.0.8`: Copyright 2020 the Vello Authors
- `wasm-bindgen 0.2.130`: Copyright (c) 2014 Alex Crichton
- `wasm-bindgen-macro 0.2.130`: Copyright (c) 2014 Alex Crichton
- `wasm-bindgen-macro-support 0.2.130`: Copyright (c) 2014 Alex Crichton
- `wasm-bindgen-shared 0.2.130`: Copyright (c) 2014 Alex Crichton
- `write16 1.0.0`: Copyright Mozilla Foundation
- `xattr 1.7.0`: Copyright (c) 2015 Steven Allen
- `zerocopy 0.8.66`: Copyright 2023 The Fuchsia Authors
- `zerocopy-derive 0.8.66`: Copyright 2023 The Fuchsia Authors

~~~~text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #5** from `aho-corasick 1.1.5` `LICENSE-MIT`; also covers 16 file(s): aho-corasick 1.1.5 (`LICENSE-MIT`), base64 0.22.1 (`LICENSE-MIT`), base64 0.23.1 (`LICENSE-MIT`), bstr 1.14.0 (`LICENSE-MIT`), byteorder-lite 0.1.0 (`LICENSE-MIT`), csv 1.4.0 (`LICENSE-MIT`), csv-core 0.1.13 (`LICENSE-MIT`), globset 0.4.22 (`LICENSE-MIT`), memchr 2.8.4 (`LICENSE-MIT`), quick-xml 0.38.4 (`LICENSE-MIT.md`), quick-xml 0.42.0 (`LICENSE-MIT.md`), same-file 1.0.6 (`LICENSE-MIT`), shlex 2.0.1 (`LICENSE-MIT`), termcolor 1.4.1 (`LICENSE-MIT`), walkdir 2.5.1 (`LICENSE-MIT`), winapi-util 0.1.11 (`LICENSE-MIT`).

Copyright lines in these files:

- `aho-corasick 1.1.5`: Copyright (c) 2015 Andrew Gallant
- `base64 0.22.1`: Copyright (c) 2015 Alice Maz
- `base64 0.23.1`: Copyright (c) 2025 Alice Maz, Marshall Pierce
- `bstr 1.14.0`: Copyright (c) 2018-2019 Andrew Gallant
- `byteorder-lite 0.1.0`: Copyright (c) 2015 Andrew Gallant
- `csv 1.4.0`: Copyright (c) 2015 Andrew Gallant
- `csv-core 0.1.13`: Copyright (c) 2015 Andrew Gallant
- `globset 0.4.22`: Copyright (c) 2015 Andrew Gallant
- `memchr 2.8.4`: Copyright (c) 2015 Andrew Gallant
- `quick-xml 0.38.4`: Copyright (c) 2016 Johann Tuffe
- `same-file 1.0.6`: Copyright (c) 2017 Andrew Gallant
- `shlex 2.0.1`: Copyright (c) 2015 Nicholas Allegra (comex).
- `termcolor 1.4.1`: Copyright (c) 2015 Andrew Gallant
- `walkdir 2.5.1`: Copyright (c) 2015 Andrew Gallant
- `winapi-util 0.1.11`: Copyright (c) 2017 Andrew Gallant

~~~~text
The MIT License (MIT)

Copyright (c) 2015 Andrew Gallant

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

**MIT text #6** from `android_system_properties 0.1.7` `LICENSE-MIT`; also covers 9 file(s): android_system_properties 0.1.7 (`LICENSE-MIT`), guillotiere 0.7.0 (`LICENSE-MIT`), phf 0.13.1 (`LICENSE`), phf_generator 0.13.1 (`LICENSE`), phf_macros 0.13.1 (`LICENSE`), phf_shared 0.13.1 (`LICENSE`), security-framework 3.7.0 (`LICENSE-MIT`), security-framework-sys 2.17.0 (`LICENSE-MIT`), version_check 0.9.5 (`LICENSE-MIT`).

Copyright lines in these files:

- `android_system_properties 0.1.7`: Copyright (c) 2013 Nicolas Silva
- `guillotiere 0.7.0`: Copyright (c) 2019 Nicolas Silva
- `phf 0.13.1`: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- `phf_generator 0.13.1`: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- `phf_macros 0.13.1`: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- `phf_shared 0.13.1`: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- `security-framework 3.7.0`: Copyright (c) 2015 Steven Fackler
- `security-framework-sys 2.17.0`: Copyright (c) 2015 Steven Fackler
- `version_check 0.9.5`: Copyright (c) 2017-2018 Sergio Benitez

~~~~text
The MIT License (MIT)

Copyright (c) 2013 Nicolas Silva

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #7** from `anstream 1.0.1` `LICENSE-MIT`; also covers 37 file(s): anstream 1.0.1 (`LICENSE-MIT`), anstyle 1.0.15 (`LICENSE-MIT`), anstyle-parse 1.0.1 (`LICENSE-MIT`), anstyle-query 1.1.6 (`LICENSE-MIT`), clap 4.6.10 (`LICENSE-MIT`), clap_builder 4.6.10 (`LICENSE-MIT`), clap_derive 4.6.9 (`LICENSE-MIT`), clap_lex 1.1.2 (`LICENSE-MIT`), cobs 0.3.0 (`LICENSE-MIT`), colorchoice 1.0.6 (`LICENSE-MIT`), deranged 0.5.9 (`LICENSE-MIT`), dirs 6.0.0 (`LICENSE-MIT`), dirs-sys 0.5.0 (`LICENSE-MIT`), float-cmp 0.9.0 (`LICENSE`), foreign-types 0.3.2 (`LICENSE-MIT`), foreign-types-shared 0.1.1 (`LICENSE-MIT`), is_terminal_polyfill 1.70.2 (`LICENSE-MIT`), native-tls 0.2.18 (`LICENSE-MIT`), num-conv 0.2.2 (`LICENSE-MIT`), openssl-macros 0.1.1 (`LICENSE-MIT`), plist 1.10.5 (`LICENCE`), powerfmt 0.2.1 (`LICENSE-MIT`), quick-error 2.0.1 (`LICENSE-MIT`), serde_spanned 0.6.9 (`LICENSE-MIT`), serde_spanned 1.1.3 (`LICENSE-MIT`), siphasher 1.0.5 (`LICENSE-MIT`), time 0.3.55 (`LICENSE-MIT`), time-core 0.1.9 (`LICENSE-MIT`), time-macros 0.2.32 (`LICENSE-MIT`), toml 0.8.23 (`LICENSE-MIT`), toml 1.2.3+spec-1.1.0 (`LICENSE-MIT`), toml_datetime 0.6.11 (`LICENSE-MIT`), toml_datetime 1.1.3+spec-1.1.0 (`LICENSE-MIT`), toml_edit 0.22.27 (`LICENSE-MIT`), toml_parser 1.1.7+spec-1.1.0 (`LICENSE-MIT`), toml_write 0.1.2 (`LICENSE-MIT`), toml_writer 1.2.0+spec-1.1.0 (`LICENSE-MIT`).

Copyright lines in these files:

- `anstream 1.0.1`: Copyright (c) Individual contributors
- `anstyle 1.0.15`: Copyright (c) Individual contributors
- `anstyle-parse 1.0.1`: Copyright (c) Individual contributors
- `anstyle-query 1.1.6`: Copyright (c) Individual contributors
- `clap 4.6.10`: Copyright (c) Individual contributors
- `clap_builder 4.6.10`: Copyright (c) Individual contributors
- `clap_derive 4.6.9`: Copyright (c) Individual contributors
- `clap_lex 1.1.2`: Copyright (c) Individual contributors
- `cobs 0.3.0`: Copyright (c) 2015 The cobs.rs Developers
- `colorchoice 1.0.6`: Copyright (c) Individual contributors
- `deranged 0.5.9`: Copyright (c) 2024 Jacob Pratt et al.
- `dirs 6.0.0`: Copyright (c) 2018-2019 dirs-rs contributors
- `dirs-sys 0.5.0`: Copyright (c) 2018-2019 dirs-rs contributors
- `float-cmp 0.9.0`: Copyright (c) 2014-2020 Optimal Computing (NZ) Ltd
- `foreign-types 0.3.2`: Copyright (c) 2017 The foreign-types Developers
- `foreign-types-shared 0.1.1`: Copyright (c) 2017 The foreign-types Developers
- `is_terminal_polyfill 1.70.2`: Copyright (c) Individual contributors
- `native-tls 0.2.18`: Copyright (c) 2016 The rust-native-tls Developers
- `num-conv 0.2.2`: Copyright (c) Jacob Pratt
- `openssl-macros 0.1.1`: Copyright (c) 2022 Steven Fackler
- `plist 1.10.5`: Copyright (c) 2015 Edward Barnard
- `powerfmt 0.2.1`: Copyright (c) 2023 Jacob Pratt et al.
- `quick-error 2.0.1`: Copyright (c) 2015 The quick-error Developers
- `serde_spanned 0.6.9`: Copyright (c) Individual contributors
- `time 0.3.55`: Copyright (c) Jacob Pratt et al.
- `time-core 0.1.9`: Copyright (c) Jacob Pratt et al.
- `time-macros 0.2.32`: Copyright (c) Jacob Pratt et al.
- `toml 0.8.23`: Copyright (c) Individual contributors
- `toml_datetime 0.6.11`: Copyright (c) Individual contributors
- `toml_edit 0.22.27`: Copyright (c) Individual contributors
- `toml_parser 1.1.7+spec-1.1.0`: Copyright (c) Individual contributors
- `toml_write 0.1.2`: Copyright (c) Individual contributors
- `toml_writer 1.2.0+spec-1.1.0`: Copyright (c) Individual contributors

~~~~text
Copyright (c) Individual contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

**MIT text #8** from `bincode 1.3.3` `LICENSE.md`; also covers 20 file(s): bincode 1.3.3 (`LICENSE.md`), color_quant 1.1.0 (`LICENSE`), crunchy 0.2.4 (`LICENSE`), fontdb 0.23.0 (`LICENSE`), gif 0.14.2 (`LICENSE-MIT`), palette 0.7.7 (`LICENSE-MIT`), palette_derive 0.7.7 (`LICENSE-MIT`), palette_math 0.7.7 (`LICENSE_MIT`), redox_users 0.5.3 (`LICENSE`), roxmltree 0.21.3 (`LICENSE-MIT`), rustybuzz 0.20.1 (`LICENSE`), simplecss 0.2.2 (`LICENSE-MIT`), spin 0.9.9 (`LICENSE`), strsim 0.11.1 (`LICENSE`), unicode-bidi-mirroring 0.4.0 (`LICENSE-MIT`), unicode-ccc 0.4.0 (`LICENSE-MIT`), unicode-vo 0.1.0 (`LICENSE-MIT`), weezl 0.1.12 (`LICENSE-MIT`), xmlwriter 0.1.0 (`LICENSE`), yaml-rust 0.4.5 (`LICENSE-MIT`).

Copyright lines in these files:

- `bincode 1.3.3`: Copyright (c) 2014 Ty Overby
- `color_quant 1.1.0`: Copyright (c) 2016 PistonDevelopers
- `crunchy 0.2.4`: Copyright 2017-2023 Eira Fransham.
- `fontdb 0.23.0`: Copyright (c) 2020 Yevhenii Reizner
- `gif 0.14.2`: Copyright (c) 2015 nwin
- `palette 0.7.7`: Copyright (c) 2015 Erik Hedvall
- `palette_derive 0.7.7`: Copyright (c) 2015 Erik Hedvall
- `palette_math 0.7.7`: Copyright (c) 2015 Erik Hedvall
- `redox_users 0.5.3`: Copyright (c) 2017 Jose Narvaez
- `roxmltree 0.21.3`: Copyright (c) 2018 Yevhenii Reizner
- `rustybuzz 0.20.1`: Copyright (c) HarfBuzz developers
- `rustybuzz 0.20.1`: Copyright (c) 2020 Yevhenii Reizner
- `simplecss 0.2.2`: Copyright (c) 2018 Reizner Evgeniy
- `spin 0.9.9`: Copyright (c) 2014 Mathijs van de Nes
- `strsim 0.11.1`: Copyright (c) 2015 Danny Guo
- `strsim 0.11.1`: Copyright (c) 2016 Titus Wormer <tituswormer@gmail.com
- `strsim 0.11.1`: Copyright (c) 2018 Akash Kurdekar
- `unicode-bidi-mirroring 0.4.0`: Copyright (c) 2020 Yevhenii Reizner
- `unicode-ccc 0.4.0`: Copyright (c) 2020 Yevhenii Reizner
- `unicode-vo 0.1.0`: Copyright (c) 2018 Reizner Evgeniy
- `weezl 0.1.12`: Copyright (c) HeroicKatora 2020
- `xmlwriter 0.1.0`: Copyright (c) 2019 Reizner Evgeniy
- `yaml-rust 0.4.5`: Copyright (c) 2015 Chen Yuheng

~~~~text
The MIT License (MIT)

Copyright (c) 2014 Ty Overby

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

**MIT text #9** from `bytemuck 1.25.2` `LICENSE-MIT`; also covers 2 file(s): bytemuck 1.25.2 (`LICENSE-MIT`), bytemuck_derive 1.12.1 (`LICENSE-MIT`).

Copyright lines in these files:

- `bytemuck 1.25.2`: Copyright (c) 2019 Daniel "Lokathor" Gee.
- `bytemuck_derive 1.12.1`: Copyright (c) 2019 Daniel "Lokathor" Gee.

~~~~text
MIT License

Copyright (c) 2019 Daniel "Lokathor" Gee.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next paragraph) shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #10** from `chinese-number 0.7.8` `LICENSE`; also covers 32 file(s): chinese-number 0.7.8 (`LICENSE`), chinese-variant 1.1.6 (`LICENSE`), color 0.3.3 (`LICENSE-MIT`), comemo 0.5.1 (`LICENSE-MIT`), core_maths 0.1.1 (`LICENSE`), crc32fast 1.5.6 (`LICENSE-MIT`), ecow 0.2.6 (`LICENSE-MIT`), enum-ordinalize 4.4.2 (`LICENSE`), enum-ordinalize-derive 4.4.2 (`LICENSE`), fontconfig-parser 0.5.9 (`LICENSE`), half 2.7.1 (`LICENSE-MIT`), hypher 0.1.8 (`LICENSE-MIT`), imagesize 0.14.0 (`LICENSE`), libredox 0.1.25 (`LICENSE`), linebender_resource_handle 0.1.1 (`LICENSE-MIT`), lipsum 0.9.1 (`LICENSE`), miniz_oxide 0.8.9 (`LICENSE-MIT.md`), miniz_oxide 0.8.9 (`LICENSE`), miniz_oxide 0.9.1 (`LICENSE-MIT.md`), miniz_oxide 0.9.1 (`LICENSE`), rust_decimal 1.43.0 (`LICENSE`), simd-adler32 0.3.10 (`LICENSE.md`), strum 0.27.2 (`LICENSE`), strum_macros 0.27.2 (`LICENSE`), syntect 5.3.0 (`LICENSE.txt`), two-face 0.4.5 (`LICENSE-MIT`), typed-arena 2.0.2 (`LICENSE`), unicode-math-class 0.1.0 (`LICENSE-MIT`), unscanny 0.1.0 (`LICENSE-MIT`), ureq 2.12.1 (`LICENSE-MIT`), zune-core 0.5.4 (`LICENSE-MIT`), zune-jpeg 0.5.15 (`LICENSE-MIT`).

Copyright lines in these files:

- `chinese-number 0.7.8`: Copyright (c) 2018 magiclen.org (Ron Li)
- `chinese-variant 1.1.6`: Copyright (c) 2018 magiclen.org (Ron Li)
- `core_maths 0.1.1`: Copyright (c) 2024 Robert Bastian
- `crc32fast 1.5.6`: Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors
- `enum-ordinalize 4.4.2`: Copyright (c) 2023 magiclen.org (Ron Li)
- `enum-ordinalize-derive 4.4.2`: Copyright (c) 2023 magiclen.org (Ron Li)
- `fontconfig-parser 0.5.9`: Copyright (c) 2021 Riey
- `imagesize 0.14.0`: Copyright (c) 2017 Maiddog
- `libredox 0.1.25`: Copyright (c) 2023 4lDO2
- `lipsum 0.9.1`: Copyright (c) 2017 Martin Geisler
- `miniz_oxide 0.8.9`: Copyright 2013-2014 RAD Game Tools and Valve Software
- `miniz_oxide 0.8.9`: Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
- `miniz_oxide 0.8.9`: Copyright (c) 2017 Frommi
- `miniz_oxide 0.8.9`: Copyright (c) 2017-2024 oyvindln
- `rust_decimal 1.43.0`: Copyright (c) 2016 Paul Mason
- `simd-adler32 0.3.10`: Copyright (c) [2021] [Marvin Countryman]
- `strum 0.27.2`: Copyright (c) 2019 Peter Glotfelty
- `strum_macros 0.27.2`: Copyright (c) 2019 Peter Glotfelty
- `syntect 5.3.0`: Copyright (c) 2017 Tristan Hume, Keith Hall, Google Inc and other contributors
- `two-face 0.4.5`: Copyright (c) 2023-2023 The `two-face` developers (https://github.com/CosmicHorrorDev/two-face).
- `typed-arena 2.0.2`: Copyright (c) 2018 The typed-arena developers
- `ureq 2.12.1`: Copyright (c) 2019 Martin Algesten
- `zune-core 0.5.4`: Copyright (c) zune-image developers
- `zune-jpeg 0.5.15`: Copyright (c) zune-image developers

~~~~text
MIT License

Copyright (c) 2018 magiclen.org (Ron Li)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

**MIT text #11** from `crossbeam-deque 0.8.8` `LICENSE-MIT`; also covers 3 file(s): crossbeam-deque 0.8.8 (`LICENSE-MIT`), crossbeam-epoch 0.9.21 (`LICENSE-MIT`), crossbeam-utils 0.8.23 (`LICENSE-MIT`).

Copyright lines in these files:

- `crossbeam-deque 0.8.8`: Copyright (c) 2019 The Crossbeam Project Developers
- `crossbeam-epoch 0.9.21`: Copyright (c) 2019 The Crossbeam Project Developers
- `crossbeam-utils 0.8.23`: Copyright (c) 2019 The Crossbeam Project Developers

~~~~text
The MIT License (MIT)

Copyright (c) 2019 The Crossbeam Project Developers

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #12** from `fancy-regex 0.16.2` `LICENSE`; also covers 1 file(s): fancy-regex 0.16.2 (`LICENSE`).

Copyright lines in these files:

- `fancy-regex 0.16.2`: Copyright 2015 The Fancy Regex Authors.

~~~~text
The MIT License

Copyright 2015 The Fancy Regex Authors.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~

**MIT text #13** from `fdeflate 0.3.7` `LICENSE-MIT`; also covers 4 file(s): fdeflate 0.3.7 (`LICENSE-MIT`), image 0.25.10 (`LICENSE-MIT`), image-webp 0.2.5 (`LICENSE-MIT`), unicode-script 0.5.9 (`LICENSE-MIT`).

Copyright lines in these files:

- `unicode-script 0.5.9`: Copyright (c) 2019 Manish Goregaokar

~~~~text
MIT License

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #14** from `hayro 0.7.1` `LICENSE-MIT`; also covers 10 file(s): hayro 0.7.1 (`LICENSE-MIT`), hayro-ccitt 0.3.0 (`LICENSE-MIT`), hayro-ccitt 0.4.0 (`LICENSE-MIT`), hayro-cmap 0.1.2 (`LICENSE-MIT`), hayro-interpret 0.7.0 (`LICENSE-MIT`), hayro-jbig2 0.3.1 (`LICENSE-MIT`), hayro-jpeg2000 0.3.5 (`LICENSE-MIT`), hayro-postscript 0.2.0 (`LICENSE-MIT`), hayro-svg 0.7.0 (`LICENSE-MIT`), hayro-syntax 0.7.2 (`LICENSE-MIT`).

Copyright lines in these files:

- `hayro 0.7.1`: Copyright (c) The Hayro Authors
- `hayro-ccitt 0.3.0`: Copyright (c) The Hayro Authors
- `hayro-cmap 0.1.2`: Copyright (c) The Hayro Authors
- `hayro-interpret 0.7.0`: Copyright (c) The Hayro Authors
- `hayro-jbig2 0.3.1`: Copyright (c) The Hayro Authors
- `hayro-jpeg2000 0.3.5`: Copyright (c) The Hayro Authors
- `hayro-postscript 0.2.0`: Copyright (c) The Hayro Authors
- `hayro-svg 0.7.0`: Copyright (c) The Hayro Authors
- `hayro-syntax 0.7.2`: Copyright (c) The Hayro Authors

~~~~text
Copyright (c) The Hayro Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the “Software”), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #15** from `pico-args 0.5.0` `LICENSE`; also covers 4 file(s): pico-args 0.5.0 (`LICENSE`), strict-num 0.1.1 (`LICENSE`), svgtypes 0.16.2 (`LICENSE-MIT`), ttf-parser 0.25.1 (`LICENSE-MIT`).

Copyright lines in these files:

- `pico-args 0.5.0`: Copyright (c) 2019 Yevhenii Reizner
- `strict-num 0.1.1`: Copyright (c) 2022 Yevhenii Reizner
- `svgtypes 0.16.2`: Copyright (c) 2018 Yevhenii Reizner
- `ttf-parser 0.25.1`: Copyright (c) 2018 Yevhenii Reizner

~~~~text
Copyright (c) 2019 Yevhenii Reizner

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.

~~~~

**MIT text #16** from `psm 0.1.32` `LICENSE-MIT`; also covers 1 file(s): psm 0.1.32 (`LICENSE-MIT`).

Copyright lines in these files:

- `psm 0.1.32`: Copyright © 2018, Simonas Kazlauskas

~~~~text
Copyright © 2018, Simonas Kazlauskas

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #17** from `redox_syscall 0.5.18` `LICENSE`; also covers 1 file(s): redox_syscall 0.5.18 (`LICENSE`).

Copyright lines in these files:

- `redox_syscall 0.5.18`: Copyright (c) 2017 Redox OS Developers

~~~~text
Copyright (c) 2017 Redox OS Developers

MIT License

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #18** from `schannel 0.1.31` `LICENSE.md`; also covers 3 file(s): schannel 0.1.31 (`LICENSE.md`), synstructure 0.14.0 (`LICENSE`), tinyvec 1.13.3 (`LICENSE-MIT.md`).

Copyright lines in these files:

- `schannel 0.1.31`: Copyright (c) 2015 steffengy
- `synstructure 0.14.0`: Copyright 2016 Nika Layzell

~~~~text
Copyright (c) 2015 steffengy
Portions of `src/link.rs` copyright (c) Microsoft Corporation.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

**MIT text #19** from `windows-core 0.62.2` `license-mit`; also covers 9 file(s): windows-core 0.62.2 (`license-mit`), windows-implement 0.60.2 (`license-mit`), windows-interface 0.59.3 (`license-mit`), windows-link 0.101.0 (`license-mit`), windows-link 0.2.1 (`license-mit`), windows-result 0.4.1 (`license-mit`), windows-strings 0.5.1 (`license-mit`), windows-sys 0.101.0 (`license-mit`), windows-sys 0.61.2 (`license-mit`).

Copyright lines in these files:

- `windows-core 0.62.2`: Copyright (c) Microsoft Corporation.
- `windows-implement 0.60.2`: Copyright (c) Microsoft Corporation.
- `windows-interface 0.59.3`: Copyright (c) Microsoft Corporation.
- `windows-link 0.101.0`: Copyright (c) Microsoft Corporation.
- `windows-result 0.4.1`: Copyright (c) Microsoft Corporation.
- `windows-strings 0.5.1`: Copyright (c) Microsoft Corporation.
- `windows-sys 0.101.0`: Copyright (c) Microsoft Corporation.

~~~~text
    MIT License

    Copyright (c) Microsoft Corporation.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE
~~~~

**MIT text #20** from `winnow 0.7.15` `LICENSE-MIT`; also covers 2 file(s): winnow 0.7.15 (`LICENSE-MIT`), winnow 1.0.5 (`LICENSE-MIT`).

~~~~text
Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

#### 4.6 BSD-3-Clause

**BSD-3-Clause text #21** from `moxcms 0.8.2` `LICENSE.md`; also covers 3 file(s): moxcms 0.8.2 (`LICENSE.md`), pic-scale 0.7.16 (`LICENSE.md`), pxfm 0.2.1 (`LICENSE.md`).

Copyright lines in these files:

- `moxcms 0.8.2`: Copyright (c) Radzivon Bartoshyk. All rights reserved.
- `pic-scale 0.7.16`: Copyright (c) Radzivon Bartoshyk. All rights reserved.
- `pxfm 0.2.1`: Copyright (c) Radzivon Bartoshyk. All rights reserved.

~~~~text
Copyright (c) Radzivon Bartoshyk. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

1.  Redistributions of source code must retain the above copyright notice, this
    list of conditions and the following disclaimer.

2.  Redistributions in binary form must reproduce the above copyright notice,
    this list of conditions and the following disclaimer in the documentation
    and/or other materials provided with the distribution.

3.  Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived from
    this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

**BSD-3-Clause text #22** from `tiny-skia-path 0.12.0` `LICENSE`; also covers 1 file(s): tiny-skia-path 0.12.0 (`LICENSE`).

Copyright lines in these files:

- `tiny-skia-path 0.12.0`: Copyright (c) 2011 Google Inc. All rights reserved.
- `tiny-skia-path 0.12.0`: Copyright (c) 2020 Yevhenii Reizner All rights reserved.

~~~~text
Copyright (c) 2011 Google Inc. All rights reserved.
Copyright (c) 2020 Yevhenii Reizner All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

  * Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.

  * Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in
    the documentation and/or other materials provided with the
    distribution.

  * Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived
    from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

#### 4.6 BSD-2-Clause

**BSD-2-Clause text #23** from `arrayref 0.3.9` `LICENSE`; also covers 1 file(s): arrayref 0.3.9 (`LICENSE`).

Copyright lines in these files:

- `arrayref 0.3.9`: Copyright (c) 2015 David Roundy <roundyd@physics.oregonstate.edu

~~~~text
Copyright (c) 2015 David Roundy <roundyd@physics.oregonstate.edu>
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

**BSD-2-Clause text #24** from `kamadak-exif 0.6.2` `LICENSE`; also covers 2 file(s): kamadak-exif 0.6.2 (`LICENSE`), mutate_once 0.1.2 (`LICENSE`).

Copyright lines in these files:

- `kamadak-exif 0.6.2`: Copyright (c) 2016-2023 KAMADA Ken'ichi.
- `mutate_once 0.1.2`: Copyright (c) 2019 KAMADA Ken'ichi.

~~~~text
Copyright (c) 2016-2023 KAMADA Ken'ichi.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR AND CONTRIBUTORS ``AS IS'' AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
SUCH DAMAGE.
~~~~

**BSD-2-Clause text #25** from `zerocopy 0.8.66` `LICENSE-BSD`; also covers 2 file(s): zerocopy 0.8.66 (`LICENSE-BSD`), zerocopy-derive 0.8.66 (`LICENSE-BSD`).

Copyright lines in these files:

- `zerocopy 0.8.66`: Copyright 2019 The Fuchsia Authors.
- `zerocopy-derive 0.8.66`: Copyright 2019 The Fuchsia Authors.

~~~~text
Copyright 2019 The Fuchsia Authors.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

#### 4.6 Zlib

**Zlib text #26** from `bytemuck 1.25.2` `LICENSE-ZLIB`; also covers 8 file(s): bytemuck 1.25.2 (`LICENSE-ZLIB`), bytemuck_derive 1.12.1 (`LICENSE-ZLIB`), foldhash 0.2.0 (`LICENSE`), miniz_oxide 0.8.9 (`LICENSE-ZLIB.md`), miniz_oxide 0.9.1 (`LICENSE-ZLIB.md`), slotmap 1.1.1 (`LICENSE`), tinyvec 1.13.3 (`LICENSE-ZLIB.md`), zlib-rs 0.6.9 (`LICENSE`).

Copyright lines in these files:

- `bytemuck 1.25.2`: Copyright (c) 2019 Daniel "Lokathor" Gee.
- `bytemuck_derive 1.12.1`: Copyright (c) 2019 Daniel "Lokathor" Gee.
- `foldhash 0.2.0`: Copyright (c) 2024 Orson Peters
- `miniz_oxide 0.8.9`: Copyright 2013-2014 RAD Game Tools and Valve Software
- `miniz_oxide 0.8.9`: Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
- `miniz_oxide 0.8.9`: Copyright (c) 2020 Frommi
- `miniz_oxide 0.8.9`: Copyright (c) 2017-2024 oyvindln
- `slotmap 1.1.1`: Copyright (c) 2021 Orson Peters <orsonpeters@gmail.com
- `tinyvec 1.13.3`: Copyright (c) 2019 Daniel "Lokathor" Gee.
- `zlib-rs 0.6.9`: (C) 2024 Trifecta Tech Foundation

~~~~text
Copyright (c) 2019 Daniel "Lokathor" Gee.

This software is provided 'as-is', without any express or implied warranty. In no event will the authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.

2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.
~~~~

**Zlib text #27** from `zune-core 0.5.4` `LICENSE-ZLIB`; also covers 2 file(s): zune-core 0.5.4 (`LICENSE-ZLIB`), zune-jpeg 0.5.15 (`LICENSE-ZLIB`).

Copyright lines in these files:

- `zune-core 0.5.4`: (C) zune-image developers
- `zune-jpeg 0.5.15`: (C) zune-image developers

~~~~text
zlib License

(C) zune-image developers

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
~~~~

#### 4.6 0BSD

**0BSD text #28** from `adler2 2.0.1` `LICENSE-0BSD`; also covers 1 file(s): adler2 2.0.1 (`LICENSE-0BSD`).

Copyright lines in these files:

- `adler2 2.0.1`: Copyright (C) Jonas Schievink <jonasschievink@gmail.com

~~~~text
Copyright (C) Jonas Schievink <jonasschievink@gmail.com>

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
~~~~

#### 4.6 BSL-1.0

**BSL-1.0 text #29** from `ryu 1.0.23` `LICENSE-BOOST`; also covers 1 file(s): ryu 1.0.23 (`LICENSE-BOOST`).

~~~~text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

#### 4.6 Unlicense

**Unlicense text #30** from `aho-corasick 1.1.5` `UNLICENSE`; also covers 10 file(s): aho-corasick 1.1.5 (`UNLICENSE`), byteorder-lite 0.1.0 (`UNLICENSE`), csv 1.4.0 (`UNLICENSE`), csv-core 0.1.13 (`UNLICENSE`), globset 0.4.22 (`UNLICENSE`), memchr 2.8.4 (`UNLICENSE`), same-file 1.0.6 (`UNLICENSE`), termcolor 1.4.1 (`UNLICENSE`), walkdir 2.5.1 (`UNLICENSE`), winapi-util 0.1.11 (`UNLICENSE`).

~~~~text
This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or
distribute this software, either in source code form or as a compiled
binary, for any purpose, commercial or non-commercial, and by any
means.

In jurisdictions that recognize copyright laws, the author or authors
of this software dedicate any and all copyright interest in the
software to the public domain. We make this dedication for the benefit
of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of
relinquishment in perpetuity of all present and future rights to this
software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

For more information, please refer to <http://unlicense.org/>
~~~~

#### 4.6 Apache-2.0

**Apache-2.0 text #31** from `ar_archive_writer 0.5.5` `LICENSE.txt`; also covers 3 file(s): ar_archive_writer 0.5.5 (`LICENSE.txt`), linux-raw-sys 0.12.1 (`LICENSE-Apache-2.0_WITH_LLVM-exception`), rustix 1.1.6 (`LICENSE-Apache-2.0_WITH_LLVM-exception`).

Copyright lines in these files:

- `ar_archive_writer 0.5.5`: copyright license to reproduce, prepare Derivative Works of,
- `ar_archive_writer 0.5.5`: (c) You must retain, in the Source form of any Derivative Works
- `linux-raw-sys 0.12.1`: copyright license to reproduce, prepare Derivative Works of,
- `linux-raw-sys 0.12.1`: (c) You must retain, in the Source form of any Derivative Works
- `rustix 1.1.6`: copyright license to reproduce, prepare Derivative Works of,
- `rustix 1.1.6`: (c) You must retain, in the Source form of any Derivative Works

~~~~text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

    TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

    2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

    3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

    4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

    5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

    6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

    7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

    8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

    9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

    END OF TERMS AND CONDITIONS

    APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

    Copyright [yyyy] [name of copyright owner]

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.


--- LLVM Exceptions to the Apache 2.0 License ----

As an exception, if, as a result of your compiling your source code, portions
of this Software are embedded into an Object form of such source code, you
may redistribute such embedded portions in such Object form without complying
with the conditions of Sections 4(a), 4(b) and 4(d) of the License.

In addition, if you combine or link compiled forms of this Software with
software that is licensed under the GPLv2 ("Combined Software") and if a
court of competent jurisdiction determines that the patent provision (Section
3), the indemnity provision (Section 9) or other Section of the License
conflicts with the conditions of the GPLv2, you may retroactively and
prospectively choose to deem waived or otherwise exclude such Section(s) of
the License, but only in their entirety and only with respect to the Combined
Software.

~~~~

#### 4.6 Other license / copyright notice files

**Other text #32** from `aho-corasick 1.1.5` `COPYING`; also covers 9 file(s): aho-corasick 1.1.5 (`COPYING`), csv 1.4.0 (`COPYING`), csv-core 0.1.13 (`COPYING`), globset 0.4.22 (`COPYING`), memchr 2.8.4 (`COPYING`), same-file 1.0.6 (`COPYING`), termcolor 1.4.1 (`COPYING`), walkdir 2.5.1 (`COPYING`), winapi-util 0.1.11 (`COPYING`).

~~~~text
This project is dual-licensed under the Unlicense and MIT licenses.

You may use this code under the terms of either license.
~~~~

**Other text #33** from `android_system_properties 0.1.7` `LICENSE-APACHE`; also covers 3 file(s): android_system_properties 0.1.7 (`LICENSE-APACHE`), guillotiere 0.7.0 (`LICENSE-APACHE`), shlex 2.0.1 (`LICENSE-APACHE`).

Copyright lines in these files:

- `android_system_properties 0.1.7`: Copyright 2016 Nicolas Silva
- `guillotiere 0.7.0`: Copyright 2019 Nicolas Silva
- `shlex 2.0.1`: Copyright 2015 Nicholas Allegra (comex).

~~~~text
Copyright 2016 Nicolas Silva

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

**Other text #34** from `bstr 1.14.0` `COPYING`; also covers 1 file(s): bstr 1.14.0 (`COPYING`).

~~~~text
This project is licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   https://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   https://opensource.org/licenses/MIT)

at your option.
~~~~

**Other text #35** from `citationberg 0.7.0` `NOTICE`; also covers 1 file(s): citationberg 0.7.0 (`NOTICE`).

~~~~text
Licenses for third party components used by this project can be found below.

================================================================================
The Creative Commons BY-SA 3.0 DEED License applies to:
* The CSL styles found in `tests/dependent/*`
* The CSL styles found in `tests/independent/*`
* The CSL locales found in `tests/locales/*`

https://creativecommons.org/licenses/by-sa/3.0/
~~~~

**Other text #36** from `euclid 0.22.14` `COPYRIGHT`; also covers 5 file(s): euclid 0.22.14 (`COPYRIGHT`), unicode-normalization 0.1.26 (`COPYRIGHT`), unicode-properties 0.1.5 (`COPYRIGHT`), unicode-segmentation 1.14.0 (`COPYRIGHT`), unicode-width 0.1.14 (`COPYRIGHT`).

~~~~text
Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
~~~~

**Other text #37** from `linux-raw-sys 0.12.1` `COPYRIGHT`; also covers 1 file(s): linux-raw-sys 0.12.1 (`COPYRIGHT`).

Copyright lines in these files:

- `linux-raw-sys 0.12.1`: Copyrights in the `linux-raw-sys` project are retained by their contributors.

~~~~text
Short version for non-lawyers:

`linux-raw-sys` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `linux-raw-sys` project are retained by their contributors.
No copyright assignment is required to contribute to the `linux-raw-sys`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `linux-raw-sys`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
~~~~

**Other text #38** from `openssl 0.10.82` `LICENSE`; also covers 1 file(s): openssl 0.10.82 (`LICENSE`).

Copyright lines in these files:

- `openssl 0.10.82`: Copyright 2011-2017 Google Inc.

~~~~text
Copyright 2011-2017 Google Inc.
          2013 Jack Lloyd
          2013-2014 Steven Fackler

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

**Other text #39** from `rand 0.8.8` `COPYRIGHT`; also covers 3 file(s): rand 0.8.8 (`COPYRIGHT`), rand_chacha 0.3.1 (`COPYRIGHT`), rand_core 0.6.4 (`COPYRIGHT`).

Copyright lines in these files:

- `rand 0.8.8`: Copyrights in the Rand project are retained by their contributors. No
- `rand 0.8.8`: copyright assignment is required to contribute to the Rand project.
- `rand_chacha 0.3.1`: Copyrights in the Rand project are retained by their contributors. No
- `rand_chacha 0.3.1`: copyright assignment is required to contribute to the Rand project.
- `rand_core 0.6.4`: Copyrights in the Rand project are retained by their contributors. No
- `rand_core 0.6.4`: copyright assignment is required to contribute to the Rand project.

~~~~text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.

The Rand project includes code from the Rust project
published under these same licenses.
~~~~

**Other text #40** from `rustix 1.1.6` `COPYRIGHT`; also covers 1 file(s): rustix 1.1.6 (`COPYRIGHT`).

Copyright lines in these files:

- `rustix 1.1.6`: Copyrights in the `rustix` project are retained by their contributors.

~~~~text
Short version for non-lawyers:

`rustix` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `rustix` project are retained by their contributors.
No copyright assignment is required to contribute to the `rustix`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `rustix`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
~~~~

**Other text #41** from `siphasher 1.0.5` `COPYING`; also covers 1 file(s): siphasher 1.0.5 (`COPYING`).

Copyright lines in these files:

- `siphasher 1.0.5`: Copyright 2012-2016 The Rust Project Developers.
- `siphasher 1.0.5`: Copyright 2016-2026 Frank Denis.

~~~~text
Copyright 2012-2016 The Rust Project Developers.
Copyright 2016-2026 Frank Denis.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option.
~~~~

**Other text #42** from `unicode-bidi 0.3.18` `COPYRIGHT`; also covers 1 file(s): unicode-bidi 0.3.18 (`COPYRIGHT`).

~~~~text
This project is copyright 2015, The Servo Project Developers (given in the
file AUTHORS).

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
http://opensource.org/licenses/MIT>, at your option. All files in the project
carrying such notice may not be copied, modified, or distributed except
according to those terms.
~~~~

**Other text #43** from `utf16_iter 1.1.0` `COPYRIGHT`; also covers 1 file(s): utf16_iter 1.1.0 (`COPYRIGHT`).

Copyright lines in these files:

- `utf16_iter 1.1.0`: Copyright Mozilla Foundation

~~~~text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf16CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
~~~~

**Other text #44** from `utf8_iter 1.1.0` `COPYRIGHT`; also covers 1 file(s): utf8_iter 1.1.0 (`COPYRIGHT`).

Copyright lines in these files:

- `utf8_iter 1.1.0`: Copyright Mozilla Foundation

~~~~text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf8CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
~~~~

**Other text #45** from `utf_types 1.0.0` `COPYRIGHT`; also covers 2 file(s): utf_types 1.0.0 (`COPYRIGHT`), write16 1.0.0 (`COPYRIGHT`).

Copyright lines in these files:

- `utf_types 1.0.0`: Copyright Mozilla Foundation
- `write16 1.0.0`: Copyright Mozilla Foundation

~~~~text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).
~~~~

#### 4.6 Crates without a license file in their package

These crates ship no license file in the published package; their license is the SPDX expression in the inventory above. Copyright holders are the `authors` listed in each crate's `Cargo.toml` and the upstream repositories. The Typst crates fall under the Apache-2.0 text in `LICENSE`.

| Crate | Version | License | Repository |
|---|---|---|---|
| `codespan-reporting` | 0.11.1 | Apache-2.0 | https://github.com/brendanzab/codespan |
| `comemo-macros` | 0.5.1 | MIT OR Apache-2.0 | https://github.com/typst/comemo |
| `glidesort` | 0.1.2 | MIT OR Apache-2.0 | https://github.com/orlp/glidesort |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | https://github.com/r-efi/r-efi |
| `roman-numerals-rs` | 3.1.0 | 0BSD OR CC0-1.0 | https://github.com/AA-Turner/roman-numerals/ |
| `typst` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-eval` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-html` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-kit` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-layout` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-library` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-macros` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-realize` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-svg` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-syntax` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-timing` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `typst-utils` | 0.15.1 | Apache-2.0 | https://github.com/typst/typst |
| `wasmi` | 1.1.0 | MIT/Apache-2.0 | https://github.com/wasmi-labs/wasmi |
| `wasmi_collections` | 1.1.0 | MIT/Apache-2.0 | https://github.com/wasmi-labs/wasmi |
| `wasmi_core` | 1.1.0 | MIT/Apache-2.0 | https://github.com/wasmi-labs/wasmi |
| `wasmi_ir` | 1.1.0 | MIT/Apache-2.0 | https://github.com/wasmi-labs/wasmi |
| `wasmparser` | 0.239.0 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasm-tools/tree/main/crates/wasmparser |

Crates `anstyle-wincon 3.0.12` and `once_cell_polyfill 1.70.2` (not linked on Linux, not in the local cache) are `MIT OR Apache-2.0` according to crates.io; their license files could not be read locally.

