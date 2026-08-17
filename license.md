LICENSE.md — DAX Registry + Hybrid BitDrop Compression Upgrade

Proprietary License — All Rights Reserved

Copyright © 2026 Thomas Price

1\. Ownership

The DAX Registry Upgrade, Hybrid BitDrop Compression Engine (V3/V5), associated source code, algorithms, documentation, and all derivative components (collectively “the Software”) are the exclusive property of:



Thomas Price  

Louisville, KY

Email: thomaspricetj@gmail.com



All rights are reserved unless explicitly granted in writing.



2\. License Grant (Evaluation Only)

You are granted a non‑exclusive, non‑transferable, revocable evaluation license to:



download



compile



test



analyze



benchmark



the Software solely for internal evaluation purposes.



You may NOT:

use the Software in production



integrate it into commercial products



redistribute it



sublicense it



modify it for external use



publish benchmarks without permission



publish derivative works



use it in any paid service



use it in any distributed system



use it in any agent, registry, or compression pipeline outside evaluation



This evaluation license is strictly limited and automatically terminates if any prohibited action occurs.



3\. Commercial Use Requires Written Permission

Any commercial use, including but not limited to:



production deployment



integration into a product



integration into a service



resale



redistribution



SaaS usage



cloud deployment



enterprise usage



academic usage beyond evaluation



research publication



derivative algorithm development



requires a paid commercial license.



To obtain a commercial license, you must contact:



📧 thomaspricetj@gmail.com



No commercial rights are granted by default.

No exceptions.

No loopholes.



4\. Zero‑Loophole Evaluation Restrictions

To ensure fair and accurate evaluation, the following restrictions apply:



4.1 No Modification of Core Behavior

Evaluators may not alter:



compression mode selection



V3/V5 logic



XOR semantics



registry behavior



delta ordering



metadata structures



sparse/dense detection



DAX‑safe mode



Any modification voids evaluation rights.



4.2 No External Re‑Encoding

Compressed deltas must remain in BitDrop format.

Re‑encoding into other formats is prohibited.



4.3 No Cross‑Mode Mixing

Evaluators may not:



compress with V5 and decompress with V3



compress with V3 and decompress with V5



override hybrid mode selection



Hybrid mode must remain automatic.



4.4 No Artificial Slowdowns

Evaluators may not:



disable SIMD



disable parallelism



inject delays



run in debug mode for performance tests



All performance tests must run in release mode.



4.5 No Misrepresentation of Compression Ratios

Compression ratios must be computed as:



Code

compressed\_size / original\_size

Any other formula is invalid.



4.6 No Unauthorized API Changes

Evaluators may not:



bypass compression



bypass decompression



bypass XOR patching



alter registry API



4.7 No Partial Reconstruction Tests

All reconstruction tests must:



decompress



XOR‑apply



verify full equality



Partial comparisons are invalid.



4.8 No Redistribution of Results Without Permission

Evaluators may not publish:



benchmarks



comparisons



performance claims



compression ratios



reconstruction results



derivative analysis



without written permission from the owner.



5\. Warranty Disclaimer

The Software is provided “AS IS” without warranty of any kind, express or implied, including but not limited to:



fitness for a particular purpose



merchantability



non‑infringement



performance guarantees



correctness guarantees outside evaluation



You assume all risk associated with evaluation.



6\. Limitation of Liability

In no event shall the owner be liable for:



damages



data loss



business interruption



loss of revenue



loss of profits



indirect or consequential damages



arising from evaluation or use of the Software.



7\. Termination

This evaluation license terminates automatically if:



any prohibited action occurs



any modification is made to core behavior



any commercial use occurs without permission



any redistribution occurs



any derivative work is created



any benchmark is published without permission



Upon termination, you must:



delete all copies



delete all derivatives



delete all compiled binaries



cease all evaluation



8\. Commercial Licensing

If you wish to:



use the Software commercially



integrate it into a product



integrate it into a service



publish research



publish benchmarks



obtain redistribution rights



obtain derivative rights



You must obtain a paid commercial license.



Contact:



📧 thomaspricetj@gmail.com



No commercial rights are granted without written approval.



9\. Final Statement

This license is intentionally strict and contains zero loopholes.

Evaluation is allowed.

Commercial use is not.

All rights remain with the owner.



If you like the design, want to use it, or want to buy it:



📧 Email: thomaspricetj@gmail.com



by cloning my design you accept my terms of this agreement.

