# Task20d1 Combined Verification Receipts

This UTF-8 evidence combines this landing's actual commands/native exits/UTCs with decoded historical raw output from the corrected candidate's independent gate. Source log filenames are explicit. Historical logs are not rewritten. Presentation removes trailing horizontal whitespace only to satisfy the staged whitespace gate; commands, timestamps, exit values and substantive output are preserved. Original source hashes are recorded by the evidence audit below.

Current approval is APPROVE / HIGH at2026-10-28T13:28:19.2386321Z in task20d1-gate.md. Independent current full backend467 +8docs, frontend239, static/build gates,22consumer receipts and repeat12 are historical executions on these exact corrected bytes, not claimed as reruns by this landing. This landing separately executes every committed prefix and final MAIN gates below. The original RED actually executed1 test and failed; Cargo exit101 is established by implementation.md Behavioral RED, not by Tee's pipeline exit.

All product hashes are preserved, including runner override96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D. LSP remains UNVERIFIED; fixture receipts do not prove DB durability. No forced timeout/interruption runtime probe is claimed. No product source writes, history rewrites, broad stage, target/cache override or new worktree is used.

## Landing Command Output

START UTC=2026-10-28T13:37:50.5604892Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
f20557e235a37dd03648a9d0a4536c8903a28313
END UTC=2026-10-28T13:37:50.6452076Z EXIT=0 SECONDS=0.0847184
START UTC=2026-10-28T13:37:50.6737452Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks branch --show-current
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
master
END UTC=2026-10-28T13:37:50.7488019Z EXIT=0 SECONDS=0.0750567
START UTC=2026-10-28T13:37:50.7518052Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:37:50.8288957Z EXIT=0 SECONDS=0.0770905
START UTC=2026-10-28T13:37:50.8328996Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --name-only -- . :!.omo :!.playwright-mcp
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/src/ws/actor_transport.rs
backend/src/ws/codec.rs
backend/src/ws/transport.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/ws_security/hostile.rs
END UTC=2026-10-28T13:37:50.9371481Z EXIT=0 SECONDS=0.1042485
Initial modified product exact set PASS (5 paths)
START UTC=2026-10-28T13:37:50.9461559Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --others --exclude-standard -- . :!.omo :!.playwright-mcp
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:37:51.0340005Z EXIT=0 SECONDS=0.0878446
Initial new product exact set PASS (8 paths)
APPROVED SHA256 backend/src/ws/actor_transport.rs C9481CC358371670350FF6E1AE0EBDD7A1793022815AACCF26BAFEFC308088B4
APPROVED SHA256 backend/src/ws/codec.rs B00BF6815F0FB02D1341AD24518A5878E6F84F6A6B89B2C356DC7F77E7EBF4CA
APPROVED SHA256 backend/src/ws/transport.rs B1D00861001AF21C98869D3FB0782E5048024FA57A81D9BFFA0CA253888CB9D3
APPROVED SHA256 backend/tests/settlement_failure_wire/scenario.rs 7D57250DF94AB3F07F8C703495024B741C60BFB554B2DD40D151A6A82B83682A
APPROVED SHA256 backend/tests/ws_security/hostile.rs 0E3ED28001091F802B5A73CE2406F24FFC78987D1A1731E321B93DEAA821E3CB
APPROVED SHA256 backend/tests/room_admin_wire.rs AC2B13C3F574FFE8973FF09B125712E0B826F03896DB04CEFA338B8F20035ED9
APPROVED SHA256 backend/tests/admin_wire/mod.rs 96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D
APPROVED SHA256 backend/tests/admin_wire/observe.rs 0E25B1038CA00C7D6C1F9E1DC438B87FF63F303A31E6A93BB955E127C9AE0E72
APPROVED SHA256 backend/tests/admin_wire/scenario.rs 3D4A8DC4130DC632CEBE29CB426F16FBD1F478F684190302D0903786DE341425
APPROVED SHA256 backend/tests/admin_wire/lifecycle.rs D0EFC77525FB6EACFBC956ABE6F84835CA550B6BA89C4AF1658FDE13A099ECF8
APPROVED SHA256 backend/tests/admin_wire/retry.rs 29740F28276D42EE97C2887F8054E89677C783418C7C19B258C0CB94DC8CFABE
APPROVED SHA256 backend/tests/admin_wire/security.rs A3835A654DCAF1D20A6B796F08A6B7A73FC709FE0E52E3215D7AA97C5AC86638
APPROVED SHA256 backend/examples/room_admin_wire_consumer.rs 323359038A9D4D5049C2FE532599C57E23DA6CCDE070E10AFB105943380665CC
Operation/index-lock markers absent
Relevant Cargo/rustc/rustfmt/Clippy/backend-target executable processes=0
START UTC=2026-10-28T13:37:51.4340255Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --cached --others --exclude-standard
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
.omo/boulder.json
.omo/drafts/openholdem-platform.md
.omo/notepads/openholdem-platform/decisions.md
.omo/notepads/openholdem-platform/disk-cleanup-result.md
.omo/notepads/openholdem-platform/disk-priority.md
.omo/notepads/openholdem-platform/issues.md
.omo/notepads/openholdem-platform/learnings.md
.omo/notepads/openholdem-platform/problems.md
.omo/notepads/openholdem-platform/recovery-status.md
.omo/notepads/openholdem-platform/resume-20261023.md
.omo/notepads/openholdem-platform/root-delivery.md
.omo/notepads/openholdem-platform/single-checkout-migration.md
.omo/notepads/openholdem-platform/single-checkout.md
.omo/notepads/openholdem-platform/task-10-learnings.md
.omo/notepads/openholdem-platform/task-11-learnings.md
.omo/notepads/openholdem-platform/task-12-learnings.md
.omo/notepads/openholdem-platform/task-13-learnings.md
.omo/notepads/openholdem-platform/task-14-learnings.md
.omo/notepads/openholdem-platform/task-15-audit.md
.omo/notepads/openholdem-platform/task-15-learnings.md
.omo/notepads/openholdem-platform/task-16-audit.md
.omo/notepads/openholdem-platform/task-16-learnings.md
.omo/notepads/openholdem-platform/task-25-audit.md
.omo/notepads/openholdem-platform/task-25-learnings.md
.omo/notepads/openholdem-platform/task-3-learnings.md
.omo/notepads/openholdem-platform/task-4-learnings.md
.omo/notepads/openholdem-platform/task-5-learnings.md
.omo/notepads/openholdem-platform/task-6-learnings.md
.omo/notepads/openholdem-platform/task-7-learnings.md
.omo/notepads/openholdem-platform/task-8-learnings.md
.omo/notepads/openholdem-platform/task-9-learnings.md
.omo/notepads/openholdem-platform/task17-audit.md
.omo/notepads/openholdem-platform/task17-learnings.md
.omo/notepads/openholdem-platform/task18-audit.md
.omo/notepads/openholdem-platform/task18-learnings.md
.omo/notepads/openholdem-platform/task18a-learnings.md
.omo/notepads/openholdem-platform/task18ab-parent-verification.md
.omo/notepads/openholdem-platform/task18b-learnings.md
.omo/notepads/openholdem-platform/task18c-learnings.md
.omo/notepads/openholdem-platform/task19-decisions.md
.omo/notepads/openholdem-platform/task19a-learnings.md
.omo/notepads/openholdem-platform/task19a-parent-verification.md
.omo/notepads/openholdem-platform/task19b-learnings.md
.omo/notepads/openholdem-platform/task19c-learnings.md
.omo/notepads/openholdem-platform/task20-baseline.md
.omo/notepads/openholdem-platform/task20-source-handoff.md
.omo/notepads/openholdem-platform/task20b-design.md
.omo/notepads/openholdem-platform/task20c2-commit-plan.md
.omo/notepads/openholdem-platform/task20c2-evidence-landing.md
.omo/notepads/openholdem-platform/task20c2-lint-diagnostics.md
.omo/notepads/openholdem-platform/task20c2-parent-progress.md
.omo/notepads/openholdem-platform/task20c2-recovery-compile.md
.omo/notepads/openholdem-platform/task20c2-recovery-inventory.md
.omo/notepads/openholdem-platform/task20c3-handoff.md
.omo/notepads/openholdem-platform/task20c3-plan.md
.omo/notepads/openholdem-platform/task20c3-recovery-validation.md
.omo/notepads/openholdem-platform/task20c3-resume2-native-source.md
.omo/notepads/openholdem-platform/task20c3-resume2-validation.md
.omo/notepads/openholdem-platform/task20c3-resume2-wire-source.md
.omo/notepads/openholdem-platform/task20c3-resume2.md
.omo/notepads/openholdem-platform/task20c3-resume3.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-composition.md
.omo/notepads/openholdem-platform/task20c3-run4-evidence-landing.md
.omo/notepads/openholdem-platform/task20d1-clippy-first.log
.omo/notepads/openholdem-platform/task20d1-clippy-second.log
.omo/notepads/openholdem-platform/task20d1-clippy-third.log
.omo/notepads/openholdem-platform/task20d1-correction-after.log
.omo/notepads/openholdem-platform/task20d1-correction-audit.ps1
.omo/notepads/openholdem-platform/task20d1-correction-before.log
.omo/notepads/openholdem-platform/task20d1-correction-build.log
.omo/notepads/openholdem-platform/task20d1-correction-clippy.log
.omo/notepads/openholdem-platform/task20d1-correction-consumer.log
.omo/notepads/openholdem-platform/task20d1-correction-fmt.log
.omo/notepads/openholdem-platform/task20d1-correction-test.log
.omo/notepads/openholdem-platform/task20d1-correction-verify.ps1
.omo/notepads/openholdem-platform/task20d1-expanded-first.log
.omo/notepads/openholdem-platform/task20d1-expanded-green.log
.omo/notepads/openholdem-platform/task20d1-extraction-green.log
.omo/notepads/openholdem-platform/task20d1-final-audit.log
.omo/notepads/openholdem-platform/task20d1-final-audit.ps1
.omo/notepads/openholdem-platform/task20d1-final-backend.log
.omo/notepads/openholdem-platform/task20d1-final-build.log
.omo/notepads/openholdem-platform/task20d1-final-clippy.log
.omo/notepads/openholdem-platform/task20d1-final-close-consumer.log
.omo/notepads/openholdem-platform/task20d1-final-consumer.log
.omo/notepads/openholdem-platform/task20d1-final-fmt.log
.omo/notepads/openholdem-platform/task20d1-final-focused.log
.omo/notepads/openholdem-platform/task20d1-final-frontend-build.log
.omo/notepads/openholdem-platform/task20d1-final-frontend-lint.log
.omo/notepads/openholdem-platform/task20d1-final-frontend-test.log
.omo/notepads/openholdem-platform/task20d1-final-frontend-typecheck.log
.omo/notepads/openholdem-platform/task20d1-final-native-consumer.log
.omo/notepads/openholdem-platform/task20d1-final-wire-consumer.log
.omo/notepads/openholdem-platform/task20d1-gate-audit.ps1
.omo/notepads/openholdem-platform/task20d1-gate-backend.log
.omo/notepads/openholdem-platform/task20d1-gate-build.log
.omo/notepads/openholdem-platform/task20d1-gate-clippy.log
.omo/notepads/openholdem-platform/task20d1-gate-close-consumer.log
.omo/notepads/openholdem-platform/task20d1-gate-consumer.log
.omo/notepads/openholdem-platform/task20d1-gate-evidence.log
.omo/notepads/openholdem-platform/task20d1-gate-evidence.ps1
.omo/notepads/openholdem-platform/task20d1-gate-final-recheck.log
.omo/notepads/openholdem-platform/task20d1-gate-final.log
.omo/notepads/openholdem-platform/task20d1-gate-fmt.log
.omo/notepads/openholdem-platform/task20d1-gate-focused.log
.omo/notepads/openholdem-platform/task20d1-gate-freeze.csv
.omo/notepads/openholdem-platform/task20d1-gate-frontend-build.log
.omo/notepads/openholdem-platform/task20d1-gate-frontend-lint.log
.omo/notepads/openholdem-platform/task20d1-gate-frontend-test.log
.omo/notepads/openholdem-platform/task20d1-gate-frontend-typecheck.log
.omo/notepads/openholdem-platform/task20d1-gate-initial.log
.omo/notepads/openholdem-platform/task20d1-gate-native-consumer.log
.omo/notepads/openholdem-platform/task20d1-gate-run.ps1
.omo/notepads/openholdem-platform/task20d1-gate-wire-consumer.log
.omo/notepads/openholdem-platform/task20d1-gate.md
.omo/notepads/openholdem-platform/task20d1-implementation.md
.omo/notepads/openholdem-platform/task20d1-initial-green.log
.omo/notepads/openholdem-platform/task20d1-initial-inventory.log
.omo/notepads/openholdem-platform/task20d1-landing.md
.omo/notepads/openholdem-platform/task20d1-measure.ps1
.omo/notepads/openholdem-platform/task20d1-parent-qa.md
.omo/notepads/openholdem-platform/task20d1-preflight.ps1
.omo/notepads/openholdem-platform/task20d1-red.log
.omo/notepads/openholdem-platform/task20d1-verification.md
.omo/notepads/openholdem-platform/task20d1-verify.ps1
.omo/notepads/openholdem-platform/task44-cleanup.md
.omo/notepads/openholdem-platform/task44-learnings.md
.omo/notepads/openholdem-platform/task44-manual.md
.omo/notepads/openholdem-platform/task44-rawredgreen.md
.omo/notepads/openholdem-platform/task8-9-root-verification.md
.omo/notepads/openholdem-platform/wave1-integration.md
.omo/notepads/openholdem-platform/ws-idle-renewal.md
.omo/run-continuation/ses_e7d57c181ffeDdE9Z42lI6hxmV.json
.omo/run-continuation/ses_e8158dedeffeh9cTrlxzrKeWKY.json
.omo/run-continuation/ses_e85bbc15effe2YITnmoIxQfQQT.json
.omo/run-continuation/ses_e85bbcc97ffe2gwkdhsWgDdE2L.json
.omo/run-continuation/ses_e85ca1946ffeYJIsyWEZDD5mGN.json
.omo/run-continuation/ses_e8a62f251ffe1UOSQdpR5UsPuF.json
.omo/run-continuation/ses_e8d1a9d72ffeBJPb8aLiz2mcO1.json
.omo/run-continuation/ses_e8d1aa7d9ffe1rsdHPIkWEQDWX.json
.omo/run-continuation/ses_e8d219683ffeHZzR7r4FpgXEBs.json
.omo/run-continuation/ses_e9438c81effeK3ZPSdYpzeZKru.json
.omo/run-continuation/ses_e9438d051ffe4wcxMB8RzJrj1I.json
.omo/run-continuation/ses_e944fd2c8ffeLDMd4vWoK6AXy4.json
.omo/run-continuation/ses_e9544516effeTNgFrioemRNSwH.json
.omo/run-continuation/ses_e9544577effeCS6bPT2GiaLnHi.json
.omo/run-continuation/ses_e954bb33dffeGe0esKKdIgb9m5.json
.omo/run-continuation/ses_e96860a14ffebWX8LG5fXJ0Cwp.json
.omo/run-continuation/ses_e96861147ffetdMGYCwfzntVFy.json
.omo/run-continuation/ses_e96861effffeoi6c5fx6dpQHbX.json
.omo/run-continuation/ses_e9686258affeYvyuijnFm81IVN.json
.omo/run-continuation/ses_e9686e81fffe62910A1OSSLodY.json
.omo/run-continuation/ses_e96877c8cffePrUVyJkVSz8LZh.json
.omo/run-continuation/ses_e96890fc9ffelNvTq11vxoENh7.json
.omo/run-continuation/ses_e968a0742ffe2LIM8L1sG1jKJg.json
.omo/run-continuation/ses_e9abe1b52ffeWhUIo2NP9mdOjQ.json
.omo/run-continuation/ses_e9b87e76effeBQdQ3Fc8zuIACj.json
.omo/run-continuation/ses_e9b87f543ffee7fP6kbWObtzaJ.json
.omo/run-continuation/ses_e9b8d3503ffepQD9EoRu1e6Blk.json
.omo/run-continuation/ses_e9f57ccc6ffewHflrIjHQtHobI.json
.omo/run-continuation/ses_ea52421a6ffe8Qnyun937a77JI.json
.omo/run-continuation/ses_ea5257f61ffeTmwVAa8Xkc9UPi.json
.omo/run-continuation/ses_ea537ef8cffeAZWSGyrOLHi1lV.json
.omo/run-continuation/ses_ea57fb966ffeMGPiebdbBmafe9.json
.omo/run-continuation/ses_eae9449e6ffeA8WlvhmIgwMDXu.json
.omo/run-continuation/ses_eafc33071ffeRR27Bbu2vaWyt6.json
.omo/run-continuation/ses_eafc4618fffeuxBcSwxTNfGyVg.json
.omo/run-continuation/ses_eafd7ab61ffeVk70mkCIXEWubG.json
.omo/run-continuation/ses_eafd889b8ffeO8UHRh3aV6C7cu.json
.omo/run-continuation/ses_eafd9011bffeyKmBrz0eafsP8x.json
.omo/run-continuation/ses_eafd9c73bffeiYAgCUy3DKJ9Vp.json
.omo/run-continuation/ses_eafe2e13effe0z9te6Tdcdq4W3.json
.omo/run-continuation/ses_eafe2e15cffeLpJnXqh2kDerc2.json
.omo/run-continuation/ses_eafe2e1c2ffeky442IVgrL5NKv.json
.omo/run-continuation/ses_eb22bd00cffezuVnaNKUj6IVsa.json
.omo/run-continuation/ses_eb3f6cb9dffeXaSlntT9Ymo30o.json
.omo/run-continuation/ses_eb3f81ce5ffeV3WM6cFID2PdCC.json
.omo/run-continuation/ses_eb40d9e72ffekVQf27eH6okCsI.json
.omo/run-continuation/ses_eb40ed86fffeXu4WHHG647kEHf.json
.omo/run-continuation/ses_eb41eef97ffeAD5Dbq9FexGGvP.json
.omo/run-continuation/ses_eb41eefbbffeqkTRiHkMnSI74N.json
.omo/run-continuation/ses_eb7628ae0ffeNsTKozKfhfAm6j.json
.omo/run-continuation/ses_eb7628b11ffeSWZ69FIUdZrmXX.json
.omo/run-continuation/ses_eb763c44bffeSAoQyNWjxwBcdE.json
.omo/run-continuation/ses_eb763d906ffe5OMZw6aaEZuPvt.json
.omo/run-continuation/ses_eb7650264ffejjrpvTqlxPKIzD.json
.omo/run-continuation/ses_eb76509ccffeCy4TjoNbNO7t2Y.json
.omo/run-continuation/ses_eb7663fb7ffeo6N31kgr1lyGDw.json
.omo/run-continuation/ses_eb7663fd5ffeeLOu40uFtuU5F6.json
.omo/run-continuation/ses_eb7664025ffeuOSIRYcaiu33nx.json
.omo/run-continuation/ses_eb78dd8a0ffeHVf2ssm3HYu5ZZ.json
.omo/run-continuation/ses_eb9c99959ffebAksjpjqFp5Rht.json
.omo/run-continuation/ses_eb9cad6c5ffeAKq5z46kJNwcWb.json
.omo/run-continuation/ses_eb9cc2badffejv5QBMY5hXxC5A.json
.omo/run-continuation/ses_eb9dce517ffeRNoCr1iqPdbcm4.json
.omo/run-continuation/ses_eb9de1a75ffeNYXf5ZrWoXdEkm.json
.omo/run-continuation/ses_eb9df5012ffezBfK57eXOarveL.json
.omo/run-continuation/ses_eb9f07033ffe53VvmBXmp53zjg.json
.omo/run-continuation/ses_eb9f0714bffem1ZCh6GgCvGPEK.json
.omo/run-continuation/ses_eba925db0ffejxX83AC6tQP1f6.json
.omo/run-continuation/ses_eba993a79ffeyNdqO6f4zpSFTM.json
.omo/run-continuation/ses_ebab66f3cffe3Tu1LBaUVIldY9.json
.omo/run-continuation/ses_ebad7faebffe3VEua39M2Un8gB.json
.omo/run-continuation/ses_ebad7fb9dffeoFGFJjc1tevHLl.json
.omo/run-continuation/ses_ebae4cf19ffekF2Rq7n4CoiA8x.json
.omo/run-continuation/ses_ebaff4ff0ffelp1dPRMZA5OOO7.json
.omo/run-continuation/ses_ebcdd47efffea8NEQ28aGCjWrX.json
.omo/run-continuation/ses_ebcdd60e4ffedDuWyjn2aMn7IF.json
.omo/run-continuation/ses_ebcdea066ffeX0zjI9OQ9ghA73.json
.omo/run-continuation/ses_ebcdeb8beffex0Ad3jzuGt7HaN.json
.omo/run-continuation/ses_ebcdff4b5ffeuUXp5pnk6N90Am.json
.omo/run-continuation/ses_ebce00570ffeh2fHZnAn1YG2B6.json
.omo/run-continuation/ses_ebce14778fferlszMGxqqXTVRp.json
.omo/run-continuation/ses_ebce14c25ffe4NlWt5uHuPZAEb.json
.omo/run-continuation/ses_ebcf35379ffekYBbsLc6LSa0EZ.json
.omo/run-continuation/ses_ebd3909a5ffe44MIuf0ABa0W6g.json
.omo/run-continuation/ses_ebee18b18ffeY8sABXikZqQjM9.json
.omo/run-continuation/ses_ebee2c2deffeFbUJG4Px0y4nu3.json
.omo/run-continuation/ses_ebef1f3abffefz0pZdQgApxL88.json
.omo/run-continuation/ses_ebf17ffd7ffeOfhn8FnNH31FvN.json
.omo/run-continuation/ses_ec0271709ffez7oyVxqgg76QYz.json
.omo/run-continuation/ses_ec027a04affeBmzRPhNoAqyzR2.json
.omo/run-continuation/ses_ec028a5abffefd58L1lyikjdrO.json
.omo/run-continuation/ses_ec0293b1cffeA9tAs0Pw8HybSK.json
.omo/run-continuation/ses_ec04ee8b8ffe9eeoBVdagGkfgr.json
.omo/run-continuation/ses_ec04ee8dfffeZxuaEHjb1Bqzf6.json
.omo/run-continuation/ses_ec16287b7ffeT2FAvWsxh4OZtQ.json
.omo/run-continuation/ses_ec163e61fffec6Bh9uqWFnnDSN.json
.omo/run-continuation/ses_ec17d88acffecuwVDc6Lqt5iki.json
.omo/run-continuation/ses_ec3c1d10affehR508buLkMVmlx.json
.omo/run-continuation/ses_ec3c31d94ffeJ70c3NJpDGo26x.json
.omo/run-continuation/ses_ec3d3bc19ffeUW5EC7vt1fDnDF.json
.omo/run-continuation/ses_ec3d3c0e4ffew3mVtzBHJyA7Er.json
.omo/run-continuation/ses_ec54debf9ffeFpsW9tOBboGU9U.json
.omo/run-continuation/ses_ec598eea1ffekzWYZ7HR2tWBIK.json
.omo/run-continuation/ses_ec857db92ffenGmpWQh4noLr5S.json
.omo/run-continuation/ses_ec859cf36ffejmPwVfctcf2BJS.json
.omo/run-continuation/ses_ec87af11cffeVyvG6ZMSJEL3U0.json
.omo/run-continuation/ses_ecec6b917ffevh0oJEidUuq7g7.json
.omo/run-continuation/ses_ecec81206ffevKc9PCriRbbCxP.json
.omo/run-continuation/ses_eced8c651ffecICOjLRQPcdk9j.json
.omo/run-continuation/ses_ecfdf6992fferVkVw5CPpNMag7.json
.omo/run-continuation/ses_ecfe0af4affeCQ31GZduI1hFG3.json
.omo/run-continuation/ses_ecfe1f4b6ffeGUxZTRY2eh56vM.json
.omo/run-continuation/ses_ecfed44b8ffea0EW3l1zXFC54N.json
.omo/run-continuation/ses_ecfed44d3ffekcAk9G0GT6Llqy.json
.omo/run-continuation/ses_ecfed4535ffe0aPilVTisvKOGT.json
.omo/run-continuation/ses_ed22c010fffeu8XMeax9E5NQic.json
.omo/run-continuation/ses_ed22d53abffe528N4lpcMDL8q7.json
.omo/run-continuation/ses_ed235eeaaffecEAk42wykOg6vJ.json
.omo/run-continuation/ses_ed25e4e9fffe6c3dB13kKOt1I7.json
.omo/run-continuation/ses_ed2a9b509ffezHkTGE8EDnssyY.json
.omo/ulw-execute/ledger.jsonl
.playwright-mcp/console-2026-10-12T01-16-03-137Z.log
.playwright-mcp/console-2026-10-12T01-51-54-016Z.log
.playwright-mcp/console-2026-10-12T01-53-04-070Z.log
.playwright-mcp/console-2026-10-12T11-39-22-005Z.log
.playwright-mcp/console-2026-10-15T08-03-10-941Z.log
.playwright-mcp/console-2026-10-15T13-28-09-249Z.log
.playwright-mcp/console-2026-10-16T04-54-36-153Z.log
.playwright-mcp/console-2026-10-16T15-53-05-910Z.log
.playwright-mcp/page-2026-10-12T01-16-03-486Z.yml
.playwright-mcp/page-2026-10-12T01-51-54-396Z.yml
.playwright-mcp/page-2026-10-12T01-53-04-124Z.yml
.playwright-mcp/page-2026-10-12T11-39-22-405Z.yml
.playwright-mcp/page-2026-10-15T08-03-11-043Z.yml
.playwright-mcp/page-2026-10-15T13-28-09-829Z.yml
.playwright-mcp/page-2026-10-16T04-54-36-591Z.yml
.playwright-mcp/page-2026-10-16T15-53-06-275Z.yml
backend/examples/room_admin_wire_consumer.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
.cargo/config.toml
.gitattributes
.gitignore
.node-version
.nvmrc
.omo/notepads/openholdem-platform/development-resumed.md
.omo/notepads/openholdem-platform/task19-final-audit.md
.omo/notepads/openholdem-platform/task19-final-gate.md
.omo/notepads/openholdem-platform/task19-poison-fix.md
.omo/notepads/openholdem-platform/task19b-boundaries.md
.omo/notepads/openholdem-platform/task19b-discovery.md
.omo/notepads/openholdem-platform/task19b-live.md
.omo/notepads/openholdem-platform/task19b-mutations.md
.omo/notepads/openholdem-platform/task19b-parent-qa.md
.omo/notepads/openholdem-platform/task19b-runtime.md
.omo/notepads/openholdem-platform/task19c-resumed.md
.omo/notepads/openholdem-platform/task19c44-audit.md
.omo/notepads/openholdem-platform/task19c44-parent-qa.md
.omo/notepads/openholdem-platform/task20a-parent-gate.md
.omo/notepads/openholdem-platform/task20a-pause-resume.md
.omo/notepads/openholdem-platform/task20a-review.md
.omo/notepads/openholdem-platform/task20b1-authority.md
.omo/notepads/openholdem-platform/task20b1-parent-gate.md
.omo/notepads/openholdem-platform/task20b1-review.md
.omo/notepads/openholdem-platform/task20b2-format.md
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md
.omo/notepads/openholdem-platform/task20b2a-recovery.md
.omo/notepads/openholdem-platform/task20b2a-review.md
.omo/notepads/openholdem-platform/task20b2a-surface.md
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md
.omo/notepads/openholdem-platform/task20b2b-production.md
.omo/notepads/openholdem-platform/task20b2b-review.md
.omo/notepads/openholdem-platform/task20c-architecture.md
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md
.omo/notepads/openholdem-platform/task20c0-engine-release.md
.omo/notepads/openholdem-platform/task20c0-parent-gate.md
.omo/notepads/openholdem-platform/task20c0-review.md
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md
.omo/notepads/openholdem-platform/task20c1-actor-departure.md
.omo/notepads/openholdem-platform/task20c1-expiry-race.md
.omo/notepads/openholdem-platform/task20c1-parent-gate.md
.omo/notepads/openholdem-platform/task20c1-parent-progress.md
.omo/notepads/openholdem-platform/task20c1-review.md
.omo/notepads/openholdem-platform/task20c2-final-qa.md
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md
.omo/notepads/openholdem-platform/task20c2-gate-final.md
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md
.omo/notepads/openholdem-platform/task20c2-intentional-close.md
.omo/notepads/openholdem-platform/task20c2-product-landing.md
.omo/notepads/openholdem-platform/task20c2-progress-complete.md
.omo/notepads/openholdem-platform/task20c2-progress-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md
.omo/notepads/openholdem-platform/task20c2-review.md
.omo/notepads/openholdem-platform/task20c3-architecture.md
.omo/notepads/openholdem-platform/task20c3-contract.md
.omo/notepads/openholdem-platform/task20c3-core.md
.omo/notepads/openholdem-platform/task20c3-delivery.md
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md
.omo/notepads/openholdem-platform/task20c3-run3-gate.md
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md
.omo/notepads/openholdem-platform/task20c3-run4-gate.md
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md
.omo/notepads/openholdem-platform/task20c3-run4.md
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md
.omo/notepads/openholdem-platform/task44-resumed.md
.omo/plans/openholdem-platform.md
backend/Cargo.lock
backend/Cargo.toml
backend/examples/export_chip_fixtures.rs
backend/examples/export_protocol.rs
backend/examples/room_admin_consumer.rs
backend/examples/room_close_consumer.rs
backend/examples/room_departure_consumer.rs
backend/examples/room_http_consumer.rs
backend/examples/room_release_consumer.rs
backend/examples/room_settings_actor_consumer.rs
backend/examples/room_settings_service_consumer.rs
backend/examples/room_settlement_failure_consumer.rs
backend/examples/room_settlement_failure_native_consumer.rs
backend/examples/runtime_consumer.rs
backend/examples/support/admin_socket.rs
backend/examples/support/lobby_socket.rs
backend/examples/support/settings_scenario.rs
backend/examples/support/settings_service_scenario.rs
backend/examples/support/socket_transport.rs
backend/migrations/0001_identity_and_results.sql
backend/src/api/auth.rs
backend/src/api/error.rs
backend/src/api/headers.rs
backend/src/api/mod.rs
backend/src/api/room_mutations.rs
backend/src/api/room_mutations/input.rs
backend/src/api/rooms.rs
backend/src/api/session.rs
backend/src/api/stats.rs
backend/src/auth/clock.rs
backend/src/auth/csrf.rs
backend/src/auth/error.rs
backend/src/auth/leases.rs
backend/src/auth/lifecycle_tests.rs
backend/src/auth/limits.rs
backend/src/auth/mod.rs
backend/src/auth/mutations.rs
backend/src/auth/password_worker_tests.rs
backend/src/auth/passwords.rs
backend/src/auth/principal.rs
backend/src/auth/service.rs
backend/src/auth/sessions.rs
backend/src/auth/store.rs
backend/src/auth/store_tests.rs
backend/src/auth/supervisor.rs
backend/src/auth/tokens.rs
backend/src/chip_service.rs
backend/src/config.rs
backend/src/db/connection.rs
backend/src/db/hands.rs
backend/src/db/mod.rs
backend/src/db/persistence.rs
backend/src/db/persistence/transaction.rs
backend/src/db/persistence/writer.rs
backend/src/db/stats.rs
backend/src/engine/bounds.rs
backend/src/engine/cards.rs
backend/src/engine/chips/README.md
backend/src/engine/chips/cache.rs
backend/src/engine/chips/cache_tests.rs
backend/src/engine/chips/change.rs
backend/src/engine/chips/config.rs
backend/src/engine/chips/denominations.rs
backend/src/engine/chips/error.rs
backend/src/engine/chips/inventory.rs
backend/src/engine/chips/lease.rs
backend/src/engine/chips/mod.rs
backend/src/engine/errors.rs
backend/src/engine/ids.rs
backend/src/engine/lifecycle.rs
backend/src/engine/mod.rs
backend/src/engine/money.rs
backend/src/engine/nlhe/betting.rs
backend/src/engine/nlhe/betting/action.rs
backend/src/engine/nlhe/betting/legal.rs
backend/src/engine/nlhe/betting/round.rs
backend/src/engine/nlhe/deal.rs
backend/src/engine/nlhe/deal_tests.rs
backend/src/engine/nlhe/deck.rs
backend/src/engine/nlhe/evaluator.rs
backend/src/engine/nlhe/mod.rs
backend/src/engine/nlhe/pots.rs
backend/src/engine/nlhe/seating.rs
backend/src/engine/nlhe/settlement.rs
backend/src/engine/nlhe/settlement/awards.rs
backend/src/engine/nlhe/state.rs
backend/src/engine/nlhe/state/completion.rs
backend/src/engine/nlhe/state/hand.rs
backend/src/engine/nlhe/view.rs
backend/src/engine/nlhe/view/result.rs
backend/src/engine/nlhe/view/types.rs
backend/src/engine/outcome.rs
backend/src/engine/participants.rs
backend/src/engine/settlement.rs
backend/src/engine/traits.rs
backend/src/engine/types.rs
backend/src/lib.rs
backend/src/main.rs
backend/src/protocol/README.md
backend/src/protocol/adapter.rs
backend/src/protocol/dto.rs
backend/src/protocol/dto/counts.rs
backend/src/protocol/dto/lobby.rs
backend/src/protocol/dto/rest.rs
backend/src/protocol/dto/scalars.rs
backend/src/protocol/dto/settings.rs
backend/src/protocol/dto/views.rs
backend/src/protocol/errors.rs
backend/src/protocol/events.rs
backend/src/protocol/export.rs
backend/src/protocol/export/fixtures.rs
backend/src/protocol/export/fixtures/requests.rs
backend/src/protocol/mod.rs
backend/src/protocol/nlhe.rs
backend/src/protocol/nlhe/values.rs
backend/src/protocol/shape.rs
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure.rs
backend/src/ws/actor_departure_auth_tests.rs
backend/src/ws/actor_departure_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_members.rs
backend/src/ws/actor_settings.rs
backend/src/ws/actor_settings_tests.rs
backend/src/ws/actor_settlement.rs
backend/src/ws/actor_settlement_edges_tests.rs
backend/src/ws/actor_settlement_retry_tests.rs
backend/src/ws/actor_settlement_tests.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_transport.rs
backend/src/ws/admin.rs
backend/src/ws/admission.rs
backend/src/ws/clock.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/connection.rs
backend/src/ws/connection/activity.rs
backend/src/ws/creation.rs
backend/src/ws/delivery.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/src/ws/delivery_tests.rs
backend/src/ws/game.rs
backend/src/ws/handle.rs
backend/src/ws/handler.rs
backend/src/ws/limit_tests.rs
backend/src/ws/limits.rs
backend/src/ws/lobby.rs
backend/src/ws/lobby/tests.rs
backend/src/ws/lobby_live.rs
backend/src/ws/lobby_live/poison_tests.rs
backend/src/ws/lobby_live/producer.rs
backend/src/ws/lobby_live/tests.rs
backend/src/ws/lobby_parts.rs
backend/src/ws/mailbox.rs
backend/src/ws/mailbox_settings.rs
backend/src/ws/mod.rs
backend/src/ws/nlhe.rs
backend/src/ws/nlhe_transport.rs
backend/src/ws/outbound.rs
backend/src/ws/outbound_size_tests.rs
backend/src/ws/outbound_tests.rs
backend/src/ws/ownership.rs
backend/src/ws/prepared_settings.rs
backend/src/ws/presence.rs
backend/src/ws/registry.rs
backend/src/ws/runtime.rs
backend/src/ws/runtime/failure_tests.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/runtime/settings.rs
backend/src/ws/runtime/settings_tests.rs
backend/src/ws/settings.rs
backend/src/ws/settlement_port.rs
backend/src/ws/socket_budget.rs
backend/src/ws/socket_budget_tests.rs
backend/src/ws/transport.rs
backend/tests/action_bounds.rs
backend/tests/auth_api.rs
backend/tests/auth_api/interruption.rs
backend/tests/auth_api/security.rs
backend/tests/auth_limits.rs
backend/tests/auth_passwords.rs
backend/tests/auth_policy.rs
backend/tests/auth_rotation.rs
backend/tests/auth_security.rs
backend/tests/betting_rounds.rs
backend/tests/betting_rounds/boundaries.rs
backend/tests/betting_rounds/edges.rs
backend/tests/betting_rounds/inventory.rs
backend/tests/betting_rounds/properties.rs
backend/tests/betting_support/mod.rs
backend/tests/cards_rng.rs
backend/tests/chip_bounds.rs
backend/tests/chip_cache.rs
backend/tests/chip_change.rs
backend/tests/chip_config.rs
backend/tests/chip_inventory.rs
backend/tests/chip_math.rs
backend/tests/chip_service.rs
backend/tests/completed_results.rs
backend/tests/completed_results/coordinator.rs
backend/tests/completed_results/edges.rs
backend/tests/custom_solver_actor.rs
backend/tests/database_constraints.rs
backend/tests/database_integrity.rs
backend/tests/database_schema.rs
backend/tests/domain_types.rs
backend/tests/engine_contract.rs
backend/tests/foundation.rs
backend/tests/hand_evaluation.rs
backend/tests/hand_lifecycle.rs
backend/tests/hand_lifecycle/failures.rs
backend/tests/hand_lifecycle/fixtures.rs
backend/tests/hand_lifecycle/inventory.rs
backend/tests/lobby_api.rs
backend/tests/lobby_counts.rs
backend/tests/lobby_live.rs
backend/tests/lobby_live/backpressure.rs
backend/tests/lobby_live/fifo.rs
backend/tests/lobby_live/phases.rs
backend/tests/lobby_live/recovery.rs
backend/tests/lobby_live/security.rs
backend/tests/lobby_live/wire.rs
backend/tests/lobby_parts.rs
backend/tests/lobby_parts_edges.rs
backend/tests/lobby_wire.rs
backend/tests/participant_snapshot.rs
backend/tests/pending_outcome.rs
backend/tests/pot_settlement.rs
backend/tests/pot_settlement/edges.rs
backend/tests/pot_settlement/inventory.rs
backend/tests/pot_settlement/properties.rs
backend/tests/pot_settlement/support.rs
backend/tests/projection_seat_ownership.rs
backend/tests/protocol_boundaries.rs
backend/tests/protocol_contract.rs
backend/tests/room_actor.rs
backend/tests/room_admin.rs
backend/tests/room_admission.rs
backend/tests/room_cancellation.rs
backend/tests/room_close.rs
backend/tests/room_departure.rs
backend/tests/room_mutations/policy.rs
backend/tests/room_mutations/scenarios.rs
backend/tests/room_mutations/security.rs
backend/tests/room_release.rs
backend/tests/room_settings.rs
backend/tests/room_settings_service.rs
backend/tests/room_settings_updates.rs
backend/tests/room_settlement_failure.rs
backend/tests/room_settlement_failure_native.rs
backend/tests/runtime/fixture.rs
backend/tests/runtime/settings_authority.rs
backend/tests/runtime/settings_lease.rs
backend/tests/runtime/settings_modes.rs
backend/tests/runtime/settings_worker.rs
backend/tests/runtime_lifetime.rs
backend/tests/runtime_limits.rs
backend/tests/runtime_rooms.rs
backend/tests/seat_positions.rs
backend/tests/settlement_failure_native/controls.rs
backend/tests/settlement_failure_native/flow.rs
backend/tests/settlement_failure_native/mod.rs
backend/tests/settlement_failure_native/outcome.rs
backend/tests/settlement_failure_native/scenarios.rs
backend/tests/settlement_failure_wire/checks.rs
backend/tests/settlement_failure_wire/mod.rs
backend/tests/settlement_failure_wire/observations.rs
backend/tests/settlement_failure_wire/opening.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/settlement_failure_wire/transitions.rs
backend/tests/solver_cancellation.rs
backend/tests/solver_constructor.rs
backend/tests/solver_leases.rs
backend/tests/state_masking.rs
backend/tests/state_masking/edges.rs
backend/tests/state_masking/support.rs
backend/tests/support/actor_boundaries.rs
backend/tests/support/actor_fake.rs
backend/tests/support/actor_fixture.rs
backend/tests/support/actor_mailbox.rs
backend/tests/support/actor_settlement.rs
backend/tests/support/adapter_contract.rs
backend/tests/support/admin_edges.rs
backend/tests/support/auth.rs
backend/tests/support/auth_api.rs
backend/tests/support/auth_recovery.rs
backend/tests/support/award_contract.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_immediate.rs
backend/tests/support/close_progress.rs
backend/tests/support/close_wire.rs
backend/tests/support/completions.rs
backend/tests/support/database.rs
backend/tests/support/departure_edges.rs
backend/tests/support/departure_fixture.rs
backend/tests/support/departure_scenario.rs
backend/tests/support/departure_wire.rs
backend/tests/support/engine.rs
backend/tests/support/http_server.rs
backend/tests/support/lobby_actor.rs
backend/tests/support/lobby_http.rs
backend/tests/support/lobby_parts.rs
backend/tests/support/rejection_contract.rs
backend/tests/support/release_custom.rs
backend/tests/support/release_fixture.rs
backend/tests/support/room_edges.rs
backend/tests/support/room_fixture.rs
backend/tests/support/room_races.rs
backend/tests/support/rooms.rs
backend/tests/support/settings_edges.rs
backend/tests/support/settings_generic.rs
backend/tests/support/settings_mailbox.rs
backend/tests/ws_idle.rs
backend/tests/ws_idle/blocked.rs
backend/tests/ws_idle/capacity.rs
backend/tests/ws_idle/expiry.rs
backend/tests/ws_idle/fatal_storage.rs
backend/tests/ws_idle/probe.rs
backend/tests/ws_idle/rotation.rs
backend/tests/ws_idle/storage_failure.rs
backend/tests/ws_security.rs
backend/tests/ws_security/backpressure.rs
backend/tests/ws_security/handshake.rs
backend/tests/ws_security/hostile.rs
backend/tests/ws_security/interruption.rs
backend/tests/ws_security/ordering.rs
backend/tests/ws_security/raw.rs
backend/tests/ws_security/support.rs
backend/tests/ws_security/wire.rs
biome.json
clippy.toml
e2e/chip-preview.spec.ts
e2e/foundation.spec.ts
e2e/tsconfig.json
frontend/.npmrc
frontend/index.html
frontend/package-lock.json
frontend/package.json
frontend/playwright.config.ts
frontend/src/config.ts
frontend/src/foundation.test.ts
frontend/src/main.tsx
frontend/src/types/generated/.gitattributes
frontend/src/types/generated/biome.json
frontend/src/types/generated/client.schema.json
frontend/src/types/generated/fixtures.json
frontend/src/types/generated/protocol.ts
frontend/src/types/generated/rest-request.schema.json
frontend/src/types/generated/rest-response.schema.json
frontend/src/types/generated/server.schema.json
frontend/src/types/lobby-isolation.test.ts
frontend/src/types/lobby-test-support.ts
frontend/src/types/lobby-wire.test.ts
frontend/src/types/lobby.test.ts
frontend/src/types/lobby.ts
frontend/src/types/protocol-views.test.ts
frontend/src/types/protocol.test.ts
frontend/src/types/protocol.ts
frontend/src/utils/README.md
frontend/src/utils/change.property.test.ts
frontend/src/utils/change.ts
frontend/src/utils/chip-config.test.ts
frontend/src/utils/chip-preview-engine.test.ts
frontend/src/utils/chip-preview-engine.ts
frontend/src/utils/chip-preview-protocol.ts
frontend/src/utils/chip-preview.browser.ts
frontend/src/utils/chip-preview.ts
frontend/src/utils/chip-preview.worker.ts
frontend/src/utils/chips.test.ts
frontend/src/utils/chips.ts
frontend/src/utils/fixtures/biome.json
frontend/src/utils/fixtures/chips.json
frontend/src/utils/money.ts
frontend/tsconfig.json
frontend/vite.config.ts
frontend/vitest.config.ts
rust-toolchain.toml
rustfmt.toml
END UTC=2026-10-28T13:37:51.7897247Z EXIT=0 SECONDS=0.3556992
Frozen approved product/config/locks/foreign files PASS rows=620
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:38:08.7176383Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:08.7986533Z EXIT=0 SECONDS=0.081015
START UTC=2026-10-28T13:38:08.8118886Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks status --short
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 M .omo/plans/openholdem-platform.md
 M backend/src/ws/actor_transport.rs
 M backend/src/ws/codec.rs
 M backend/src/ws/transport.rs
 M backend/tests/settlement_failure_wire/scenario.rs
 M backend/tests/ws_security/hostile.rs
?? .omo/boulder.json
?? .omo/drafts/
?? .omo/notepads/openholdem-platform/decisions.md
?? .omo/notepads/openholdem-platform/disk-cleanup-result.md
?? .omo/notepads/openholdem-platform/disk-priority.md
?? .omo/notepads/openholdem-platform/issues.md
?? .omo/notepads/openholdem-platform/learnings.md
?? .omo/notepads/openholdem-platform/problems.md
?? .omo/notepads/openholdem-platform/recovery-status.md
?? .omo/notepads/openholdem-platform/resume-20261023.md
?? .omo/notepads/openholdem-platform/root-delivery.md
?? .omo/notepads/openholdem-platform/single-checkout-migration.md
?? .omo/notepads/openholdem-platform/single-checkout.md
?? .omo/notepads/openholdem-platform/task-10-learnings.md
?? .omo/notepads/openholdem-platform/task-11-learnings.md
?? .omo/notepads/openholdem-platform/task-12-learnings.md
?? .omo/notepads/openholdem-platform/task-13-learnings.md
?? .omo/notepads/openholdem-platform/task-14-learnings.md
?? .omo/notepads/openholdem-platform/task-15-audit.md
?? .omo/notepads/openholdem-platform/task-15-learnings.md
?? .omo/notepads/openholdem-platform/task-16-audit.md
?? .omo/notepads/openholdem-platform/task-16-learnings.md
?? .omo/notepads/openholdem-platform/task-25-audit.md
?? .omo/notepads/openholdem-platform/task-25-learnings.md
?? .omo/notepads/openholdem-platform/task-3-learnings.md
?? .omo/notepads/openholdem-platform/task-4-learnings.md
?? .omo/notepads/openholdem-platform/task-5-learnings.md
?? .omo/notepads/openholdem-platform/task-6-learnings.md
?? .omo/notepads/openholdem-platform/task-7-learnings.md
?? .omo/notepads/openholdem-platform/task-8-learnings.md
?? .omo/notepads/openholdem-platform/task-9-learnings.md
?? .omo/notepads/openholdem-platform/task17-audit.md
?? .omo/notepads/openholdem-platform/task17-learnings.md
?? .omo/notepads/openholdem-platform/task18-audit.md
?? .omo/notepads/openholdem-platform/task18-learnings.md
?? .omo/notepads/openholdem-platform/task18a-learnings.md
?? .omo/notepads/openholdem-platform/task18ab-parent-verification.md
?? .omo/notepads/openholdem-platform/task18b-learnings.md
?? .omo/notepads/openholdem-platform/task18c-learnings.md
?? .omo/notepads/openholdem-platform/task19-decisions.md
?? .omo/notepads/openholdem-platform/task19a-learnings.md
?? .omo/notepads/openholdem-platform/task19a-parent-verification.md
?? .omo/notepads/openholdem-platform/task19b-learnings.md
?? .omo/notepads/openholdem-platform/task19c-learnings.md
?? .omo/notepads/openholdem-platform/task20-baseline.md
?? .omo/notepads/openholdem-platform/task20-source-handoff.md
?? .omo/notepads/openholdem-platform/task20b-design.md
?? .omo/notepads/openholdem-platform/task20c2-commit-plan.md
?? .omo/notepads/openholdem-platform/task20c2-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20c2-lint-diagnostics.md
?? .omo/notepads/openholdem-platform/task20c2-parent-progress.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-compile.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-inventory.md
?? .omo/notepads/openholdem-platform/task20c3-handoff.md
?? .omo/notepads/openholdem-platform/task20c3-plan.md
?? .omo/notepads/openholdem-platform/task20c3-recovery-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-native-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-wire-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2.md
?? .omo/notepads/openholdem-platform/task20c3-resume3.md
?? .omo/notepads/openholdem-platform/task20c3-run3-fixture-composition.md
?? .omo/notepads/openholdem-platform/task20c3-run4-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20d1-clippy-first.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-second.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-third.log
?? .omo/notepads/openholdem-platform/task20d1-correction-after.log
?? .omo/notepads/openholdem-platform/task20d1-correction-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-correction-before.log
?? .omo/notepads/openholdem-platform/task20d1-correction-build.log
?? .omo/notepads/openholdem-platform/task20d1-correction-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-correction-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-correction-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-correction-test.log
?? .omo/notepads/openholdem-platform/task20d1-correction-verify.ps1
?? .omo/notepads/openholdem-platform/task20d1-expanded-first.log
?? .omo/notepads/openholdem-platform/task20d1-expanded-green.log
?? .omo/notepads/openholdem-platform/task20d1-extraction-green.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-final-backend.log
?? .omo/notepads/openholdem-platform/task20d1-final-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-final-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-final-focused.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-final-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-backend.log
?? .omo/notepads/openholdem-platform/task20d1-gate-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-gate-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-final-recheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-final.log
?? .omo/notepads/openholdem-platform/task20d1-gate-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-gate-focused.log
?? .omo/notepads/openholdem-platform/task20d1-gate-freeze.csv
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-initial.log
?? .omo/notepads/openholdem-platform/task20d1-gate-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-run.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate.md
?? .omo/notepads/openholdem-platform/task20d1-implementation.md
?? .omo/notepads/openholdem-platform/task20d1-initial-green.log
?? .omo/notepads/openholdem-platform/task20d1-initial-inventory.log
?? .omo/notepads/openholdem-platform/task20d1-landing.md
?? .omo/notepads/openholdem-platform/task20d1-measure.ps1
?? .omo/notepads/openholdem-platform/task20d1-parent-qa.md
?? .omo/notepads/openholdem-platform/task20d1-preflight.ps1
?? .omo/notepads/openholdem-platform/task20d1-red.log
?? .omo/notepads/openholdem-platform/task20d1-verification.md
?? .omo/notepads/openholdem-platform/task20d1-verify.ps1
?? .omo/notepads/openholdem-platform/task44-cleanup.md
?? .omo/notepads/openholdem-platform/task44-learnings.md
?? .omo/notepads/openholdem-platform/task44-manual.md
?? .omo/notepads/openholdem-platform/task44-rawredgreen.md
?? .omo/notepads/openholdem-platform/task8-9-root-verification.md
?? .omo/notepads/openholdem-platform/wave1-integration.md
?? .omo/notepads/openholdem-platform/ws-idle-renewal.md
?? .omo/run-continuation/
?? .omo/ulw-execute/
?? .playwright-mcp/
?? backend/examples/room_admin_wire_consumer.rs
?? backend/tests/admin_wire/
?? backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:38:08.9835752Z EXIT=0 SECONDS=0.1716866
START UTC=2026-10-28T13:38:08.9895812Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --stat
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 .omo/plans/openholdem-platform.md                 | 81 +++++++++++++++++------
 backend/src/ws/actor_transport.rs                 |  3 +
 backend/src/ws/codec.rs                           | 52 +++++++++------
 backend/src/ws/transport.rs                       |  2 +
 backend/tests/settlement_failure_wire/scenario.rs | 31 +++++----
 backend/tests/ws_security/hostile.rs              |  2 +-
 6 files changed, 119 insertions(+), 52 deletions(-)
END UTC=2026-10-28T13:38:09.0992587Z EXIT=0 SECONDS=0.1096775
START UTC=2026-10-28T13:38:09.1012605Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -10 --oneline
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
f20557e docs: record approved settlement failure retry delivery
01d4ed1 docs: record settlement failure retry contract and proofs
fa4c3e5 test(rooms): add authenticated settlement failure retry consumer
d5c937d test(rooms): prove failed settlement retry through authenticated sockets
2770eb0 test(rooms): add native settlement failure retry consumer
003c134 test(rooms): prove identical native settlement failure retries
d172337 feat(rooms): retry explicit settlement failures with owned receipts
ca60274 test(rooms): compose close proofs from focused socket helpers
4b7778e test(rooms): extract reusable authenticated socket transport
8f121e3 test(rooms): compose lobby fixtures over shared HTTP transport
END UTC=2026-10-28T13:38:09.1886256Z EXIT=0 SECONDS=0.0873651
START UTC=2026-10-28T13:38:09.1906292Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks add -- backend/src/ws/codec.rs backend/src/ws/transport.rs backend/src/ws/actor_transport.rs backend/tests/settlement_failure_wire/scenario.rs backend/tests/ws_security/hostile.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:09.3093467Z EXIT=0 SECONDS=0.1187175
START UTC=2026-10-28T13:38:09.3111274Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/src/ws/actor_transport.rs
backend/src/ws/codec.rs
backend/src/ws/transport.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/ws_security/hostile.rs
END UTC=2026-10-28T13:38:09.3959063Z EXIT=0 SECONDS=0.0847789
G1 staged exact set PASS (5 paths)
START UTC=2026-10-28T13:38:09.4052461Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:09.4977591Z EXIT=0 SECONDS=0.092513
START UTC=2026-10-28T13:38:09.4997616Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --no-ext-diff --unified=3
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
diff --git a/backend/src/ws/actor_transport.rs b/backend/src/ws/actor_transport.rs
index 45f22c2..dee5433 100644
--- a/backend/src/ws/actor_transport.rs
+++ b/backend/src/ws/actor_transport.rs
@@ -1,5 +1,6 @@
 use super::{
     actor::RoomActor,
+    admin::AdminCommand,
     commands::ActorError,
     game::RoomGame,
     mailbox::ActorHandle,
@@ -126,6 +127,8 @@ impl<Engine: RoomGame> RoomActor<Engine> {
                         Ok(self.revision)
                     }
                     Operation::Start => self.start(&request.session),
+                    Operation::Pause => self.administer(&request.session, AdminCommand::Pause),
+                    Operation::Resume => self.administer(&request.session, AdminCommand::Resume),
                     Operation::Close => self
                         .request_close(&request.session, Some(Arc::downgrade(&request.delivery))),
                     Operation::Action(context, action) => {
diff --git a/backend/src/ws/codec.rs b/backend/src/ws/codec.rs
index 0ab8247..48b04a9 100644
--- a/backend/src/ws/codec.rs
+++ b/backend/src/ws/codec.rs
@@ -49,6 +49,18 @@ pub(super) fn dispatch(
             incarnation_id,
             ..
         } => (command_id, room_id, incarnation_id, Operation::Start),
+        ClientMessage::Pause {
+            command_id,
+            room_id,
+            incarnation_id,
+            ..
+        } => (command_id, room_id, incarnation_id, Operation::Pause),
+        ClientMessage::Resume {
+            command_id,
+            room_id,
+            incarnation_id,
+            ..
+        } => (command_id, room_id, incarnation_id, Operation::Resume),
         ClientMessage::Close {
             command_id,
             room_id,
@@ -89,8 +101,6 @@ pub(super) fn dispatch(
         ClientMessage::SetSitOut { .. }
         | ClientMessage::LeaveRoom { .. }
         | ClientMessage::Rebuy { .. }
-        | ClientMessage::Pause { .. }
-        | ClientMessage::Resume { .. }
         | ClientMessage::UpdateSettings { .. } => return Err(ProtocolError::IllegalAction {}),
     };
     let identity = RoomIdentity {
@@ -98,23 +108,7 @@ pub(super) fn dispatch(
         incarnation_id: incarnation_id.0,
     };
     let member = registry.member(&delivery.session, identity)?;
-    let port = {
-        let owner = member
-            .room
-            .owner
-            .lock()
-            .map_err(|_| ProtocolError::Internal {})?;
-        match &owner.state {
-            super::ownership::OwnerState::Running { transport, .. } => {
-                transport.clone().ok_or(ProtocolError::RoomUnavailable {})?
-            }
-            super::ownership::OwnerState::Lobby(_)
-            | super::ownership::OwnerState::Stopped
-            | super::ownership::OwnerState::IntentionalClosed { .. } => {
-                return Err(ProtocolError::RoomUnavailable {});
-            }
-        }
-    };
+    let port = running_transport(&member)?;
     if !delivery.bind(member) {
         return Err(ProtocolError::Forbidden {});
     }
@@ -127,6 +121,26 @@ pub(super) fn dispatch(
     .map_err(|error| actor_error(&error))
 }

+fn running_transport(
+    member: &super::RoomHandle,
+) -> Result<Arc<dyn super::transport::TransportPort>, ProtocolError> {
+    let owner = member
+        .room
+        .owner
+        .lock()
+        .map_err(|_| ProtocolError::Internal {})?;
+    match &owner.state {
+        super::ownership::OwnerState::Running { transport, .. } => {
+            transport.clone().ok_or(ProtocolError::RoomUnavailable {})
+        }
+        super::ownership::OwnerState::Lobby(_)
+        | super::ownership::OwnerState::Stopped
+        | super::ownership::OwnerState::IntentionalClosed { .. } => {
+            Err(ProtocolError::RoomUnavailable {})
+        }
+    }
+}
+
 pub(super) fn error(delivery: &Delivery, error: ProtocolError) {
     delivery.push(&ServerMessage::Error {
         protocol_version: V1,
diff --git a/backend/src/ws/transport.rs b/backend/src/ws/transport.rs
index 31fedb0..0962b5d 100644
--- a/backend/src/ws/transport.rs
+++ b/backend/src/ws/transport.rs
@@ -55,6 +55,8 @@ pub(super) enum Operation<Action> {
     Subscribe,
     Snapshot,
     Start,
+    Pause,
+    Resume,
     Close,
     Action(ActionContext, Action),
 }
diff --git a/backend/tests/settlement_failure_wire/scenario.rs b/backend/tests/settlement_failure_wire/scenario.rs
index 55b6d1e..33abe36 100644
--- a/backend/tests/settlement_failure_wire/scenario.rs
+++ b/backend/tests/settlement_failure_wire/scenario.rs
@@ -10,7 +10,11 @@ use crate::{
 };
 use openholdem_backend::{
     engine::outcome::PendingOutcome,
-    protocol::{dto::views::RoomSnapshot, errors::ProtocolError, events::ServerMessage},
+    protocol::{
+        dto::views::RoomSnapshot,
+        errors::ProtocolError,
+        events::{CommandStatus, ServerMessage},
+    },
     ws::{commands::ActorError, settlement_port::SettlementRequest},
 };

@@ -124,21 +128,24 @@ impl Flow<'_> {
             CloseTiming::BeforeFailure | CloseTiming::AfterCommit => {}
         }
         checks::denied(self.table, &views).await?;
-        wire::command(
-            self.channels.requester,
-            self.table.member(0)?.identity(),
-            "resume",
-        )
-        .await?;
+        let nonadmin = self
+            .channels
+            .subscribers
+            .get_mut(1)
+            .ok_or("nonadmin socket")?;
+        wire::command(nonadmin, self.table.member(0)?.identity(), "resume").await?;
         require(
             matches!(
-                socket::receive(self.channels.requester).await?,
-                ServerMessage::Error {
-                    error: ProtocolError::IllegalAction {},
+                socket::receive(nonadmin).await?,
+                ServerMessage::CommandResult {
+                    command_id,
+                    revision,
+                    status: CommandStatus::Rejected { error: ProtocolError::Forbidden {} },
                     ..
-                }
+                } if command_id.0.to_string() == "00000000-0000-0000-0000-000000000002"
+                    && revision == views.first().ok_or("failed view")?.revision
             ),
-            "wire Resume remains codec-rejected; only native control is exercised",
+            "nonadmin wire Resume Forbidden with exact commandId and unchanged failed revision",
         )?;
         checks::unchanged(self.table, &views).await?;
         Ok(Frozen { outcome, views })
diff --git a/backend/tests/ws_security/hostile.rs b/backend/tests/ws_security/hostile.rs
index e890897..fc1c387 100644
--- a/backend/tests/ws_security/hostile.rs
+++ b/backend/tests/ws_security/hostile.rs
@@ -104,7 +104,7 @@ async fn malformed_identity_foreign_room_and_future_controls_are_typed_rejection
     assert!(matches!(
         support::receive(&mut socket).await?,
         ServerMessage::Error {
-            error: ProtocolError::IllegalAction {},
+            error: ProtocolError::Forbidden {},
             ..
         }
     ));
END UTC=2026-10-28T13:38:09.6558728Z EXIT=0 SECONDS=0.1561112
G1 full staged diff emitted; whitespace and added-line credential scan PASS; await separate inspected commit invocation
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:38:19.6374736Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/src/ws/actor_transport.rs
backend/src/ws/codec.rs
backend/src/ws/transport.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/ws_security/hostile.rs
END UTC=2026-10-28T13:38:19.7313704Z EXIT=0 SECONDS=0.0938968
G1 staged precommit exact set PASS (5 paths)
START UTC=2026-10-28T13:38:19.7485325Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:19.8292474Z EXIT=0 SECONDS=0.0807149
START UTC=2026-10-28T13:38:19.8302490Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks -c trailer.ifexists=addIfDifferent commit -m feat(ws): enable authenticated pause and resume controls --trailer Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
[master 4d57bf7] feat(ws): enable authenticated pause and resume controls
 5 files changed, 58 insertions(+), 32 deletions(-)
END UTC=2026-10-28T13:38:20.4431924Z EXIT=0 SECONDS=0.6129434
START UTC=2026-10-28T13:38:20.4451950Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
4d57bf77346331ed60e72d3e912859b268e52a8d
END UTC=2026-10-28T13:38:20.5221500Z EXIT=0 SECONDS=0.076955
START UTC=2026-10-28T13:38:20.5241191Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff-tree --no-commit-id --name-only -r HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/src/ws/actor_transport.rs
backend/src/ws/codec.rs
backend/src/ws/transport.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/ws_security/hostile.rs
END UTC=2026-10-28T13:38:20.6196454Z EXIT=0 SECONDS=0.0955263
G1 committed exact set PASS (5 paths)
START UTC=2026-10-28T13:38:20.6266514Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:20.7062289Z EXIT=0 SECONDS=0.0795775
START UTC=2026-10-28T13:38:20.7092675Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -1 --format=%an <%ae>|%cn <%ce>%n%B
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
Atlas <atlas@local.invalid>|Atlas <atlas@local.invalid>
feat(ws): enable authenticated pause and resume controls

Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>

END UTC=2026-10-28T13:38:20.8013349Z EXIT=0 SECONDS=0.0920674
START UTC=2026-10-28T13:38:20.8108721Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD^{tree}
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
d4c002abf39dd19892d534332bfb6d0902a9a828
END UTC=2026-10-28T13:38:20.8909080Z EXIT=0 SECONDS=0.0800359
START UTC=2026-10-28T13:38:20.8929099Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks archive --format=zip --output=C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-1.zip HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:38:21.2190439Z EXIT=0 SECONDS=0.326134
START UTC=2026-10-28T13:38:21.8551880Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-tree -r --name-only HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
.cargo/config.toml
.gitattributes
.gitignore
.node-version
.nvmrc
.omo/notepads/openholdem-platform/development-resumed.md
.omo/notepads/openholdem-platform/task19-final-audit.md
.omo/notepads/openholdem-platform/task19-final-gate.md
.omo/notepads/openholdem-platform/task19-poison-fix.md
.omo/notepads/openholdem-platform/task19b-boundaries.md
.omo/notepads/openholdem-platform/task19b-discovery.md
.omo/notepads/openholdem-platform/task19b-live.md
.omo/notepads/openholdem-platform/task19b-mutations.md
.omo/notepads/openholdem-platform/task19b-parent-qa.md
.omo/notepads/openholdem-platform/task19b-runtime.md
.omo/notepads/openholdem-platform/task19c-resumed.md
.omo/notepads/openholdem-platform/task19c44-audit.md
.omo/notepads/openholdem-platform/task19c44-parent-qa.md
.omo/notepads/openholdem-platform/task20a-parent-gate.md
.omo/notepads/openholdem-platform/task20a-pause-resume.md
.omo/notepads/openholdem-platform/task20a-review.md
.omo/notepads/openholdem-platform/task20b1-authority.md
.omo/notepads/openholdem-platform/task20b1-parent-gate.md
.omo/notepads/openholdem-platform/task20b1-review.md
.omo/notepads/openholdem-platform/task20b2-format.md
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md
.omo/notepads/openholdem-platform/task20b2a-recovery.md
.omo/notepads/openholdem-platform/task20b2a-review.md
.omo/notepads/openholdem-platform/task20b2a-surface.md
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md
.omo/notepads/openholdem-platform/task20b2b-production.md
.omo/notepads/openholdem-platform/task20b2b-review.md
.omo/notepads/openholdem-platform/task20c-architecture.md
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md
.omo/notepads/openholdem-platform/task20c0-engine-release.md
.omo/notepads/openholdem-platform/task20c0-parent-gate.md
.omo/notepads/openholdem-platform/task20c0-review.md
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md
.omo/notepads/openholdem-platform/task20c1-actor-departure.md
.omo/notepads/openholdem-platform/task20c1-expiry-race.md
.omo/notepads/openholdem-platform/task20c1-parent-gate.md
.omo/notepads/openholdem-platform/task20c1-parent-progress.md
.omo/notepads/openholdem-platform/task20c1-review.md
.omo/notepads/openholdem-platform/task20c2-final-qa.md
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md
.omo/notepads/openholdem-platform/task20c2-gate-final.md
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md
.omo/notepads/openholdem-platform/task20c2-intentional-close.md
.omo/notepads/openholdem-platform/task20c2-product-landing.md
.omo/notepads/openholdem-platform/task20c2-progress-complete.md
.omo/notepads/openholdem-platform/task20c2-progress-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md
.omo/notepads/openholdem-platform/task20c2-review.md
.omo/notepads/openholdem-platform/task20c3-architecture.md
.omo/notepads/openholdem-platform/task20c3-contract.md
.omo/notepads/openholdem-platform/task20c3-core.md
.omo/notepads/openholdem-platform/task20c3-delivery.md
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md
.omo/notepads/openholdem-platform/task20c3-run3-gate.md
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md
.omo/notepads/openholdem-platform/task20c3-run4-gate.md
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md
.omo/notepads/openholdem-platform/task20c3-run4.md
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md
.omo/notepads/openholdem-platform/task44-resumed.md
.omo/plans/openholdem-platform.md
backend/Cargo.lock
backend/Cargo.toml
backend/examples/export_chip_fixtures.rs
backend/examples/export_protocol.rs
backend/examples/room_admin_consumer.rs
backend/examples/room_close_consumer.rs
backend/examples/room_departure_consumer.rs
backend/examples/room_http_consumer.rs
backend/examples/room_release_consumer.rs
backend/examples/room_settings_actor_consumer.rs
backend/examples/room_settings_service_consumer.rs
backend/examples/room_settlement_failure_consumer.rs
backend/examples/room_settlement_failure_native_consumer.rs
backend/examples/runtime_consumer.rs
backend/examples/support/admin_socket.rs
backend/examples/support/lobby_socket.rs
backend/examples/support/settings_scenario.rs
backend/examples/support/settings_service_scenario.rs
backend/examples/support/socket_transport.rs
backend/migrations/0001_identity_and_results.sql
backend/src/api/auth.rs
backend/src/api/error.rs
backend/src/api/headers.rs
backend/src/api/mod.rs
backend/src/api/room_mutations.rs
backend/src/api/room_mutations/input.rs
backend/src/api/rooms.rs
backend/src/api/session.rs
backend/src/api/stats.rs
backend/src/auth/clock.rs
backend/src/auth/csrf.rs
backend/src/auth/error.rs
backend/src/auth/leases.rs
backend/src/auth/lifecycle_tests.rs
backend/src/auth/limits.rs
backend/src/auth/mod.rs
backend/src/auth/mutations.rs
backend/src/auth/password_worker_tests.rs
backend/src/auth/passwords.rs
backend/src/auth/principal.rs
backend/src/auth/service.rs
backend/src/auth/sessions.rs
backend/src/auth/store.rs
backend/src/auth/store_tests.rs
backend/src/auth/supervisor.rs
backend/src/auth/tokens.rs
backend/src/chip_service.rs
backend/src/config.rs
backend/src/db/connection.rs
backend/src/db/hands.rs
backend/src/db/mod.rs
backend/src/db/persistence.rs
backend/src/db/persistence/transaction.rs
backend/src/db/persistence/writer.rs
backend/src/db/stats.rs
backend/src/engine/bounds.rs
backend/src/engine/cards.rs
backend/src/engine/chips/README.md
backend/src/engine/chips/cache.rs
backend/src/engine/chips/cache_tests.rs
backend/src/engine/chips/change.rs
backend/src/engine/chips/config.rs
backend/src/engine/chips/denominations.rs
backend/src/engine/chips/error.rs
backend/src/engine/chips/inventory.rs
backend/src/engine/chips/lease.rs
backend/src/engine/chips/mod.rs
backend/src/engine/errors.rs
backend/src/engine/ids.rs
backend/src/engine/lifecycle.rs
backend/src/engine/mod.rs
backend/src/engine/money.rs
backend/src/engine/nlhe/betting.rs
backend/src/engine/nlhe/betting/action.rs
backend/src/engine/nlhe/betting/legal.rs
backend/src/engine/nlhe/betting/round.rs
backend/src/engine/nlhe/deal.rs
backend/src/engine/nlhe/deal_tests.rs
backend/src/engine/nlhe/deck.rs
backend/src/engine/nlhe/evaluator.rs
backend/src/engine/nlhe/mod.rs
backend/src/engine/nlhe/pots.rs
backend/src/engine/nlhe/seating.rs
backend/src/engine/nlhe/settlement.rs
backend/src/engine/nlhe/settlement/awards.rs
backend/src/engine/nlhe/state.rs
backend/src/engine/nlhe/state/completion.rs
backend/src/engine/nlhe/state/hand.rs
backend/src/engine/nlhe/view.rs
backend/src/engine/nlhe/view/result.rs
backend/src/engine/nlhe/view/types.rs
backend/src/engine/outcome.rs
backend/src/engine/participants.rs
backend/src/engine/settlement.rs
backend/src/engine/traits.rs
backend/src/engine/types.rs
backend/src/lib.rs
backend/src/main.rs
backend/src/protocol/README.md
backend/src/protocol/adapter.rs
backend/src/protocol/dto.rs
backend/src/protocol/dto/counts.rs
backend/src/protocol/dto/lobby.rs
backend/src/protocol/dto/rest.rs
backend/src/protocol/dto/scalars.rs
backend/src/protocol/dto/settings.rs
backend/src/protocol/dto/views.rs
backend/src/protocol/errors.rs
backend/src/protocol/events.rs
backend/src/protocol/export.rs
backend/src/protocol/export/fixtures.rs
backend/src/protocol/export/fixtures/requests.rs
backend/src/protocol/mod.rs
backend/src/protocol/nlhe.rs
backend/src/protocol/nlhe/values.rs
backend/src/protocol/shape.rs
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure.rs
backend/src/ws/actor_departure_auth_tests.rs
backend/src/ws/actor_departure_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_members.rs
backend/src/ws/actor_settings.rs
backend/src/ws/actor_settings_tests.rs
backend/src/ws/actor_settlement.rs
backend/src/ws/actor_settlement_edges_tests.rs
backend/src/ws/actor_settlement_retry_tests.rs
backend/src/ws/actor_settlement_tests.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_transport.rs
backend/src/ws/admin.rs
backend/src/ws/admission.rs
backend/src/ws/clock.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/connection.rs
backend/src/ws/connection/activity.rs
backend/src/ws/creation.rs
backend/src/ws/delivery.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/src/ws/delivery_tests.rs
backend/src/ws/game.rs
backend/src/ws/handle.rs
backend/src/ws/handler.rs
backend/src/ws/limit_tests.rs
backend/src/ws/limits.rs
backend/src/ws/lobby.rs
backend/src/ws/lobby/tests.rs
backend/src/ws/lobby_live.rs
backend/src/ws/lobby_live/poison_tests.rs
backend/src/ws/lobby_live/producer.rs
backend/src/ws/lobby_live/tests.rs
backend/src/ws/lobby_parts.rs
backend/src/ws/mailbox.rs
backend/src/ws/mailbox_settings.rs
backend/src/ws/mod.rs
backend/src/ws/nlhe.rs
backend/src/ws/nlhe_transport.rs
backend/src/ws/outbound.rs
backend/src/ws/outbound_size_tests.rs
backend/src/ws/outbound_tests.rs
backend/src/ws/ownership.rs
backend/src/ws/prepared_settings.rs
backend/src/ws/presence.rs
backend/src/ws/registry.rs
backend/src/ws/runtime.rs
backend/src/ws/runtime/failure_tests.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/runtime/settings.rs
backend/src/ws/runtime/settings_tests.rs
backend/src/ws/settings.rs
backend/src/ws/settlement_port.rs
backend/src/ws/socket_budget.rs
backend/src/ws/socket_budget_tests.rs
backend/src/ws/transport.rs
backend/tests/action_bounds.rs
backend/tests/auth_api.rs
backend/tests/auth_api/interruption.rs
backend/tests/auth_api/security.rs
backend/tests/auth_limits.rs
backend/tests/auth_passwords.rs
backend/tests/auth_policy.rs
backend/tests/auth_rotation.rs
backend/tests/auth_security.rs
backend/tests/betting_rounds.rs
backend/tests/betting_rounds/boundaries.rs
backend/tests/betting_rounds/edges.rs
backend/tests/betting_rounds/inventory.rs
backend/tests/betting_rounds/properties.rs
backend/tests/betting_support/mod.rs
backend/tests/cards_rng.rs
backend/tests/chip_bounds.rs
backend/tests/chip_cache.rs
backend/tests/chip_change.rs
backend/tests/chip_config.rs
backend/tests/chip_inventory.rs
backend/tests/chip_math.rs
backend/tests/chip_service.rs
backend/tests/completed_results.rs
backend/tests/completed_results/coordinator.rs
backend/tests/completed_results/edges.rs
backend/tests/custom_solver_actor.rs
backend/tests/database_constraints.rs
backend/tests/database_integrity.rs
backend/tests/database_schema.rs
backend/tests/domain_types.rs
backend/tests/engine_contract.rs
backend/tests/foundation.rs
backend/tests/hand_evaluation.rs
backend/tests/hand_lifecycle.rs
backend/tests/hand_lifecycle/failures.rs
backend/tests/hand_lifecycle/fixtures.rs
backend/tests/hand_lifecycle/inventory.rs
backend/tests/lobby_api.rs
backend/tests/lobby_counts.rs
backend/tests/lobby_live.rs
backend/tests/lobby_live/backpressure.rs
backend/tests/lobby_live/fifo.rs
backend/tests/lobby_live/phases.rs
backend/tests/lobby_live/recovery.rs
backend/tests/lobby_live/security.rs
backend/tests/lobby_live/wire.rs
backend/tests/lobby_parts.rs
backend/tests/lobby_parts_edges.rs
backend/tests/lobby_wire.rs
backend/tests/participant_snapshot.rs
backend/tests/pending_outcome.rs
backend/tests/pot_settlement.rs
backend/tests/pot_settlement/edges.rs
backend/tests/pot_settlement/inventory.rs
backend/tests/pot_settlement/properties.rs
backend/tests/pot_settlement/support.rs
backend/tests/projection_seat_ownership.rs
backend/tests/protocol_boundaries.rs
backend/tests/protocol_contract.rs
backend/tests/room_actor.rs
backend/tests/room_admin.rs
backend/tests/room_admission.rs
backend/tests/room_cancellation.rs
backend/tests/room_close.rs
backend/tests/room_departure.rs
backend/tests/room_mutations/policy.rs
backend/tests/room_mutations/scenarios.rs
backend/tests/room_mutations/security.rs
backend/tests/room_release.rs
backend/tests/room_settings.rs
backend/tests/room_settings_service.rs
backend/tests/room_settings_updates.rs
backend/tests/room_settlement_failure.rs
backend/tests/room_settlement_failure_native.rs
backend/tests/runtime/fixture.rs
backend/tests/runtime/settings_authority.rs
backend/tests/runtime/settings_lease.rs
backend/tests/runtime/settings_modes.rs
backend/tests/runtime/settings_worker.rs
backend/tests/runtime_lifetime.rs
backend/tests/runtime_limits.rs
backend/tests/runtime_rooms.rs
backend/tests/seat_positions.rs
backend/tests/settlement_failure_native/controls.rs
backend/tests/settlement_failure_native/flow.rs
backend/tests/settlement_failure_native/mod.rs
backend/tests/settlement_failure_native/outcome.rs
backend/tests/settlement_failure_native/scenarios.rs
backend/tests/settlement_failure_wire/checks.rs
backend/tests/settlement_failure_wire/mod.rs
backend/tests/settlement_failure_wire/observations.rs
backend/tests/settlement_failure_wire/opening.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/settlement_failure_wire/transitions.rs
backend/tests/solver_cancellation.rs
backend/tests/solver_constructor.rs
backend/tests/solver_leases.rs
backend/tests/state_masking.rs
backend/tests/state_masking/edges.rs
backend/tests/state_masking/support.rs
backend/tests/support/actor_boundaries.rs
backend/tests/support/actor_fake.rs
backend/tests/support/actor_fixture.rs
backend/tests/support/actor_mailbox.rs
backend/tests/support/actor_settlement.rs
backend/tests/support/adapter_contract.rs
backend/tests/support/admin_edges.rs
backend/tests/support/auth.rs
backend/tests/support/auth_api.rs
backend/tests/support/auth_recovery.rs
backend/tests/support/award_contract.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_immediate.rs
backend/tests/support/close_progress.rs
backend/tests/support/close_wire.rs
backend/tests/support/completions.rs
backend/tests/support/database.rs
backend/tests/support/departure_edges.rs
backend/tests/support/departure_fixture.rs
backend/tests/support/departure_scenario.rs
backend/tests/support/departure_wire.rs
backend/tests/support/engine.rs
backend/tests/support/http_server.rs
backend/tests/support/lobby_actor.rs
backend/tests/support/lobby_http.rs
backend/tests/support/lobby_parts.rs
backend/tests/support/rejection_contract.rs
backend/tests/support/release_custom.rs
backend/tests/support/release_fixture.rs
backend/tests/support/room_edges.rs
backend/tests/support/room_fixture.rs
backend/tests/support/room_races.rs
backend/tests/support/rooms.rs
backend/tests/support/settings_edges.rs
backend/tests/support/settings_generic.rs
backend/tests/support/settings_mailbox.rs
backend/tests/ws_idle.rs
backend/tests/ws_idle/blocked.rs
backend/tests/ws_idle/capacity.rs
backend/tests/ws_idle/expiry.rs
backend/tests/ws_idle/fatal_storage.rs
backend/tests/ws_idle/probe.rs
backend/tests/ws_idle/rotation.rs
backend/tests/ws_idle/storage_failure.rs
backend/tests/ws_security.rs
backend/tests/ws_security/backpressure.rs
backend/tests/ws_security/handshake.rs
backend/tests/ws_security/hostile.rs
backend/tests/ws_security/interruption.rs
backend/tests/ws_security/ordering.rs
backend/tests/ws_security/raw.rs
backend/tests/ws_security/support.rs
backend/tests/ws_security/wire.rs
biome.json
clippy.toml
e2e/chip-preview.spec.ts
e2e/foundation.spec.ts
e2e/tsconfig.json
frontend/.npmrc
frontend/index.html
frontend/package-lock.json
frontend/package.json
frontend/playwright.config.ts
frontend/src/config.ts
frontend/src/foundation.test.ts
frontend/src/main.tsx
frontend/src/types/generated/.gitattributes
frontend/src/types/generated/biome.json
frontend/src/types/generated/client.schema.json
frontend/src/types/generated/fixtures.json
frontend/src/types/generated/protocol.ts
frontend/src/types/generated/rest-request.schema.json
frontend/src/types/generated/rest-response.schema.json
frontend/src/types/generated/server.schema.json
frontend/src/types/lobby-isolation.test.ts
frontend/src/types/lobby-test-support.ts
frontend/src/types/lobby-wire.test.ts
frontend/src/types/lobby.test.ts
frontend/src/types/lobby.ts
frontend/src/types/protocol-views.test.ts
frontend/src/types/protocol.test.ts
frontend/src/types/protocol.ts
frontend/src/utils/README.md
frontend/src/utils/change.property.test.ts
frontend/src/utils/change.ts
frontend/src/utils/chip-config.test.ts
frontend/src/utils/chip-preview-engine.test.ts
frontend/src/utils/chip-preview-engine.ts
frontend/src/utils/chip-preview-protocol.ts
frontend/src/utils/chip-preview.browser.ts
frontend/src/utils/chip-preview.ts
frontend/src/utils/chip-preview.worker.ts
frontend/src/utils/chips.test.ts
frontend/src/utils/chips.ts
frontend/src/utils/fixtures/biome.json
frontend/src/utils/fixtures/chips.json
frontend/src/utils/money.ts
frontend/tsconfig.json
frontend/vite.config.ts
frontend/vitest.config.ts
rust-toolchain.toml
rustfmt.toml
END UTC=2026-10-28T13:38:22.1235839Z EXIT=0 SECONDS=0.2683959
G1 archive HEAD inventory exact set PASS (464 paths)
.cargo/config.toml|18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF
.gitattributes|D60F352D0DB1404C70AFB4BB8B2CA3FD1C610572AA40720E8A0B7BAA7885418C
.gitignore|0F9C016490CF73671AE56BFFDB01FEA63C63C6B1C5505A882C392DB9244B3DA2
.node-version|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.nvmrc|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.omo/notepads/openholdem-platform/development-resumed.md|26819B9D8B9E65210011ECAF3E6E6351C1AF24D9B104E871996E60ACCFC8684D
.omo/notepads/openholdem-platform/task19b-boundaries.md|037AC4CDEA29EEAFFAA2E42BA572979958C671617204248595EF1CEEE2933D80
.omo/notepads/openholdem-platform/task19b-discovery.md|93C32E9D6C3697B1417CF5F6B5FA0F015870A06079AC060E94F56FDAC3622171
.omo/notepads/openholdem-platform/task19b-live.md|B43F7BBC68464605C285FF55533F7C191A4DC0167AF835A57E4D7699540520E8
.omo/notepads/openholdem-platform/task19b-mutations.md|66E315402983B69006A68EE68A76558C859B3E48F1D7CE25DB30E90DC5D717CB
.omo/notepads/openholdem-platform/task19b-parent-qa.md|A3AFFD662C14A4E06E6D769A6CB49BE8BC08EED448A732BBDD2EC5DFE5B0A88C
.omo/notepads/openholdem-platform/task19b-runtime.md|5DA3197637B5CB06F94D473031187BFDEDC0334E83C333B0FC8DCA66CDA6B321
.omo/notepads/openholdem-platform/task19c44-audit.md|1EFFD2A83E080060607EA3D3A13066D4AE04E730396A305E793C428B4ACEC764
.omo/notepads/openholdem-platform/task19c44-parent-qa.md|0A07809E7BEE6A4CDDFF1439877062FDFF4EFEF7BA3AA0A1A97C3C9AE067FBB7
.omo/notepads/openholdem-platform/task19c-resumed.md|E42D621EF24E6517892FF3C48D76DEA2847334E59909FC91E6FBF74EC7330433
.omo/notepads/openholdem-platform/task19-final-audit.md|1AA779D1E5280D5A46AC1FDC70C20F75F8DFB6A6FBD7768197CE744812EE5414
.omo/notepads/openholdem-platform/task19-final-gate.md|E76C498EAF8C8F8002DCB4E4FADCF84A3E5DB61B7227DE099737865AD3C2CF7A
.omo/notepads/openholdem-platform/task19-poison-fix.md|8E711BCB013B8304AC18B6999DD5D5D2C277362B4A05823B3816CA123E014830
.omo/notepads/openholdem-platform/task20a-parent-gate.md|8B6D92788633DBEC6DB12F960AE0E84B4EAAF063B7693ED04DBE1773D5142527
.omo/notepads/openholdem-platform/task20a-pause-resume.md|3F61125314052BBB614E3DA89E8D5836BE1502F7CAE2ED7F72BFB1747BA15DED
.omo/notepads/openholdem-platform/task20a-review.md|472E1A0D7CC72FB6F87AD34C20C919562DF6EE7681EA5C70E96D679C492DCFD6
.omo/notepads/openholdem-platform/task20b1-authority.md|73CD133D8740A9D596A57AF665878ABEA6574F1B649F8A5E799257956E97AAE4
.omo/notepads/openholdem-platform/task20b1-parent-gate.md|A3A546A3F08CF7800616B86E36AD2925D05DD0A56654F13384723913708B8C04
.omo/notepads/openholdem-platform/task20b1-review.md|4FA1C40D705851829E9F82DA0C7C1361425BA77EBF5162FC4249EDF4E1AC71BC
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md|04770C8FE9D1BBB0F9499773771AEBD6ADED79B284201CD2C231656409B62F09
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md|1CBBA8E5D790B828D1E6F257097F85B92B270035E5D4C69A8142691EFD8DD172
.omo/notepads/openholdem-platform/task20b2a-recovery.md|13C12689CB5189B040A1C5AD90BD701DF926DACBF93A2829D2E153830B78B52B
.omo/notepads/openholdem-platform/task20b2a-review.md|205BDB63EDA1DC624CC426AF4EC63D7D889F9B05BE4EE9FC417AA90F2CD0C5DF
.omo/notepads/openholdem-platform/task20b2a-surface.md|194AF4DCAC2FB8D0028A0BFABB8544E6EE55A23ED44D104186398625BBABAD05
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md|469580A951681D751D5B7BA27F508266C30F7BC2091A196CD8E9B443C6B891B4
.omo/notepads/openholdem-platform/task20b2b-production.md|5FC8ED67F8F94ABE4695A2962900611B0C832AEF22B2B744BC8258AEAC369217
.omo/notepads/openholdem-platform/task20b2b-review.md|A65B52EAFCF6B409501BE422B615904E6398906B1E54F634350088FC8E9E19DB
.omo/notepads/openholdem-platform/task20b2-format.md|56866B0CDCE99140405FC412E69DD1FFF28DF4924E2875C62DA50BF71BC43E6C
.omo/notepads/openholdem-platform/task20c0-engine-release.md|DBE89B274B9C65BBEB28D8305B6A257ED77B68D24E1AD4E2615A05BE2DABFB25
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md|BC7DC3E99A731D7B2551297481A78A84A65E14A030045F788B18716456A6354D
.omo/notepads/openholdem-platform/task20c0-parent-gate.md|BC76B29D5B7A7996313B2B6EB1D7A52B16B9D645B70B29E2D8F820C87574BF94
.omo/notepads/openholdem-platform/task20c0-review.md|2FF25058F472C70FECBE5E5D762012F0DE2C4720E474FE1C4DAAEF9FA037E4AE
.omo/notepads/openholdem-platform/task20c1-actor-departure.md|847827C6D1288F30E04DAF1676D00A45D46D8BE237EADF0A6CFBDD219A464CD5
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md|3793E706B5F44919C4DDDA7FC754FF5E503528DCB6A0D82303B7FD7CC523CD56
.omo/notepads/openholdem-platform/task20c1-expiry-race.md|EE02D6BB585813455B71C4ED3DB1C1458432211D0DC2E8EDC8DF3506D98FB408
.omo/notepads/openholdem-platform/task20c1-parent-gate.md|D963CF55FF02AD17D4DF0A8AB2F20934F1A59BCDBB5D69BF674356814B0536C2
.omo/notepads/openholdem-platform/task20c1-parent-progress.md|D415DE9579FAF24ECDFA2ADC8D1FB69A23D4F4F92A5ECFE16BC9E755E921BBBE
.omo/notepads/openholdem-platform/task20c1-review.md|B13EA53A302739F13B86EF11A0F4CB0ED0F82DD0E3D937529CBDE5F52C8B53F5
.omo/notepads/openholdem-platform/task20c2-final-qa.md|322B527754F0F2EA33F0FBB07C2277883083A4250257C4692484E3EDD4CB06CC
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md|5FA57204913E10A6041E2D507348F6171F4491E922BF00DD183789B188EEB396
.omo/notepads/openholdem-platform/task20c2-gate-final.md|B0EF4C6B83CD68A23F2556F0D81524732A42851742477595DD62951A544A373B
.omo/notepads/openholdem-platform/task20c2-intentional-close.md|B3FC9A8EB20283DECF6288ED2767BF74AA32DEF466BF3F11678CE33564866576
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md|5968F63BE65F0453529EC393190C80C80BA8233A9FB5B6A0DBD8B73E1CA543E2
.omo/notepads/openholdem-platform/task20c2-product-landing.md|399053E9FC644BD60A87390D7E8DE3054FB57498A84E60A5FFF9C0330A62525F
.omo/notepads/openholdem-platform/task20c2-progress-complete.md|F34055D239176CB2DF70903FA2A3D962D40B6A586CF115E23E3FF5081BF20101
.omo/notepads/openholdem-platform/task20c2-progress-fix.md|23A2C1BD138C2BCA4F7FA58C8AFC1771225847BD545A36C7F2C786E18D60CAAA
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md|A6D829AE069175BCAD1D72843B149AB42E02EC472F7425A6E67A3D068BC18635
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md|0646780B583B29E193F9393078D4A0C19791FC213AE53437FFE7C31AA3FBB066
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md|22D431C24D13CFC9EF7A1D64BDDBDD96675523EFE3C2B1EE75CCF02989A44C45
.omo/notepads/openholdem-platform/task20c2-review.md|29273D708129ABC5A39D4EAF26F84F327906FF97E12EDF922A844861AE77684B
.omo/notepads/openholdem-platform/task20c3-architecture.md|0421061527039512BDB0A80CE55DB22405D83E43C03FF60F32304A1CC57D7A86
.omo/notepads/openholdem-platform/task20c3-contract.md|3122117F5DF87DC053A1EC38F12A83F89F6D90DFBDC1C974DE3133016D3C9507
.omo/notepads/openholdem-platform/task20c3-core.md|0C7367F18295241908E5665222FBD4DE998EA93B199591B116144C40AE18CF37
.omo/notepads/openholdem-platform/task20c3-delivery.md|07399D313D6041A5566AC2E7E423A6DF3A23E9081762B9932B4969C5A7FC7219
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md|5883067081EC43DC5E2F8EC1590E32991ABC00889F6B515C4F1BA50EA60A7A01
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md|38493AB213E275F9D0286C055FCC1E88AC0CE7544ADC24DB8E5AF18C568507E0
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md|FACA791FCE79EEC719E26AE3196A04E6C9E519AF4F769B70ADA0D8071F217FD3
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md|5427CEA9E59D7B6151D46F29DAF69B903B142F912D2DE699100A766F9869BD28
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md|535A8349533FE4FB290B172D3F300FB60EAE9FE1F535489344DA01E3596E271F
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md|9C53D3F07E64B4C35F4F08A2A218970C63DEAC4C698FDE609BCF32F411D15E31
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md|9D869CAA2DEC0B88C8E3A0B8B5430F4A13A62EA59647154B81D18E35E9D9CD9A
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md|DED97E4B3F27C308F914486D2F8EFC95B450329745221658AB1DF7537E4E1586
.omo/notepads/openholdem-platform/task20c3-run3-gate.md|93242720FFE6449FA03A80347510BD970BB98BE9115BA59CDB073D6563C3C59B
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md|EB127926C259A77BDBAAACEC724A9FDE91A2ADDB5CD1BDDD629186E385416705
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md|23D76118D52878DCC2B0237951D12A3083EB3CDC3E9AF74719DD5292F5398E4E
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md|7DBFBAABA528E06374F2FC756245D51B55331C906E5A4218F872CE32CF33706C
.omo/notepads/openholdem-platform/task20c3-run4.md|13992E7C560028D01AA1E258C19B92AE9C4091508F55362D67292E795075EF58
.omo/notepads/openholdem-platform/task20c3-run4-gate.md|E99C5957A200D14A150995D90178E310115A3822F93784B58F73DF8665428EE3
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md|8A0ABC9B28679B53748975C0F75FA85EA9D57C20F77C3B0AC7D552744209B121
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md|C113549E976EC332971F862023FA0F03F7D538AE1BB2BC2BEFD79912BC985833
.omo/notepads/openholdem-platform/task20c-architecture.md|DB7D595F9C697694AA74DAF2437F6BDAA0D5AD0CC7416BF20A76C522DA6EA3BE
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md|7880ACF18DFD702EF4C8676A90CBDC6B0D4EA9901B936FA3144452AFC86796E9
.omo/notepads/openholdem-platform/task44-resumed.md|E994F2F5009212C6581C024E1009599B8A7D11088DB1899D75322FDE411089A6
.omo/plans/openholdem-platform.md|3AFBEF3E382E1471C73586033944396D78C5B892A34F74FDE9941FA10CB3FACB
backend/Cargo.lock|82B4995094CB6A3B3A66341A16381007445637743AE78773A540401962A695ED
backend/Cargo.toml|734DEFDB50CBD0E9D2F5EB332A41F95FF0DA242D57BE6C0BD4330A67A8EFE96F
backend/examples/export_chip_fixtures.rs|107312BA3BFCFC088A13C5170DA268CD9526C905783B669109F90541DE8EAB6F
backend/examples/export_protocol.rs|5A443F027976E738DAEEA746BE5ECB14AC7347B0956D5EF39B3F07BD6E14891B
backend/examples/room_admin_consumer.rs|26AF1DE0C5A1D70BCC911277EF50B9530ED595A0D7AA9DCEF0808C7987D70367
backend/examples/room_close_consumer.rs|907774CE6CDCA221AB423C7A4A881B6B63A73B70E8DE2B0CDE50CBC05B5C91D6
backend/examples/room_departure_consumer.rs|A5F009026390C724BFB8255F0D4E847D62221F78812908E97EC9564B74A5B78D
backend/examples/room_http_consumer.rs|A08C6EA0CB8725E4F402AD7D695855BC6EFC701158BCE975F924035B64B389AC
backend/examples/room_release_consumer.rs|A270B7C21E59C6B5C3FB0665D55D19EC753782151452251CBE4FF5D0B2ECD210
backend/examples/room_settings_actor_consumer.rs|6FB7516CCA79A26FDE0F006AC0CB34FB279C58F866BD1F247181F2BC28BF9039
backend/examples/room_settings_service_consumer.rs|8C89AB9088FF3C02E2CA3BDD259FB2307FED0ED3372EBFFD777063C4FC1A0DA4
backend/examples/room_settlement_failure_consumer.rs|3AF4742A9DA56E24064C319EF37028C3D2A21AE46A5810D8AC0706CA6F139FA9
backend/examples/room_settlement_failure_native_consumer.rs|06A5EF97D8377E38F459DD13FFCE6CCAEA910F33B43C6FCE504911EFA73AD648
backend/examples/runtime_consumer.rs|AB70785A0B577668118499A750255520ED8204D82222334966CDD12BAF8F3797
backend/examples/support/admin_socket.rs|47FB8821DF83E3F82D8858657DB35E8AA1BB4B0E83876C68064AD021FABEF2A9
backend/examples/support/lobby_socket.rs|77612D014876CB420E915C66DC1B6EF6F76191B03B62BFB485DFFB109FCF7DC2
backend/examples/support/settings_scenario.rs|446A4F3F36D41BE2646D532A30F4D586D3335663A982365A5EBF952B8CA4EA75
backend/examples/support/settings_service_scenario.rs|DE7C60C3D732B8F2D8BE34E040D7D21229BDF4DB80F744E455AC4D734867447C
backend/examples/support/socket_transport.rs|F2BA31EEE9C70C1CAF4750F9F341F6D20FFA180E18AB33AEF022737C736CC9F2
backend/migrations/0001_identity_and_results.sql|E4E70F942D7F33EE8B32426C091698F59BF82C74EA4065069CA9EB9D3A5EB27C
backend/src/api/auth.rs|5A7A1E7F8C6078676A830196533AC2AD5B11132565AC5E7EA295328EF9422191
backend/src/api/error.rs|8E7B895DB00856B5B9DF331DE3A7D34768EF8FC948A257D377F60DC9C0148ED5
backend/src/api/headers.rs|28E083CC3C8EEB0685AD324C3113C54156FAF3F9E7B8BEEF9B8726462B1CAE95
backend/src/api/mod.rs|A909B17D1D6066CB8AF6CAE478EC833A9DDC3623137F84C287CF60721C40A9BB
backend/src/api/room_mutations.rs|DFC8A787E7F98DAC3A183A4E9C75DA506D1FBA458A4A5DAEA3F0F9DA7981B2F9
backend/src/api/room_mutations/input.rs|3E0AD577D82D76D3264A19B0DA8CDA297AE12619BA8861AB0CB3C7AD4E4414DE
backend/src/api/rooms.rs|7DB3F5034E0B6D7A8357E15ACB52B3860D083F00AE084DC745DD8A38A698D7EC
backend/src/api/session.rs|80098A6AB36DC62665A2EA5BD5D2494C9D7434850F4BC27AD9371636B6BC03D3
backend/src/api/stats.rs|C4E1E1779B09F7E1BF12895D0875E94934B801161773BAA704932D83BE94C418
backend/src/auth/clock.rs|9A863D091A1531B41EA031E97B04AFD4BF909ECE03BC2E493AF63E6AC83537ED
backend/src/auth/csrf.rs|F4A22D5D20A8ECDD9F5EE8385848F97C4111AF48EB952D793A2E3DBA487B7D0D
backend/src/auth/error.rs|E77E05C99CB06ED493FD31A6838DC55F595FF525C37B38597C5E2C946B9868F5
backend/src/auth/leases.rs|E46E459921683EF3640DFFE047D9FD942BB61126AD5D4A07929FF5006FDE36F6
backend/src/auth/lifecycle_tests.rs|03FF06640BA226CC17B60820A0BC7C9319CE53E7F20819E5370C8CEDCE2F967B
backend/src/auth/limits.rs|EE7B7FD992CA6A3F785431602E03603E9D2899F1ED2F3ABEB4244796CB35B14C
backend/src/auth/mod.rs|DC6F60C158A53F78514011B6CAE7F89688EA465186251D2FDA2F236BEA903486
backend/src/auth/mutations.rs|CE90DFC2569ECCBE068CC112F1F416EACFB4FA3C380DE187BA3C7819100D400F
backend/src/auth/password_worker_tests.rs|4041026119FCB51D8CD12160979FA6174FF1DDD9EB279F752941B23C1693CBBB
backend/src/auth/passwords.rs|32C8261AD554B60D6B9EABCFAD5AD65FAAEAC9E9BB39D1BF259DA57FAB4B194D
backend/src/auth/principal.rs|4D8EA93169545E7462B5534717193B18A0232CA7F7974C3FCB03D714A75B9C8C
backend/src/auth/service.rs|204D2142434DCAC2733DB8D87460AFA0515EFBB2BE2D5CD83A61E349FD01038B
backend/src/auth/sessions.rs|26647BCD83122B64685FF0F51E442452C93FB9244925E40F9C7165E079D491A1
backend/src/auth/store.rs|99AF094F17D9223163B35B44149B440A8E4A4D60852FCABEB2DB7D32D369DBDF
backend/src/auth/store_tests.rs|84CBFC9B3B905C8E162A3D638634BAF915CC1E941BD69ABFF90359870576ED09
backend/src/auth/supervisor.rs|A09D6172AB29EAECAB935D1A90080B77B99ECE352D974FE1F70DA013AFDC76BF
backend/src/auth/tokens.rs|513CEFD42A5D638B22A67B362487D7B45B29E9612403795A3342A7C93F1D8FEB
backend/src/chip_service.rs|C29B50D50405F52E409F0FE1D7981CE5336BC150391998255B03FC042F0A2738
backend/src/config.rs|9CBCB3464A36F1012FFB43AA823B59591DAC5ACC873003EF7712BD9E1D8B7565
backend/src/db/connection.rs|92322069BB28F6BF0CBCD92D8859E2C8ACE6901D90DAEC9B929470140A2C75AA
backend/src/db/hands.rs|BD9F91FADF0A4259A9CE837E850090BCE234E9A0D288C2E578A52F7F4E604F79
backend/src/db/mod.rs|2792447A62E2018004835E3587E8851BCC5FFB77220EC5D33300CA217DF87E21
backend/src/db/persistence.rs|8007C14324517A9D267C0EA0EE9887C148DD9AF3CD785489A8032C88BC9E0478
backend/src/db/persistence/transaction.rs|267382E4962061C29CCAB4C76D990EB68EB78A00CEA8277884F3F3A972C2F3DF
backend/src/db/persistence/writer.rs|3AED787DC9409E60A29C6B029207C10E77E337EB622E27C16893E526CC7D1FB2
backend/src/db/stats.rs|4EBFA55B1396287985852E338DCFC1142395F3B254C8575A9973EED3C5F8D8C8
backend/src/engine/bounds.rs|0DD75CB4DBDCE4C723F937C54809C2C362008C5BA8CBD860DB8B714A1D621490
backend/src/engine/cards.rs|13246CCDC06514450ACE2DCB93B0E97917FCBB06844B5B1344179D101C766C51
backend/src/engine/chips/cache.rs|A51948B12291752020662446D03EF2EAEC74ADBE6BB660BA723664B5B48126E5
backend/src/engine/chips/cache_tests.rs|4106C1C73EC3A43ECA49F346CB65F3ADC7F651D497A1CE6A617D3D34CC0072F8
backend/src/engine/chips/change.rs|1E517450A5E3CEEE853B439CCF12F058DF83D85AE299222539D64E5C62D3844C
backend/src/engine/chips/config.rs|733F33011053BC87E0307E0E0F947BE4A4D6360CE9A37D64AF0AC5BAC9D9BAD2
backend/src/engine/chips/denominations.rs|BA37072D700F0BDDF9F4F36A2B0B26F3880FAD7B1538C1252C454FE3338409F7
backend/src/engine/chips/error.rs|47431E546A21523154FF20D7E3418A34C5DF61FA216553E3A93E9393C90D9853
backend/src/engine/chips/inventory.rs|30D4FD07437CBD814D71A3C536D732239CAABA29AF358335C23B2F8E6A84F5EA
backend/src/engine/chips/lease.rs|AD7FFE6D05A13059EA442DBA80A1FC14C1E66D5FD78267F5F229BCB7B21F20D0
backend/src/engine/chips/mod.rs|DE73DE3D223B4428727748D87CF314600881730D192CA19E7794FE5DCD0C0F4D
backend/src/engine/chips/README.md|F604BF378CF6BD974A36A8645894790A0AA7C21DDF6CC461C495B1562DC09E96
backend/src/engine/errors.rs|C9FC2FF67A7F60D3B47A7C7FFE36BE29B397207AF6E7BAB46D480C1D0394174C
backend/src/engine/ids.rs|908C0A5347158CA822003DFC9C12790DC1AB39E30D8B7B2110645C452B1FFACC
backend/src/engine/lifecycle.rs|37BCC3887E8BEB1D0DAC1C0FA070EC9B9574353B342B933E08BD2A6AB8EF2B14
backend/src/engine/mod.rs|34D7D5B3FC2A4A2B409CCB2E6232E2667D2C5244C05616E5738C111910F32E0E
backend/src/engine/money.rs|A44024C8B4056F10D297F23EA5F2034B3C0EBF59C385F54ABC3991E8F4E25E15
backend/src/engine/nlhe/betting.rs|5B384D1935CC98347FF32A889ABB8DF4EE3E0B9018CE43F2D09C039B5480368C
backend/src/engine/nlhe/betting/action.rs|0FBA2B16933AAAF5C40AA3CB555828301420652ACF97D1A90390D206AF179A18
backend/src/engine/nlhe/betting/legal.rs|43BAC880E3C7B495531AB1E238D0AF36068038533407D0099CF90E00A0FE367C
backend/src/engine/nlhe/betting/round.rs|4479A85972EED47FC4F19C44495B3F7701B6DB38A164AE4C349F08012AF9ECF3
backend/src/engine/nlhe/deal.rs|992B0AB6AF9A55710C58733F7FD923112E3C1002F7E0BFCBCAAFCB2DA34919C8
backend/src/engine/nlhe/deal_tests.rs|175DC5F01748FB3D3AA924166406E5D4D6531E20B1F376D5ACE6728D39C539B4
backend/src/engine/nlhe/deck.rs|DF9A928E9ED17F01A733851895D420AD87E0E3A6CF58D31A51009E1170FF7AA4
backend/src/engine/nlhe/evaluator.rs|4035B1A02368708E639EBD32CF0DF5E44601337F73B49E32A91BE2CDDD046088
backend/src/engine/nlhe/mod.rs|23FF2C7EADA899FE8FA5A95A33F9133640DC173C66E970401542AB7DA08DF1CE
backend/src/engine/nlhe/pots.rs|64F7DA7F536EE316F72BFFFD304372321881ABD70AE719FB4F9585265E286B28
backend/src/engine/nlhe/seating.rs|016CC91FB0554C9E414432675972A69B3554408341B87D7CCC9DBCC063569E91
backend/src/engine/nlhe/settlement.rs|505C07C6F39A64CB6547C632BC176BD2BD84EDC0796732C00167B110C00B09A8
backend/src/engine/nlhe/settlement/awards.rs|0FA6388D7C79E74CB7EAFEC92C2FF2E0777E86DA811658FEA459B85247D27D0A
backend/src/engine/nlhe/state.rs|B4A7039335408D89F092AC9B1654C6AA9B105ACC749779215360FAFC8740B8A2
backend/src/engine/nlhe/state/completion.rs|E20A4C7A09FC9317B2C00ABE5B470FB26DCE1811AB41B3C1889997E2B2A71243
backend/src/engine/nlhe/state/hand.rs|7E049A55E05DAD014BB718953BE7C08CF182D509F85CBA63CAE2E99A2103DA13
backend/src/engine/nlhe/view.rs|C6EAD74258FB9FE11DD5332C1D7EE820570CF2F4A194A2C518A71D136F52D8C6
backend/src/engine/nlhe/view/result.rs|701B7F1CE0B6322CBF880ADB69341E3B7FEA286022BB1EC51976DD54DE5BE1E3
backend/src/engine/nlhe/view/types.rs|240AAB1A9CAB119A3B41F268E57D848F4EDC7A04600737CA367942228F144426
backend/src/engine/outcome.rs|24E6CE66201BFF54197A469DDD43D1FA63CB060CF40211BC2FC22EB5A274846E
backend/src/engine/participants.rs|456DAA5CF774BF55FB1FC619A436A370F82CA707DB672D796E322A2845A7BB94
backend/src/engine/settlement.rs|8CF69B804A9A791F5CF28138D7C15986A850C4627DDB2F3CCAE955CC078FB279
backend/src/engine/traits.rs|0D7A69DE3AE90CEEAE47F3602DC9A0B5B78AA4C764C3D1FAC991ECB1CA289C04
backend/src/engine/types.rs|2F36B7A82B33BAA275132C92B5C0F046355A5DFE12580DB2A909323A92145CFC
backend/src/lib.rs|D1FB1F821AE679CE53DB9F12D2FADEB52EF3CA30866584B1AEB944EF7717B2BA
backend/src/main.rs|57DCDF6A0AC958140DB3122994E7419B20C75F4DCFE4818846E54456DC07111F
backend/src/protocol/adapter.rs|FF9734A5396C61C95032B91F1FD069DF63D48EF7D9705849A3DEB50EDC272E65
backend/src/protocol/dto.rs|18BC0E6D4F455601F77A322989D51B1C3E7D9F988D98005591F895220B54AD61
backend/src/protocol/dto/counts.rs|DD04817B10DFFFC3E1D02A5B2A5C4C21C8EF5DF20F162215B3C1102EFDE40546
backend/src/protocol/dto/lobby.rs|50B96DA1349087FD7368B991A5D081CEF8DB5AC0F4E9AAEB99CE9C1A858376BB
backend/src/protocol/dto/rest.rs|F0843CE92438A03682898AA29E99B8FD0F6D819D55C334CDC7BB6B9F4312197A
backend/src/protocol/dto/scalars.rs|4B77D9A46B1F90B2C772DAA3C2CDAD4D191A2500B779A38672EDAEEEDDAA1F3F
backend/src/protocol/dto/settings.rs|2D2C9F74B6F1386A4E68871206B11682EDF7F67592BD740F88C00A35F146E1E1
backend/src/protocol/dto/views.rs|0B3200F717A5EE3C510F6B170FA720DF03B2DC11286FFF15F3974847192B15B0
backend/src/protocol/errors.rs|18D17CA67F7C785BF4FA9D7A7296725C5CCB18527F3F4C2B3F1881C22DE80FA9
backend/src/protocol/events.rs|F67E6F609F82B399BCCDB01641868311A9B466C89B4607A9F5FCA9DB85B241B3
backend/src/protocol/export.rs|3C31D339BAFD361D5BDDF2B4B661D9A094D8E41617836E4665E0091AAE73B6B8
backend/src/protocol/export/fixtures.rs|2F61C5A2BDB96E654858F514AD00281A3F35A6633214D74D8AAAF3FED1D735C1
backend/src/protocol/export/fixtures/requests.rs|6AC781DE2692FC92B937AFC54C284843C2DB062EA1A93CC16F89DE678BA37C49
backend/src/protocol/mod.rs|BA940AA58324377C33D22D92DAA1D2D895B7893160F4BEFBC35DF24C2DFE19B0
backend/src/protocol/nlhe.rs|AAFE3341B126E1D7484CF7853FBC4D48B0A93147C0809D877B3DCE2D620C6840
backend/src/protocol/nlhe/values.rs|86472039F20752A824B3029E1DC98839E6B2A412D1F248EC4261EED2CEB6F4FD
backend/src/protocol/README.md|7EDD6A9B77A5A80BE57C3775D3AE19202D39E97E67AA3B46AA4E8282EA4C5953
backend/src/protocol/shape.rs|251FCD8E7D12BAF82FE987D7D5BD102C3D6815B5D77D7522BED0BEFC78932F2A
backend/src/ws/actor.rs|995609DC4F18FD9DBCC55ABCF103DEE4E1BDD40E57D4E135CB7CDA292AF5A8C5
backend/src/ws/actor_close.rs|49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B
backend/src/ws/actor_close_auth_tests.rs|A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A
backend/src/ws/actor_close_drain_tests.rs|1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773
backend/src/ws/actor_close_tests.rs|F43D11467DA25CD6986AB3AF4DF9A18C46772018766DB81176B94C538347A52F
backend/src/ws/actor_departure.rs|1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4
backend/src/ws/actor_departure_auth_tests.rs|3B3594EB1BABED8BC9F18A0507CF6F61A3835AAD6DB9CABE46433216CE9E6805
backend/src/ws/actor_departure_tests.rs|329EE6C7CC54DB5A71B10959DD9206FE8C97FFA695E9865E94D41AA1AE60B6FC
backend/src/ws/actor_drain.rs|0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06
backend/src/ws/actor_members.rs|D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756
backend/src/ws/actor_settings.rs|E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2
backend/src/ws/actor_settings_tests.rs|229B66231ACBDCEF4C62E4902BE172793DF7D08F46441E61260405CA97E077C5
backend/src/ws/actor_settlement.rs|7F289136A7E4FA43264BBB7F73EC48CA3F66F1A69777D07B853267664A0AE9DC
backend/src/ws/actor_settlement_edges_tests.rs|CC6B5D2106249F840A5478E729D8DDF7016DCDA71B70199A1010BA4AE2ACA837
backend/src/ws/actor_settlement_retry_tests.rs|77789B9F5B9FB7EF2CB01430B19A00B07353E6D1DB7EBCC09DBA1FB21B140938
backend/src/ws/actor_settlement_tests.rs|38854D6CC0AE5A06CC8BC61F47CD009F3439092668B9C9FE17B2F51A78CEED91
backend/src/ws/actor_state.rs|CDF17C76BCE9789E9334E2439C78F8AC2C304C4A74555387CE535EBB14B721B9
backend/src/ws/actor_tests.rs|0D074894F7A0DC7D776F80EEB038ACEDAF3621658DAF40230892D6079623E5F2
backend/src/ws/actor_transport.rs|C9481CC358371670350FF6E1AE0EBDD7A1793022815AACCF26BAFEFC308088B4
backend/src/ws/admin.rs|B7D15DFB263C92C5DDC43DE9B56DD85E18BB7A326AAD0564872A4252F74D0F75
backend/src/ws/admission.rs|181396DE2C66FAD03EE7C28AE19038063E610859B586024FCFFED95F41D30BDB
backend/src/ws/clock.rs|ADDC98C69EBAEDE84E978E0C63389331785CE3F7F99259461D051D50F5E1DAAA
backend/src/ws/codec.rs|B00BF6815F0FB02D1341AD24518A5878E6F84F6A6B89B2C356DC7F77E7EBF4CA
backend/src/ws/commands.rs|9CC4433B9D7295CE0A75B51E5B4A6A0CA70FF493C63624A92AA36E1B57D9F200
backend/src/ws/connection.rs|30F980D387A138F35F813E668D6351C87B979E12CD0F290F1B2B26C7701C96DF
backend/src/ws/connection/activity.rs|78FDEEB9DC76A7E722D9A1D6A9FA7DCBDA1AF0B74FD33C0EEC9DCDBE8A2A9879
backend/src/ws/creation.rs|DB49923A04125CA97CEA09312D16BE526D93787F98E32F6C1FD2EB8E73FFB13D
backend/src/ws/delivery.rs|45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466
backend/src/ws/delivery_binding.rs|AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910
backend/src/ws/delivery_close_tests.rs|6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B
backend/src/ws/delivery_rebind_tests.rs|8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85
backend/src/ws/delivery_tests.rs|4B5329DA2607E98E5EA9A897212716B249DFD58AFD2627A3B13622E7295AFB48
backend/src/ws/game.rs|DA09771D80DB7924A100941D75572FA90EC813251C11DC1C236C199CAEEDB9CD
backend/src/ws/handle.rs|4A8AE39B6F77685460692751F0AA646A387F066967BF6270C138A74892EB8E86
backend/src/ws/handler.rs|9C3538C42D7D31ECF5D5470317315D8E2380D571C6AFF4E8EC85773E0CBBEAE1
backend/src/ws/limit_tests.rs|C143388CF369C834183EB9669C407E6E55C40128634DA0945C5142A509ABCB0B
backend/src/ws/limits.rs|D5D07BEFB63E0ADDE516E5D184908AB3AE65C29DC40BB8218A2AA03F3EEE024B
backend/src/ws/lobby.rs|27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218
backend/src/ws/lobby/tests.rs|113C3E6F3BAFC69AEDD93B50A77D9D3125723B990451A3CA545ABED7352C074E
backend/src/ws/lobby_live.rs|23D67E9DF4C83C3C2AF60469757B95A6C7D6EC791590D076AE1ED566431E7F51
backend/src/ws/lobby_live/poison_tests.rs|B0E2A0ED2518C22C1AB60579566A3775FFC6DC17AA4AE88695607D1188E66129
backend/src/ws/lobby_live/producer.rs|17712D3821E7FA54C0D4E3688CE8A92584E400B0B0B114EB83F642E02FBF34F0
backend/src/ws/lobby_live/tests.rs|23533A480B7F77D4581686CE41EBCADE4F82ED539C113BC393B549B681CBFDAD
backend/src/ws/lobby_parts.rs|EBF55EDB8683221D6F22468A29623F3A2E468566CC18E0443BD7B18E08B047C8
backend/src/ws/mailbox.rs|AE59BABB8F4A25E23ED5DC9EB4E51B5BF05CA1AE86E9B0B6F4AE83225519D991
backend/src/ws/mailbox_settings.rs|A4CEA3078D482A439FEDD5B9C9C5D7A58FBAD274D9AA4F1148F84BD27F1EE8EF
backend/src/ws/mod.rs|CA380A526166D4D4FB07E5C561588E2BA2CC5D2623B2FEA090C3B60210BCE2CC
backend/src/ws/nlhe.rs|D5958C2F09EFA1C74898C01C007111509A90846AE50C3DD6D53B6170118EE2AB
backend/src/ws/nlhe_transport.rs|98FF24E1CB7CFC1635DF653F609D3D73D7F5ADA2746874705906A3E1861B52D5
backend/src/ws/outbound.rs|C823F465232B97467D6B44C5FB083A3662BEBACFC4EFD290FAD72CDD9E897B4C
backend/src/ws/outbound_size_tests.rs|6C2F726AC5EC6C15B1172CB73FE4353D33CDA3330BC27BED14A39133EC92FE3B
backend/src/ws/outbound_tests.rs|8DDCA3E0CE8538AED2C907109D5C049ABE553558A766E3C9D65EC3331426BFA0
backend/src/ws/ownership.rs|464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B
backend/src/ws/prepared_settings.rs|6627D6EACAEBF887CEA5AA88591A57C0646AF4A547BD584DB27E48D366A6E844
backend/src/ws/presence.rs|C731C72C030D69DADEB89510FC2CCF67EA635A90417DA2B4D7727FF383A482D0
backend/src/ws/registry.rs|3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC
backend/src/ws/runtime.rs|7DFE12F4B33E26C2F9C0542927B0C88E004645F3BE4F22F11CBB37BB8A9050F0
backend/src/ws/runtime/failure_tests.rs|98C72CF56AEB7B9F1F6AF74E8EF1A41B3375F2BFF30EA9835866C79FBBEDFBFD
backend/src/ws/runtime/ownership.rs|BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E
backend/src/ws/runtime/settings.rs|1103E776F3F96E91BD684A69ADC408D8A73FED85CDEDD3D9744633298891B7D7
backend/src/ws/runtime/settings_tests.rs|C3E9B717473577A48E3F0901E37A9E26FEC5264B8C2BDC642BCFDB4D55F43D8F
backend/src/ws/settings.rs|203639934828CAD3EEFF022EF1B7BE2A4078684E611C3E22B0A74B717E15F4F5
backend/src/ws/settlement_port.rs|A19E29E8FEF7F56E8311019C48E3C3D04D68DF36AB0382A1D97EA2746957A355
backend/src/ws/socket_budget.rs|ACA5EB45939398196F05FC1B56CF3726462EC3E1AE7EACA1C89B28B4F251CCE4
backend/src/ws/socket_budget_tests.rs|6B005184ABF7AD8A078814D83FF40A69925ED7C00D116B7B2841760D2C9BFA1E
backend/src/ws/transport.rs|B1D00861001AF21C98869D3FB0782E5048024FA57A81D9BFFA0CA253888CB9D3
backend/tests/action_bounds.rs|7418232BC3A4C87269743795C65A7FCA00477D153D39DCC51F06250648EBD58A
backend/tests/auth_api.rs|D2945E96F347F93A4F975E9DACE073DA12C35976D0AA0038A63FE15B6ECB0B7B
backend/tests/auth_api/interruption.rs|69531F460F212A2B6531E7E3C38C4ABFFCEB3119E2A95B4AE1092CAD9703FB39
backend/tests/auth_api/security.rs|51F42F241E5E4E3AA43A213B96B9DEB6A61BEE7D9AB0F9557D22B7258EB4731F
backend/tests/auth_limits.rs|69C76A344D998CF8D610D6FD19AF16AF6D1DD2F7AC388C2A4D3C501BB2437053
backend/tests/auth_passwords.rs|D46EBFD13317D7257B244CB66C614B621E764FF5DA0303E83E7C9EC1963CBF9A
backend/tests/auth_policy.rs|EB22D011A1E323B7C081880974676A34A79A07B71CEC142F734647F5B9280612
backend/tests/auth_rotation.rs|52363D7D88BB615E66F394E0748AD3178655E16FE4E9B51536502EBC4299492B
backend/tests/auth_security.rs|2B8351AA8E0202F301A88C250CE379148D292D7A8C6ACC257646F901D41B4AD7
backend/tests/betting_rounds.rs|347E3B77ACD1307432FB06F2F59C144101B8F24F0C48CE0D0243D16CAD5D8B3D
backend/tests/betting_rounds/boundaries.rs|AC8EDDEC3B7B2BB528D7EF8553E6329E3A5690ED07281C9F25A5349C05A2865D
backend/tests/betting_rounds/edges.rs|99D3BF11A7A86C2CA66A4F46133895D8EC5047FEF04AD85220704C37698AAC71
backend/tests/betting_rounds/inventory.rs|34CF72E199237A0FFB562E4116EDABC31B612760E31036A2DF54760BF5FCFE75
backend/tests/betting_rounds/properties.rs|839F31FEAD1C683DEEBEC4B13EB0B29F73050FAA3974B9D0E63B6ED2C785778F
backend/tests/betting_support/mod.rs|9672A75EC41A4503F613D3E9CAFF3605BFE44A380B8A723BEF48DDE54C5F9C08
backend/tests/cards_rng.rs|F4EB23759CCA922418DB5DC316B5061067874E7D04DFA1B2AAEF9700C28D3449
backend/tests/chip_bounds.rs|9020C11DC416F368A2B40DC1C32222718EFFF6D5C1771342DE8E195C508E7208
backend/tests/chip_cache.rs|20DC087A6DD6FB7CF2D699842CD7DCF71663B6946F189E3608A5A536A42492E5
backend/tests/chip_change.rs|EB4D7B275BF42A5CDA9C6E48F3CFF2AC72DA35E5D37E755E88962194F8419418
backend/tests/chip_config.rs|18B1B11497DE36B1A12519C015A9D5C19BDC284845E6BAEFCCFB6AAC6D0D6850
backend/tests/chip_inventory.rs|2FBDF595BEA8DF1998D13758738BEA81FA96F1FFD6B207E45820CE3FED58904B
backend/tests/chip_math.rs|60F145D6EB3CF18558C101FE82ADA093C247DCA1C23FE3B88D0377C3F688C053
backend/tests/chip_service.rs|96CD3F2FDA2C76D6BCC2FDB4A37A388FBB070BB0BF039016F60026BD5515AA8A
backend/tests/completed_results.rs|37C99D526FB98F7A74EC022B2C5B7E7BD5686D66D863414B411D8BC52FCE2926
backend/tests/completed_results/coordinator.rs|7A4FB797B5CAD87654984F5CF48E0A807B7A8EE401211B110A26D59C11C93A7E
backend/tests/completed_results/edges.rs|35B61961C321681EB79CF1B2E85B0DD6B403773FC4A1631BAABFCBDB3D8AC4F2
backend/tests/custom_solver_actor.rs|62C073EED4B61911203C49E6C493612706A27CC0D9E309C86EE7B7AFBF7102E5
backend/tests/database_constraints.rs|AFAD57DEDC2E327CB34CC64D05EA70A2B9395D67A0D744D2A5C21FD7518BFB6E
backend/tests/database_integrity.rs|80BCD629C92D961E108866750A91DA7BDB87C8DB0E33D39CA9894DCB66C59041
backend/tests/database_schema.rs|26D5EEA78D969194200F41C6E21D7EC75455D27CE13839D863A0153E1681B132
backend/tests/domain_types.rs|DFC1265E9C5746531CDACF73181738560E10D9B5520F3D496BCA90FAFAC03AB9
backend/tests/engine_contract.rs|E428D493D26465062C2869578CC8FF366AC6D918FCA458C7EAF5EA58BE6BF8CE
backend/tests/foundation.rs|1B012E15B21B72EDF1875C156507492C2CDF18FD0F285F436B262F674111801C
backend/tests/hand_evaluation.rs|31E1673674E3EFF5569213B11FD7DFB95CFB794FAAA0B44B37068BC53A4717E6
backend/tests/hand_lifecycle.rs|A0A3A95220B8B81DEE87E67D9D65A0029CF5AD6EBF63B02C206436B64CACF85A
backend/tests/hand_lifecycle/failures.rs|0450E22CFD9A471998F166CB1E001C087DABC4AA924528D6E11A9D82DC971DBB
backend/tests/hand_lifecycle/fixtures.rs|88E5EE53A8D5096BDFA5852899B4A18D1FF451FAB8C1E1B1915A63AA2F94848A
backend/tests/hand_lifecycle/inventory.rs|7B87C7121C20328D5BF01C10981D41F88F8CE541EA50FBAAA79D19B6B2DE9DFF
backend/tests/lobby_api.rs|9D0CCB73208D486B3D56206B99D942AC5E245C716171B193D9A5D3A17C1AE98D
backend/tests/lobby_counts.rs|7D02FEBEAC930562FE358A1A45EED994662DD34FD9F7B1F481C9C2AFEA009058
backend/tests/lobby_live.rs|64F1196539D20551979D12D1FCE19DD3DBCA986D20FC55A90DF2AFB1CD5C77E5
backend/tests/lobby_live/backpressure.rs|AC74779E1B28264B61085094855C35E5515D72C48A11C84C42CEEC89102C00E8
backend/tests/lobby_live/fifo.rs|50C483371D854139B0D0CAD1BB12D51CBD8554CD1E3B3B73567F50960F5F9EB8
backend/tests/lobby_live/phases.rs|807CB9287F82130DDCF212D921DF8A297D4B521E40BE0EF2EAAD62583C06420E
backend/tests/lobby_live/recovery.rs|DD919A845B4A8285B84851529A4CCEDB742C4E169E44399A7EC197667F7BCA56
backend/tests/lobby_live/security.rs|AEB8EC866F5CA18B42312086AB0B32BB0A033FB6AEAE649C87E0010A136880F8
backend/tests/lobby_live/wire.rs|3E092D556F22FBDDC0D5FD5DBBF1F8891B0B511FAB44D925ACC8FA2F4748FD70
backend/tests/lobby_parts.rs|F4DE9BA50249A23D74FBE3BFA992F1FA88A8CA481D53985C617E3111EAB32C4B
backend/tests/lobby_parts_edges.rs|FBF235FB6AF53FB9686512C018F9584978CCFB22A61ED324E5FBEAF25820D41B
backend/tests/lobby_wire.rs|9D11A918D2E96689F7CC7E1D8DD45E5237C5932FBA03A914B213A0BAC8C788ED
backend/tests/participant_snapshot.rs|CDF7DDFDC1A05EB48F716CB857DE240CD4005D3313F65277CABF0923D4203674
backend/tests/pending_outcome.rs|2BB4DEF59C077E84EECACEA993362DCD4A635B0677FDA463E1D189137D3A7274
backend/tests/pot_settlement.rs|59E12CDB76AD9AF04B4A8C0BB3AB42A6D8224B60B7164EE377C8B5BC4F2DCF22
backend/tests/pot_settlement/edges.rs|B62774D8002AF6905527C279AA9B0DBE47F84978380A789B6CD392739E2BBEBC
backend/tests/pot_settlement/inventory.rs|24358F96C3E31DECE1BC55AFE48C27A5E6AA06AD87EEA24EDCF555DCED432F8D
backend/tests/pot_settlement/properties.rs|29993F8FBC8CF2194F70F0B088937EBC3017B7460928E4064753972750DBA37B
backend/tests/pot_settlement/support.rs|1E5D144011610B6FED68EB21289FEBF15461AFA15094460BDCAEF63C17747741
backend/tests/projection_seat_ownership.rs|0C5DB9306894844C83A4DDEBE2C10F6F36A0480D9C55C9E5D07EB204B07722AD
backend/tests/protocol_boundaries.rs|E0B9ECB7209E2120AB0CCFF61028DB78360B401428A72E214C4B6839BC590396
backend/tests/protocol_contract.rs|FF7B045015E80AAC1F3F13B3BA8583B478EBA323EBBA9C44A95C1AEC8DA11394
backend/tests/room_actor.rs|5828C03E9F8C0314984521C08EE033C8C07AC02200EB1AA35446194D40F82392
backend/tests/room_admin.rs|FD775EF2CE007D89498C379F1D157D29885D1E7751E7A2FE26B427642CE19E79
backend/tests/room_admission.rs|1FA49D8E79BE9444114F665522B0BF1C417CC175B165C630D2A5596B6B963550
backend/tests/room_cancellation.rs|7041238B8EB4B9331E7CFBEB3CB28A09261F3B66C2030C09AEA4DD0AD1D4C4F9
backend/tests/room_close.rs|735D4FB9887AF8B6AD206361EBFF4106080857749E5D0EFA6BED646A4B1092C5
backend/tests/room_departure.rs|A95C1625BFA1A84D576CC93594D0A19F7A139C5CB2A70BF301B37AC30DCCACB0
backend/tests/room_mutations/policy.rs|970F474274280C2631490773D9C26A15C5365D4ECDFFD7ACE5C86CD7F6A45C99
backend/tests/room_mutations/scenarios.rs|AD98629E81960F173F0F7A2FA3A542D105F91B770EDC0E70AC6629E54B726A64
backend/tests/room_mutations/security.rs|B23E249DB21AC2501F020D1837B7FEB032C03400BDA10CB45463B970FD5908F3
backend/tests/room_release.rs|3CC8FC485332CA2428CD1CE1EB3D3B89A4031868C7CC799191FF9975172B9985
backend/tests/room_settings.rs|7A78CF0FD01CB9AA470A252A2B8B123C8E3679BCEA2BA3DD1512C9E0FDB9C062
backend/tests/room_settings_service.rs|93C02F46B4E2876CE4837771CDFD98C83EDD042A7EE155CE02122955B9D0F855
backend/tests/room_settings_updates.rs|67F36F7AF37FA15BF73638A3503A9BDD7474E962E1C481BAE12541F33C73FE46
backend/tests/room_settlement_failure.rs|63F3D8566BD34D884DE32A66C2AD06671328CC0A555EAD31506E9E14317EC9E9
backend/tests/room_settlement_failure_native.rs|D74170B9F4DE8227BAAE70AA80BCCC7C7D10A908E40AA11F8E2AD7AB1A1402D6
backend/tests/runtime/fixture.rs|DDBBBE225274FA64C83CD3FA9BBE02F1F9BCA8454397FF4DA77D6A4D87F20E92
backend/tests/runtime/settings_authority.rs|81D34E71B180B26A34AD43FAF643CFAAF5DF251BDD4E96EB43FDE7C3F685813F
backend/tests/runtime/settings_lease.rs|F343A029E07A33E809F97284E64F3002FC0CF5A0DDD9A8053E498D7F4D18B182
backend/tests/runtime/settings_modes.rs|B1647BE8F85735E274CD0A71E3C10B835B4E1AEEE45C25223CBFB134114D7A8B
backend/tests/runtime/settings_worker.rs|8F13A08A9BAE10CF82B21FA386131295E855AF5DE529EECA89CE257EED83E2E1
backend/tests/runtime_lifetime.rs|2DEC592F2C13E2364C06E3307F9AA68CFFA55BF9732C8B3151B25694AC35125E
backend/tests/runtime_limits.rs|0888F92443DDAD596A0330C5C544F7F3FFEBDA0FA02E50D5604003AE9F1A2DEB
backend/tests/runtime_rooms.rs|194A95F5AAB46FD6751C1A905A1B82ABAC14F0CEFC1AE98BCFA22D5F3C3EFF21
backend/tests/seat_positions.rs|CD2567438FCCDE961D96CC840326D373E94F6364CEEF0A6B7195AC64E9358C6E
backend/tests/settlement_failure_native/controls.rs|9DD4476453403D093A0BB78AC86A4CD3365DEA76DF6E3B7433738848C54DC4C5
backend/tests/settlement_failure_native/flow.rs|D4EA3F508458A2955DD5385B220BEC1F416CED6C17ADBB4629521A70B35B9596
backend/tests/settlement_failure_native/mod.rs|00DCDEAEBAB5FF2F06CB03D0F5B158B62C82583EFC27692F1C211C20591529D9
backend/tests/settlement_failure_native/outcome.rs|D369DE315423A57340C4D8C58FC241815763E14EB97EB865CF5FB7740868C147
backend/tests/settlement_failure_native/scenarios.rs|A384A7AAB9791D0BBA24759E07DE176B148A940018D77E64E700D8191D5A167D
backend/tests/settlement_failure_wire/checks.rs|DEF750871B17D1C02EE4A902871CA4E9676490111B70AE922489A108C077F738
backend/tests/settlement_failure_wire/mod.rs|42DDFC72E975C6FE2F5ACE934FAB741EDE31744FA97863F039C8B6AC142E30F6
backend/tests/settlement_failure_wire/observations.rs|CAB5366433357B36843D1540C574A50F5F89FE9B437E02C42A0C9111FB3708FA
backend/tests/settlement_failure_wire/opening.rs|6FD67C50724D348BDA1B222CA479A6D410C006794306D9A2DF13BF61BA3D9DC9
backend/tests/settlement_failure_wire/scenario.rs|7D57250DF94AB3F07F8C703495024B741C60BFB554B2DD40D151A6A82B83682A
backend/tests/settlement_failure_wire/transitions.rs|0E73A8B8DE92320B85A3B936D0498929E03E6C7CA7101891105D2D228DC5C2F1
backend/tests/solver_cancellation.rs|7692CED6FA55FC962A7828010A2962EE26176EA6D8BBDC211B61A734425E0799
backend/tests/solver_constructor.rs|4928927B724A6117012E1338AF559D499CAA6AC16D7E80FE4CF7C3862E2C1211
backend/tests/solver_leases.rs|4EAD5A645497B37712E5E4EAAB3D4BD4EB82DDB3B82A21B6B02E42819CE87994
backend/tests/state_masking.rs|83909534A29442FCA411894758D102592584DBA10E6E97EA683780FEEBCE8B3E
backend/tests/state_masking/edges.rs|D676564E53EC5647689514CF947E1A2F63AD1C9B80E6A3388DD85094EBDEA29F
backend/tests/state_masking/support.rs|348595E3F771E713033CFD99075A9D756EFE291CDF063262BF7D0F89F8855C3B
backend/tests/support/actor_boundaries.rs|A0955D51A46A4AE5571DAAF9BAE1AED2427ABD8C519C147A230C43BB308E7BBE
backend/tests/support/actor_fake.rs|788A5E2158B636C21F3A676B1F390B45E0F0DD83CBC38DB303CADA23B0B242FE
backend/tests/support/actor_fixture.rs|CADFA3F1687B2545CB2C4A6558BDF670BAE27CEC3698C79812E098C446017E88
backend/tests/support/actor_mailbox.rs|E965C8DDA9958DE1CBD02862D4B83BFCFF6312634FE136F65AB93B6357E6E986
backend/tests/support/actor_settlement.rs|5FB6CAF0677E135DC3910A9DE50C1B099C75A602A39B1D14ABD87F9E6EB16C82
backend/tests/support/adapter_contract.rs|10DF14E1295E85E05F4827200A13C8E8149E52F94F4E4CF4A101D5CED3C20603
backend/tests/support/admin_edges.rs|4913BED833099090312DFA9044E188AC2DF2D08FE012D3D4EAB74467600B61CE
backend/tests/support/auth.rs|92F436F6224A5A5C70AA7712F8F94DB5DAA9666184C9F25AA70E0D5B776F3CC3
backend/tests/support/auth_api.rs|6A44CB91F3B6E5F9C5C47E33A7F6E022C0D001E5244D0E0384A6981A461D5646
backend/tests/support/auth_recovery.rs|D785CA87140B0BC82CA58092EE6C823EFF759A2CD6F9CB637592A8ABB519B082
backend/tests/support/award_contract.rs|8A3C96DB2692B9997E64B9091D33236AFD5C18F12A9CD0A41D9507B02DD8B1D5
backend/tests/support/close_deferred.rs|29234860D554C7437DC7FE4337DF288E21DDE18EE3EDA93A112B5C8EF9F4553E
backend/tests/support/close_immediate.rs|016A11A5D8B5136445ABBF507D63DA7536ECAEB2AFA61918A4FFD9E09617834E
backend/tests/support/close_progress.rs|CC3EBCB57615BE3C3644BE4BAB540085D24D98492BD45D0389BE85B9CCCC1770
backend/tests/support/close_wire.rs|15AE1A9AF6EBD6A51E1AF61C8CB2D5D38FDD1405901D3E0B6FA0B695E8970007
backend/tests/support/completions.rs|673B520C65A8E679A2B2981A7CABCC1540FAE63297892A0CA31051F3E63BDFBC
backend/tests/support/database.rs|0F09ADB731EC25E15B819ED5F429A54D25EC09369C21FC36A132FDFEE5B1FBDD
backend/tests/support/departure_edges.rs|809A3DC41310593BBEA657692405D4B7695893BD2D9FFD2A30FF6F1E05623A78
backend/tests/support/departure_fixture.rs|79A7150F092443D71E8ABB47735C4C89887DE04BCB717C29AED212DAB51ABA46
backend/tests/support/departure_scenario.rs|5EF2E1E1BDBBD8AB6603927B6E73649133DEE9F982908C66981EBB2EFF0564C2
backend/tests/support/departure_wire.rs|91E511CC1D230B7830CE3792F0906F6B98FF22BBE47FF2D7410771146F6ED701
backend/tests/support/engine.rs|5C6516E4448E8B74AACF9C888270240CD7005141042B3A5C442D716C2B40BD6F
backend/tests/support/http_server.rs|491508C7002F1E62BE9491CF19130C750057280AB6295ED7BC721F95B2BEEBAA
backend/tests/support/lobby_actor.rs|A390ABC720E1E82AFA22B727F8D668C05D0F7AE0BC2E0EABCABC06CB4AD2EC0B
backend/tests/support/lobby_http.rs|B2D7E5B5282882E9D2B7E5DA2085B10B14096F1D3FA662A044DFFA48DAE9D47C
backend/tests/support/lobby_parts.rs|D23F1C9410F729CAED34BDE0A70761E6B62F0809217EA0DF8BB660E9386A86A8
backend/tests/support/rejection_contract.rs|7685D0201A3AD03ED536604BEB24727DA453F9AB2E21C42F8CBE5CC885B111A9
backend/tests/support/release_custom.rs|C829CC37EBD47EB7B7FBF0BC867B87E1229BB3595846B16C706F2505DB6254A0
backend/tests/support/release_fixture.rs|EA2D0D289FDA20987EF54FC3EA532F0AD0A67C2995C2CC4980D821E496BEAC0F
backend/tests/support/room_edges.rs|FE4D3EECE881103B7099B3B10441934D755DD5CAF57EC38C75152B69CCAD4FE7
backend/tests/support/room_fixture.rs|64143797800DF1D76D200DD77B3EB6883DF9446457BBB8439D39604179667755
backend/tests/support/room_races.rs|AD7A7383BEBE03178CF4E8BCFACE3789A3AFD114046CBB8F5314FB926F2CF4AC
backend/tests/support/rooms.rs|981DCEFD356B7DED096B42AC56610DA817BBE8B870D4E57A2459FCC64B70B6B2
backend/tests/support/settings_edges.rs|7A017D2DA165D3256AF11AE83142A931A54C84E446ED503E36C7367F883507EE
backend/tests/support/settings_generic.rs|A21C5D6558CD1B49A0E8D2F3A1C7FC3D73CF5A3FB2FD289E986945610620573C
backend/tests/support/settings_mailbox.rs|B7C2320B3C24945E7E5B63E5389559D2857BB1E5C14EFEBEB98713CA9BF3FA66
backend/tests/ws_idle.rs|9F0C907C4666B78FFB0A99D2FE1C822F0AC71EC6D6454F247F244BE65931F5F1
backend/tests/ws_idle/blocked.rs|F55E5E6BC15ECA5B1C31925FF1DB8A0B479294B3EAB4717738C1166683C42D7D
backend/tests/ws_idle/capacity.rs|59AE21E9EDAA9AC9DBD836A894A3D93E893D432E77628138763EAE91336ADBDC
backend/tests/ws_idle/expiry.rs|9EFB9F2F45A17E19C8C73308B9EE9889482AFAA10C8C9848EC19E5467A8FC4D8
backend/tests/ws_idle/fatal_storage.rs|BFEA1E526448B383F3A2DE824CF9DEA34827C2F2873856721C78CB2D2DAE2857
backend/tests/ws_idle/probe.rs|45509FA08AE756CF6B2605E988373785BAD4C4595E80AC1E8C1B76BA8C82C9D2
backend/tests/ws_idle/rotation.rs|DF764A3E2E1E7B1D8F2FBB754FA643E0591D6E0F108C9F1DF487709E6468550D
backend/tests/ws_idle/storage_failure.rs|4FB11F77FADDAA3673593DEBB4CE9B97E95E82BA875FA3C14835AA87C50E5236
backend/tests/ws_security.rs|7024E1CB58E5A3651D9DD0BCA4A8BE666EDE2FF8C7881C4A44F75D5E16062FD0
backend/tests/ws_security/backpressure.rs|2B88758F0E776A1304CD6192EBBEE4E88DCA6E50E921ACF7EE50B6BBC682F81C
backend/tests/ws_security/handshake.rs|2E5A197E1448B01183EB1E2F86132796A9417D74EB2F8D4118297ECEC882DC93
backend/tests/ws_security/hostile.rs|0E3ED28001091F802B5A73CE2406F24FFC78987D1A1731E321B93DEAA821E3CB
backend/tests/ws_security/interruption.rs|F30C258C22453D6210E535A120EF62ACD2DC177BC969BB7DEFFC62BB1A70602E
backend/tests/ws_security/ordering.rs|8BB86641655C09F58F2F3420462B9912441F975ADD3DFCA18CDA35E8ED347837
backend/tests/ws_security/raw.rs|29982D211D43E2A6EB366FABDD767F7DEE7BB2BB7E3D5D76DACE769117C65FFC
backend/tests/ws_security/support.rs|2CD7A9A81B9660CAAF9C104278B4A84742D292747A7AD327BD7E33FBE751A261
backend/tests/ws_security/wire.rs|B2D2180E57C84A46E363332690F77C10FC513F193FFBA37647F78313CD44F89C
biome.json|64B018F28E71034D9E0143C558E8C4D396B5CBAF885E1FEC39F1C6A9489DA556
clippy.toml|AFECC90F9F58A74BD0EAEB3956E6CB8C2B5A9FCF03D296C58EDA5C9165C88160
e2e/chip-preview.spec.ts|C9B94819FEA537DCC8FF0F76EA575E757AE8456759747DDB312B206A3F881A54
e2e/foundation.spec.ts|91DC7D39F2DEADFB3CF0D420056DA9C023D5FF5592935F9FB8F811B59C031A6F
e2e/tsconfig.json|61F39ED65B8D5BF8039FAE1419B6199AD66790795453C52247273BEF8B599212
frontend/.npmrc|3B88D1057ADD6F92EC23DC22DD017E312DED13A042DEB0BA6F08BAD85D936456
frontend/index.html|8B20B8EA56F9A3366FA35A3F3807B0EAB44D919BA620E4B0A4474B4B2CCB1106
frontend/package.json|C309E70E94474208D4B751717F01B28D865A3A8A3D18A268EA7BFF9F5C592DA4
frontend/package-lock.json|C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B
frontend/playwright.config.ts|C888357DEED5E7538794654ED7BA8E44CD18D5250C8DBB5FCF35DC100F381D59
frontend/src/config.ts|B87397B593D5FC52EF110A637A089D5A619D2644AD08C266C7A124CBF70AB269
frontend/src/foundation.test.ts|3A9EF5A71718F0A0177358E19CFC69CE34B1DA757FD8E1CA237C8744BFE8AA73
frontend/src/main.tsx|02F24ECBB7D6F4BF79432E95CFD37F7108477343B06C877AE9993A07414CF1C4
frontend/src/types/generated/.gitattributes|A79691A93B46E49CE460C26EF22AFCC03D6ECA1E63BF2EDBC20E96159510F6C9
frontend/src/types/generated/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/types/generated/client.schema.json|4FED581D535490A6F0496857BCE68A13401EDDF8492822186C19EDB7F89BFD04
frontend/src/types/generated/fixtures.json|75B00C093BCFA162F2CC39B067B9A38E451141CAD28423BF4777A3B4A9B5DE41
frontend/src/types/generated/protocol.ts|38743A8A9974BFCB65CFB00DACBF6E76F0D25F36E4BFD794811F194472CC7D37
frontend/src/types/generated/rest-request.schema.json|E05701DC50362A88EF4F12541C6ADDF12A6D5D2214527DE8A7DA00A75A18C5AD
frontend/src/types/generated/rest-response.schema.json|9457C54E7F47D25003935F7E1D3AC4E9DF84978B472DB2AA4122104563AD6397
frontend/src/types/generated/server.schema.json|5C0D3BF57F2C506C23D681654B66BF1F8CF120242082F4978F8AA1C44A3A7815
frontend/src/types/lobby.test.ts|AA99E8A20E14A07D7F08544F582E5E62281286B7DA8516F63EBBE69647C1B24C
frontend/src/types/lobby.ts|F1FFB45D57C54945EFAC1E22EC85C50D5119E03F5CFCC6383C96872CE090625D
frontend/src/types/lobby-isolation.test.ts|9AC5DF43E069944CA5FF8DBC3B11A0CBE46F78D68E10C492579A25058119CB4C
frontend/src/types/lobby-test-support.ts|106BA62E64F30B51587AF324CCBBFE6D323F242E1CC4E55ED250485490D09FD1
frontend/src/types/lobby-wire.test.ts|1037580BB8CF73BDD45393AB175A9788072EB4260E626F3DDBDEA4859CDC25CD
frontend/src/types/protocol.test.ts|FE4C4651FE0E08B4361334AAC5D1F0403FFDB633C47C72E70818718C40E22687
frontend/src/types/protocol.ts|9E0E82CEA93EC38964B7BCF9AB50E365F99A8F4CBD898A2878B23BF7139B07F6
frontend/src/types/protocol-views.test.ts|F65F168B3B28EB426BD2A92581FAE64206D90D90722A31176B9D309ACDA870E9
frontend/src/utils/change.property.test.ts|B25630F912DD8D7BD312727703DA31F1FCD89A774AE0510D8DD594D4832AAD09
frontend/src/utils/change.ts|4B8EF6BAAC0C6772FE9D60E03A0F5BDD45EB87344EE623E07F9704C543013476
frontend/src/utils/chip-config.test.ts|B31957EC2F90375B89212D8F2B80C674F5500A0F94D67380C2C322DA40A8BD2A
frontend/src/utils/chip-preview.browser.ts|FAEE23218D59F1D9C6BCD0BF73A0F7D986924322AA4C38D2FE40D0581F0977C9
frontend/src/utils/chip-preview.ts|2D2727B8F8A48D9FD8922C0A4EA555BBD610C5B222D5CAC46C2E05A8CBBDD96B
frontend/src/utils/chip-preview.worker.ts|153077C3427E9420FAD70244BEC908BF44BE2143730CE42183ECCA66A87FF3DA
frontend/src/utils/chip-preview-engine.test.ts|3A62264A6FA58F94175F89264D2D96FDB10916AACDC5583E2970F09F349FCAF3
frontend/src/utils/chip-preview-engine.ts|78ADBBA21747AD1F4CBA2A6B5E2192052A44045302965BE5FBEF4C7ACDF743A7
frontend/src/utils/chip-preview-protocol.ts|EB22D7F79170AC22957B2BB571520674EE583627C54C7EE2584E56143F378E9D
frontend/src/utils/chips.test.ts|EE3DD06D0F2B75B01809FF98B388E9AB74B7494CADF389342A39AB27A86ADD06
frontend/src/utils/chips.ts|BFA6AE10B63FFB6B821C7AEAE78AF689742396BFBB93A3B675337EBC39A56D39
frontend/src/utils/fixtures/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/utils/fixtures/chips.json|3C5495860A9F0FFED04D1F9736D613F12D4DDB1712E8EDC19D66C4988AF804E1
frontend/src/utils/money.ts|069EC18262738655DE48E2738F36037C1524A0CB5CF0F0C35096B42A97DF387A
frontend/src/utils/README.md|CF67748CD7564CF25502D52C8940F1D535DAA238F416651666C06A269FCA40B9
frontend/tsconfig.json|4E07EB05A82993AB5D43B827926A8942BB28BEB169E60AE59E5B8CDF41440ED0
frontend/vite.config.ts|5240308EBEB01504B9A13BF043E020EE88103A35041C31DE34ED03E48BCB37FD
frontend/vitest.config.ts|C4E8F4B94F3F4D42A67AB478EC135E04A5F6CEC947409078301788D3149C826C
rustfmt.toml|45E07033C8CD89ED400EE4E96EC608E338E89822233ABD6E56C85040ECE66520
rust-toolchain.toml|72F7DD8C9FDF9C1FCD8EB8BF9326D4BC66833E4EBF4BC2932636E2B85EFCB7AF
G1 future working-tree new paths absent=8
START UTC=2026-10-28T13:38:22.7959098Z COMMAND=rtk proxy cargo metadata --locked --no-deps --format-version 1 --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-1/backend/Cargo.toml
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
{"packages":[{"name":"openholdem-backend","version":"0.1.0","id":"path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-1/backend#openholdem-backend@0.1.0","license":null,"license_file":null,"description":"OpenHoldem backend foundation","source":null,"dependencies":[{"name":"argon2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","zeroize"],"target":null,"registry":null},{"name":"axum","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.8.9","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["ws"],"target":null,"registry":null},{"name":"futures-util","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.3.34","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["sink","std"],"target":null,"registry":null},{"name":"rand","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.2","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","os_rng","unbiased"],"target":null,"registry":null},{"name":"rand_chacha","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"schemars","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.2.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"serde","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.229","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["derive"],"target":null,"registry":null},{"name":"serde_json","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.154","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sha2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.11.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sqlx","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["runtime-tokio","sqlite-bundled","migrate","macros"],"target":null,"registry":null},{"name":"subtle","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.6.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"thiserror","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.0.21","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["macros","rt-multi-thread","signal","sync","time"],"target":null,"registry":null},{"name":"ts-rs","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=12.0.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["no-serde-warnings"],"target":null,"registry":null},{"name":"url","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.5.8","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"uuid","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.23.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["serde"],"target":null,"registry":null},{"name":"zeroize","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.8.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"proptest","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.12.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["test-util"],"target":null,"registry":null},{"name":"tokio-tungstenite","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.29.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tower","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["util"],"target":null,"registry":null}],"targets":[{"kind":["lib"],"crate_types":["lib"],"name":"openholdem_backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\src\\lib.rs","edition":"2024","doc":true,"doctest":true,"test":true},{"kind":["bin"],"crate_types":["bin"],"name":"openholdem-backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\src\\main.rs","edition":"2024","doc":true,"doctest":false,"test":true},{"kind":["example"],"crate_types":["bin"],"name":"export_chip_fixtures","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\export_chip_fixtures.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"export_protocol","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\export_protocol.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_admin_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_admin_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_close_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_close_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_departure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_departure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_http_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_http_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_release_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_release_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_actor_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_settings_actor_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_service_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_settings_service_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_settlement_failure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_native_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\room_settlement_failure_native_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"runtime_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\examples\\runtime_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["test"],"crate_types":["bin"],"name":"action_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\action_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_passwords","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_passwords.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_policy","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_policy.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_rotation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_rotation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\auth_security.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"betting_rounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\betting_rounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"cards_rng","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\cards_rng.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_cache","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_cache.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_change","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_change.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_config","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_config.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_inventory","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_inventory.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_math","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_math.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\chip_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"completed_results","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\completed_results.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"custom_solver_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\custom_solver_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_constraints","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\database_constraints.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_integrity","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\database_integrity.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_schema","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\database_schema.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"domain_types","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\domain_types.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"engine_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\engine_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"foundation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\foundation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_evaluation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\hand_evaluation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_lifecycle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\hand_lifecycle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_counts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_counts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_live","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_live.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_parts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts_edges","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_parts_edges.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_wire","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\lobby_wire.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"participant_snapshot","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\participant_snapshot.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pending_outcome","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\pending_outcome.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pot_settlement","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\pot_settlement.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"projection_seat_ownership","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\projection_seat_ownership.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_boundaries","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\protocol_boundaries.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\protocol_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admin","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_admin.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admission","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_admission.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_close","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_close.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_departure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_departure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_release","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_release.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_settings.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_settings_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_updates","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_settings_updates.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_settlement_failure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure_native","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\room_settlement_failure_native.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_lifetime","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\runtime_lifetime.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\runtime_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_rooms","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\runtime_rooms.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"seat_positions","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\seat_positions.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\solver_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_constructor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\solver_constructor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_leases","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\solver_leases.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"state_masking","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\state_masking.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_idle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\ws_idle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\tests\\ws_security.rs","edition":"2024","doc":false,"doctest":false,"test":true}],"features":{},"manifest_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend\\Cargo.toml","metadata":null,"publish":[],"authors":[],"categories":[],"keywords":[],"readme":null,"repository":null,"homepage":null,"documentation":null,"edition":"2024","links":null,"default_run":null,"rust_version":"1.99.0"}],"workspace_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-1/backend#openholdem-backend@0.1.0"],"workspace_default_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-1/backend#openholdem-backend@0.1.0"],"resolve":null,"target_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","build_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","version":1,"workspace_root":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-1\\backend","metadata":null}
END UTC=2026-10-28T13:38:22.9147318Z EXIT=0 SECONDS=0.118822
G1 metadata proves existing MAIN/backend/target BEFORE build; cwd=C:/Users/leovo/Desktop/Programmieren/HostedPoker; no overrides
START UTC=2026-10-28T13:38:22.9653593Z COMMAND=rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-1/backend/Cargo.toml --all-targets --all-features -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-1\backend)
    Finished `dev` profile [unoptimized] target(s) in 13.14s
END UTC=2026-10-28T13:38:36.3916220Z EXIT=0 SECONDS=13.4262627
START UTC=2026-10-28T13:38:36.3966264Z COMMAND=rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-1/backend/Cargo.toml --all-features --test room_settlement_failure --test ws_security
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-1\backend)
    Finished `test` profile [unoptimized] target(s) in 12.09s
     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s

     Running tests\ws_security.rs (backend/target\debug\deps\ws_security-3385c0f7c20a3819.exe)

running 12 tests
test authenticated_hello_receives_only_authorized_projection ... ok
test hostile::handshake_rejects_forged_protocol_query_and_duplicate_headers ... ok
test hostile::heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty ... ok
test hostile::malformed_identity_foreign_room_and_future_controls_are_typed_rejections ... ok
test hostile::shared_principal_burst_budget_closes_flood_without_blocking_other_player ... ok
test backpressure::slow_socket_overflow_does_not_disconnect_healthy_publication ... ok
test handshake::no_identity_or_projection_before_csrf_hello ... ok
test hostile::unmasked_frame_is_rejected_on_actual_socket ... ok
test ordering::logout_closes_live_socket_and_reconnect_reauthorizes ... ok
test interruption::repeated_client_closes_release_reservations_without_affecting_other_principal ... ok
test bad_origin_expiry_oversize_and_backpressure_are_enforced ... ok
test hostile::hello_deadline_releases_socket_reservations ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.56s

END UTC=2026-10-28T13:38:58.8312295Z EXIT=0 SECONDS=22.4346031
Frozen approved product/config/locks/foreign files PASS rows=620
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:39:20.0824389Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:20.1761815Z EXIT=0 SECONDS=0.0937426
START UTC=2026-10-28T13:39:20.1861904Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks status --short
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 M .omo/plans/openholdem-platform.md
?? .omo/boulder.json
?? .omo/drafts/
?? .omo/notepads/openholdem-platform/decisions.md
?? .omo/notepads/openholdem-platform/disk-cleanup-result.md
?? .omo/notepads/openholdem-platform/disk-priority.md
?? .omo/notepads/openholdem-platform/issues.md
?? .omo/notepads/openholdem-platform/learnings.md
?? .omo/notepads/openholdem-platform/problems.md
?? .omo/notepads/openholdem-platform/recovery-status.md
?? .omo/notepads/openholdem-platform/resume-20261023.md
?? .omo/notepads/openholdem-platform/root-delivery.md
?? .omo/notepads/openholdem-platform/single-checkout-migration.md
?? .omo/notepads/openholdem-platform/single-checkout.md
?? .omo/notepads/openholdem-platform/task-10-learnings.md
?? .omo/notepads/openholdem-platform/task-11-learnings.md
?? .omo/notepads/openholdem-platform/task-12-learnings.md
?? .omo/notepads/openholdem-platform/task-13-learnings.md
?? .omo/notepads/openholdem-platform/task-14-learnings.md
?? .omo/notepads/openholdem-platform/task-15-audit.md
?? .omo/notepads/openholdem-platform/task-15-learnings.md
?? .omo/notepads/openholdem-platform/task-16-audit.md
?? .omo/notepads/openholdem-platform/task-16-learnings.md
?? .omo/notepads/openholdem-platform/task-25-audit.md
?? .omo/notepads/openholdem-platform/task-25-learnings.md
?? .omo/notepads/openholdem-platform/task-3-learnings.md
?? .omo/notepads/openholdem-platform/task-4-learnings.md
?? .omo/notepads/openholdem-platform/task-5-learnings.md
?? .omo/notepads/openholdem-platform/task-6-learnings.md
?? .omo/notepads/openholdem-platform/task-7-learnings.md
?? .omo/notepads/openholdem-platform/task-8-learnings.md
?? .omo/notepads/openholdem-platform/task-9-learnings.md
?? .omo/notepads/openholdem-platform/task17-audit.md
?? .omo/notepads/openholdem-platform/task17-learnings.md
?? .omo/notepads/openholdem-platform/task18-audit.md
?? .omo/notepads/openholdem-platform/task18-learnings.md
?? .omo/notepads/openholdem-platform/task18a-learnings.md
?? .omo/notepads/openholdem-platform/task18ab-parent-verification.md
?? .omo/notepads/openholdem-platform/task18b-learnings.md
?? .omo/notepads/openholdem-platform/task18c-learnings.md
?? .omo/notepads/openholdem-platform/task19-decisions.md
?? .omo/notepads/openholdem-platform/task19a-learnings.md
?? .omo/notepads/openholdem-platform/task19a-parent-verification.md
?? .omo/notepads/openholdem-platform/task19b-learnings.md
?? .omo/notepads/openholdem-platform/task19c-learnings.md
?? .omo/notepads/openholdem-platform/task20-baseline.md
?? .omo/notepads/openholdem-platform/task20-source-handoff.md
?? .omo/notepads/openholdem-platform/task20b-design.md
?? .omo/notepads/openholdem-platform/task20c2-commit-plan.md
?? .omo/notepads/openholdem-platform/task20c2-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20c2-lint-diagnostics.md
?? .omo/notepads/openholdem-platform/task20c2-parent-progress.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-compile.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-inventory.md
?? .omo/notepads/openholdem-platform/task20c3-handoff.md
?? .omo/notepads/openholdem-platform/task20c3-plan.md
?? .omo/notepads/openholdem-platform/task20c3-recovery-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-native-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-wire-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2.md
?? .omo/notepads/openholdem-platform/task20c3-resume3.md
?? .omo/notepads/openholdem-platform/task20c3-run3-fixture-composition.md
?? .omo/notepads/openholdem-platform/task20c3-run4-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20d1-clippy-first.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-second.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-third.log
?? .omo/notepads/openholdem-platform/task20d1-correction-after.log
?? .omo/notepads/openholdem-platform/task20d1-correction-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-correction-before.log
?? .omo/notepads/openholdem-platform/task20d1-correction-build.log
?? .omo/notepads/openholdem-platform/task20d1-correction-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-correction-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-correction-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-correction-test.log
?? .omo/notepads/openholdem-platform/task20d1-correction-verify.ps1
?? .omo/notepads/openholdem-platform/task20d1-expanded-first.log
?? .omo/notepads/openholdem-platform/task20d1-expanded-green.log
?? .omo/notepads/openholdem-platform/task20d1-extraction-green.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-final-backend.log
?? .omo/notepads/openholdem-platform/task20d1-final-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-final-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-final-focused.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-final-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-backend.log
?? .omo/notepads/openholdem-platform/task20d1-gate-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-gate-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-final-recheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-final.log
?? .omo/notepads/openholdem-platform/task20d1-gate-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-gate-focused.log
?? .omo/notepads/openholdem-platform/task20d1-gate-freeze.csv
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-initial.log
?? .omo/notepads/openholdem-platform/task20d1-gate-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-run.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate.md
?? .omo/notepads/openholdem-platform/task20d1-implementation.md
?? .omo/notepads/openholdem-platform/task20d1-initial-green.log
?? .omo/notepads/openholdem-platform/task20d1-initial-inventory.log
?? .omo/notepads/openholdem-platform/task20d1-landing.md
?? .omo/notepads/openholdem-platform/task20d1-measure.ps1
?? .omo/notepads/openholdem-platform/task20d1-parent-qa.md
?? .omo/notepads/openholdem-platform/task20d1-preflight.ps1
?? .omo/notepads/openholdem-platform/task20d1-red.log
?? .omo/notepads/openholdem-platform/task20d1-verification.md
?? .omo/notepads/openholdem-platform/task20d1-verify.ps1
?? .omo/notepads/openholdem-platform/task44-cleanup.md
?? .omo/notepads/openholdem-platform/task44-learnings.md
?? .omo/notepads/openholdem-platform/task44-manual.md
?? .omo/notepads/openholdem-platform/task44-rawredgreen.md
?? .omo/notepads/openholdem-platform/task8-9-root-verification.md
?? .omo/notepads/openholdem-platform/wave1-integration.md
?? .omo/notepads/openholdem-platform/ws-idle-renewal.md
?? .omo/run-continuation/
?? .omo/ulw-execute/
?? .playwright-mcp/
?? backend/examples/room_admin_wire_consumer.rs
?? backend/tests/admin_wire/
?? backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:20.3472173Z EXIT=0 SECONDS=0.1610269
START UTC=2026-10-28T13:39:20.3532632Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --stat
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 .omo/plans/openholdem-platform.md | 81 +++++++++++++++++++++++++++++----------
 1 file changed, 61 insertions(+), 20 deletions(-)
END UTC=2026-10-28T13:39:20.4579452Z EXIT=0 SECONDS=0.104682
START UTC=2026-10-28T13:39:20.4599483Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -10 --oneline
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
4d57bf7 feat(ws): enable authenticated pause and resume controls
f20557e docs: record approved settlement failure retry delivery
01d4ed1 docs: record settlement failure retry contract and proofs
fa4c3e5 test(rooms): add authenticated settlement failure retry consumer
d5c937d test(rooms): prove failed settlement retry through authenticated sockets
2770eb0 test(rooms): add native settlement failure retry consumer
003c134 test(rooms): prove identical native settlement failure retries
d172337 feat(rooms): retry explicit settlement failures with owned receipts
ca60274 test(rooms): compose close proofs from focused socket helpers
4b7778e test(rooms): extract reusable authenticated socket transport
END UTC=2026-10-28T13:39:20.5448282Z EXIT=0 SECONDS=0.0848799
START UTC=2026-10-28T13:39:20.5468300Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks add -- backend/tests/room_admin_wire.rs backend/tests/admin_wire/mod.rs backend/tests/admin_wire/observe.rs backend/tests/admin_wire/scenario.rs backend/tests/admin_wire/lifecycle.rs backend/tests/admin_wire/retry.rs backend/tests/admin_wire/security.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:20.6574516Z EXIT=0 SECONDS=0.1106216
START UTC=2026-10-28T13:39:20.6584526Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:20.7432261Z EXIT=0 SECONDS=0.0847735
G2 staged exact set PASS (7 paths)
START UTC=2026-10-28T13:39:20.7512334Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:20.8683648Z EXIT=0 SECONDS=0.1171314
START UTC=2026-10-28T13:39:20.8713675Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --no-ext-diff --unified=3
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
diff --git a/backend/tests/admin_wire/lifecycle.rs b/backend/tests/admin_wire/lifecycle.rs
new file mode 100644
index 0000000..76bbd2c
--- /dev/null
+++ b/backend/tests/admin_wire/lifecycle.rs
@@ -0,0 +1,124 @@
+use super::{Result, observe, scenario::Flow};
+use crate::{
+    socket,
+    wire::{self, require},
+};
+use openholdem_backend::protocol::{
+    dto::views::{Phase, SettlementStatus},
+    errors::ProtocolError,
+    events::{ChangeKind, ServerMessage},
+};
+
+pub async fn between(flow: &mut Flow<'_>) -> Result {
+    let room = flow.room()?;
+    let before = observe::fresh(flow.requester, room).await?;
+    let paused = flow.change("pause").await?;
+    require(
+        paused.phase == Phase::Paused {},
+        "between-hand pause effective",
+    )?;
+    let owner = observe::fresh(flow.requester, room).await?;
+    observe::preserved(&before, &owner)?;
+    flow.denied("start", ProtocolError::IllegalAction {})
+        .await?;
+    let waiting = flow.change("resume").await?;
+    require(
+        waiting.phase == Phase::Waiting {},
+        "separate Resume unpauses",
+    )?;
+    flow.change("start").await?;
+    require(
+        flow.native().await?.turn.is_some()
+            && flow.table.player(1)? == waiting.recipient.player_id.0,
+        "wire start reaches native actor",
+    )?;
+    flow.pending().await?;
+    let request = flow.request().await?;
+    let identity = request.outcome().identity();
+    require(request.acknowledge(identity), "exact fixture receipt")?;
+    observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
+    Ok(())
+}
+
+pub async fn subscribed(flow: &mut Flow<'_>) -> Result {
+    let room = flow.room()?;
+    wire::subscribe(flow.requester, room).await?;
+    let before = flow.native().await?;
+    for (kind, phase) in [("pause", Phase::Paused {}), ("resume", Phase::Waiting {})] {
+        wire::command(flow.requester, room, kind).await?;
+        let own = observe::update(flow.requester, ChangeKind::StateChanged).await?;
+        observe::ack(flow.requester, own.revision.0, None).await?;
+        let other = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
+        require(
+            own.phase == phase
+                && other.phase == phase
+                && own.revision == other.revision
+                && own.recipient.player_id != other.recipient.player_id,
+            "subscribed requester update precedes exact ACK, recipient projections stay distinct",
+        )?;
+    }
+    require(
+        flow.native().await?.revision == before.revision.checked_next()?.checked_next()?,
+        "two control revisions",
+    )
+}
+
+pub async fn live(flow: &mut Flow<'_>) -> Result {
+    let started = flow.change("start").await?;
+    let before = flow.native().await?;
+    tokio::time::pause();
+    tokio::time::advance(std::time::Duration::from_secs(7)).await;
+    tokio::time::resume();
+    let requested = flow.change("pause").await?;
+    let after = flow.native().await?;
+    require(
+        after.turn == before.turn && after.view == before.view && after.phase == before.phase,
+        "live wire Pause retains exact native turn/generation/hand/deadline/view",
+    )?;
+    observe::preserved(&started, &requested)?;
+    flow.denied("resume", ProtocolError::IllegalAction {})
+        .await?;
+    let pending = flow.pending().await?;
+    require(
+        pending.phase == Phase::Settling {},
+        "requested pause not effective before receipt",
+    )?;
+    let request = flow.request().await?;
+    flow.denied("resume", ProtocolError::SettlementPending {})
+        .await?;
+    let identity = request.outcome().identity();
+    require(
+        request.acknowledge(identity),
+        "exact receipt delivered once",
+    )?;
+    let committed = observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
+    require(
+        committed.phase == Phase::Paused {}
+            && committed.revision.0 == pending.revision.0.checked_next()?
+            && committed.settlement
+                == SettlementStatus::Committed {
+                    hand_id: identity.hand_id().into(),
+                },
+        "exact success activates pause once",
+    )?;
+    flow.empty()?;
+    flow.denied("start", ProtocolError::IllegalAction {})
+        .await?;
+    super::observe::refill().await;
+    let resumed = flow.change("resume").await?;
+    require(
+        resumed.phase == Phase::ResultDisplay {},
+        "only postcommit Resume unpauses",
+    )?;
+    Ok(())
+}
+
+pub async fn terminal(
+    socket: &mut socket::Socket,
+    snapshot: &openholdem_backend::protocol::dto::views::RoomSnapshot,
+) -> Result {
+    require(
+        matches!(socket::receive(socket).await?, ServerMessage::RoomClosed { room_id, incarnation_id, revision, .. } if room_id == snapshot.room_id && incarnation_id == snapshot.incarnation_id && revision == snapshot.revision),
+        "completion precedes matching terminal with no intervening frames",
+    )
+}
diff --git a/backend/tests/admin_wire/mod.rs b/backend/tests/admin_wire/mod.rs
new file mode 100644
index 0000000..f626bb3
--- /dev/null
+++ b/backend/tests/admin_wire/mod.rs
@@ -0,0 +1,128 @@
+use crate::{http::Http, rooms, socket, support::Table};
+use futures_util::FutureExt;
+use std::{panic::AssertUnwindSafe, time::Duration};
+
+mod lifecycle;
+mod observe;
+mod retry;
+mod scenario;
+mod security;
+
+type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
+const BOUND: Duration = Duration::from_secs(5);
+
+#[derive(Clone, Copy, Debug)]
+pub enum Scenario {
+    Between,
+    Subscribed,
+    Live,
+    RetryPause,
+    RetryCloseBefore,
+    RetryCloseAfter,
+    Authority,
+    Expiry,
+    Revoked,
+}
+
+#[derive(Default)]
+struct Owned {
+    table: Option<Table>,
+    sockets: Vec<socket::Socket>,
+    extra: Vec<socket::Socket>,
+}
+
+pub async fn exercise(scenario: Scenario) -> Result {
+    let clock = std::sync::Arc::new(security::Clock::new());
+    let (mut http, _) = {
+        let fixture = match scenario {
+            Scenario::Expiry => rooms::Fixture::with_clock(clock.clone()).await?,
+            Scenario::Between
+            | Scenario::Subscribed
+            | Scenario::Live
+            | Scenario::RetryPause
+            | Scenario::RetryCloseBefore
+            | Scenario::RetryCloseAfter
+            | Scenario::Authority
+            | Scenario::Revoked => rooms::Fixture::new().await?,
+        };
+        Http::start(fixture).await?
+    };
+    let mut owned = Owned::default();
+    let mut panic = None;
+    let result = match tokio::time::timeout(
+        Duration::from_secs(60),
+        AssertUnwindSafe(scenario::run(&mut http, &mut owned, (scenario, &clock))).catch_unwind(),
+    )
+    .await
+    {
+        Ok(Ok(result)) => result.map_err(|error| error.to_string()),
+        Ok(Err(payload)) => {
+            panic = Some(payload);
+            Err("admin wire scenario panicked".to_owned())
+        }
+        Err(error) => Err(error.to_string()),
+    };
+    let cleanup = owned.finish().await;
+    let shutdown = tokio::time::timeout(BOUND, http.close()).await;
+    let shutdown = match shutdown {
+        Ok(result) => result.map_err(|error| error.to_string()),
+        Err(error) => Err(error.to_string()),
+    };
+    drop(http);
+    if let Some(payload) = panic {
+        std::panic::resume_unwind(payload);
+    }
+    match (result, cleanup, shutdown) {
+        (Ok(()), Ok(()), Ok(())) => {
+            println!(
+                "authenticated wire Pause/Resume {scenario:?}: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim"
+            );
+            Ok(())
+        }
+        other => Err(format!("admin wire scenario/cleanup/shutdown: {other:?}").into()),
+    }
+}
+
+impl Owned {
+    async fn finish(mut self) -> std::result::Result<(), String> {
+        let mut errors = Vec::new();
+        self.sockets.append(&mut self.extra);
+        for socket in &mut self.sockets {
+            match tokio::time::timeout(BOUND, socket.close(None)).await {
+                Ok(
+                    Ok(())
+                    | Err(
+                        tokio_tungstenite::tungstenite::Error::AlreadyClosed
+                        | tokio_tungstenite::tungstenite::Error::ConnectionClosed,
+                    ),
+                ) => {}
+                other => errors.push(format!("socket close: {other:?}")),
+            }
+        }
+        drop(self.sockets);
+        if let Some(mut table) = self.table {
+            let owned_abort = !table.task.is_finished();
+            if owned_abort {
+                table.task.abort();
+            }
+            let joined = match tokio::time::timeout(BOUND, &mut table.task).await {
+                Ok(joined) => joined,
+                Err(error) => {
+                    errors.push(format!("actor join deadline: {error}"));
+                    table.task.abort();
+                    table.task.await
+                }
+            };
+            match joined {
+                Ok(Ok(())) => {}
+                Err(error) if error.is_cancelled() && owned_abort => {}
+                other => errors.push(format!("actor join: {other:?}")),
+            }
+        }
+        if errors.is_empty() {
+            Ok(())
+        } else {
+            Err(errors.join("; "))
+        }
+    }
+}
diff --git a/backend/tests/admin_wire/observe.rs b/backend/tests/admin_wire/observe.rs
new file mode 100644
index 0000000..3ce6b4b
--- /dev/null
+++ b/backend/tests/admin_wire/observe.rs
@@ -0,0 +1,84 @@
+use super::Result;
+use crate::{
+    socket,
+    wire::{self, require},
+};
+use openholdem_backend::{
+    engine::money::Revision,
+    protocol::{
+        dto::views::RoomSnapshot,
+        errors::ProtocolError,
+        events::{ChangeKind, CommandStatus, ServerMessage},
+    },
+    ws::RoomIdentity,
+};
+
+pub async fn ack(
+    socket: &mut socket::Socket,
+    revision: Revision,
+    error: Option<ProtocolError>,
+) -> Result {
+    let ServerMessage::CommandResult {
+        command_id,
+        revision: actual,
+        status,
+        ..
+    } = socket::receive(socket).await?
+    else {
+        return Err("expected CommandResult, not codec Error or implicit subscription".into());
+    };
+    require(
+        command_id.0.to_string() == "00000000-0000-0000-0000-000000000002" && actual.0 == revision,
+        "exact commandId/revision",
+    )?;
+    match (status, error) {
+        (CommandStatus::Accepted {}, None) => Ok(()),
+        (CommandStatus::Rejected { error: actual }, Some(expected)) if actual == expected => Ok(()),
+        other => Err(format!("unexpected command status: {other:?}").into()),
+    }
+}
+
+pub async fn update(socket: &mut socket::Socket, expected: ChangeKind) -> Result<RoomSnapshot> {
+    match socket::receive(socket).await? {
+        ServerMessage::RoomUpdated {
+            change_kind,
+            snapshot,
+            ..
+        } if change_kind == expected => Ok(snapshot),
+        other => Err(format!("expected {expected:?} publication, got {other:?}").into()),
+    }
+}
+
+pub async fn fresh(socket: &mut socket::Socket, room: RoomIdentity) -> Result<RoomSnapshot> {
+    wire::command(socket, room, "request_snapshot").await?;
+    let ServerMessage::RoomSnapshot { snapshot, .. } = socket::receive(socket).await? else {
+        return Err("snapshot must precede ACK with no implicit publication".into());
+    };
+    ack(socket, snapshot.revision.0, None).await?;
+    Ok(snapshot)
+}
+
+pub fn preserved(before: &RoomSnapshot, after: &RoomSnapshot) -> Result {
+    let mut normalized = after.clone();
+    normalized.revision = before.revision;
+    normalized.server_time = before.server_time;
+    normalized.phase = before.phase.clone();
+    normalized.settlement = before.settlement.clone();
+    if let (Some(original), Some(current)) = (&before.turn, &mut normalized.turn) {
+        require(
+            current.turn_id == original.turn_id && current.player_id == original.player_id,
+            "same wire action opportunity",
+        )?;
+        current.deadline = original.deadline;
+    }
+    require(
+        normalized == *before,
+        "all recipient/public data preserved except explicit phase/revision/status/time",
+    )
+}
+
+pub async fn refill() {
+    tokio::time::pause();
+    tokio::time::advance(std::time::Duration::from_millis(1_200)).await;
+    tokio::time::resume();
+}
diff --git a/backend/tests/admin_wire/retry.rs b/backend/tests/admin_wire/retry.rs
new file mode 100644
index 0000000..b4b2e7b
--- /dev/null
+++ b/backend/tests/admin_wire/retry.rs
@@ -0,0 +1,197 @@
+use super::{Result, Scenario, lifecycle, observe, scenario::Flow};
+use crate::wire::{self, require};
+use openholdem_backend::{
+    engine::outcome::PendingOutcome,
+    protocol::{
+        dto::views::{Phase, RoomSnapshot, SettlementStatus},
+        errors::ProtocolError,
+        events::ChangeKind,
+    },
+    ws::settlement_port::SettlementRequest,
+};
+
+pub async fn run(flow: &mut Flow<'_>, scenario: Scenario) -> Result {
+    if matches!(scenario, Scenario::RetryPause) {
+        flow.change("start").await?;
+        flow.pending().await?;
+        let prior = flow.request().await?;
+        let identity = prior.outcome().identity();
+        require(prior.acknowledge(identity), "prior committed fixture hand")?;
+        observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
+    }
+    let started = flow.change("start").await?;
+    let requested = flow.change("pause").await?;
+    observe::preserved(&started, &requested)?;
+    let mut pending = flow.pending().await?;
+    let original = flow.request().await?;
+    let saved = original.outcome().clone();
+    flow.denied("resume", ProtocolError::SettlementPending {})
+        .await?;
+    if matches!(scenario, Scenario::RetryCloseBefore) {
+        let closing = flow.change("close").await?;
+        observe::preserved(&pending, &closing)?;
+        pending = closing;
+        flow.denied("resume", ProtocolError::RoomUnavailable {})
+            .await?;
+    }
+    require(original.fail(), "explicit original failure delivered")?;
+    let mut failed = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
+    failed_state(&pending, &failed)?;
+    if matches!(scenario, Scenario::RetryCloseAfter) {
+        let closing = flow.change("close").await?;
+        observe::preserved(&failed, &closing)?;
+        failed = closing;
+    }
+    observe::refill().await;
+    let room = flow.room()?;
+    wire::command(flow.subscriber, room, "resume").await?;
+    observe::ack(
+        flow.subscriber,
+        failed.revision.0,
+        Some(ProtocolError::Forbidden {}),
+    )
+    .await?;
+    flow.empty()?;
+    let (request, resumed) = retry(flow, (&saved, &failed)).await?;
+    duplicate(flow, scenario).await?;
+    require(request.fail(), "second explicit failure")?;
+    let again = observe::update(flow.subscriber, ChangeKind::StateChanged).await?;
+    failed_state(&resumed, &again)?;
+    let (exact, _) = retry(flow, (&saved, &again)).await?;
+    duplicate(flow, scenario).await?;
+    let before_commit = flow.native().await?;
+    require(
+        exact.acknowledge(saved.identity()),
+        "exact owned receipt delivered once, not DB durability",
+    )?;
+    let completed = observe::update(flow.subscriber, ChangeKind::HandCompleted).await?;
+    require(
+        completed.phase == Phase::Paused {}
+            && completed.revision.0 == before_commit.revision.checked_next()?
+            && completed.settlement
+                == SettlementStatus::Committed {
+                    hand_id: saved.identity().hand_id().into(),
+                }
+            && completed
+                .last_result
+                .as_ref()
+                .is_some_and(|result| result.hand_id.0 == saved.identity().hand_id()),
+        "one exact completion retains pause and publishes only matching result",
+    )?;
+    finish(flow, (scenario, completed)).await
+}
+
+fn failed_state(before: &RoomSnapshot, failed: &RoomSnapshot) -> Result {
+    require(
+        failed.phase == Phase::PersistenceFailed {}
+            && failed.revision.0 == before.revision.0.checked_next()?
+            && failed.settlement
+                == SettlementStatus::Failed {
+                    hand_id: failed.hand_id.ok_or("failed hand")?,
+                },
+        "failure advances exactly one revision with paired failed status",
+    )?;
+    observe::preserved(before, failed)
+}
+
+async fn retry(
+    flow: &mut Flow<'_>,
+    saved: (&PendingOutcome, &RoomSnapshot),
+) -> Result<(SettlementRequest, RoomSnapshot)> {
+    observe::refill().await;
+    let resumed = flow.change("resume").await?;
+    require(
+        resumed.phase == Phase::Settling {}
+            && resumed.settlement
+                == SettlementStatus::Pending {
+                    hand_id: saved.0.identity().hand_id().into(),
+                },
+        "wire Resume queues storage without unpausing",
+    )?;
+    observe::preserved(saved.1, &resumed)?;
+    let request = flow.request().await?;
+    let outcome = request.outcome();
+    require(
+        outcome == saved.0
+            && outcome.identity() == saved.0.identity()
+            && outcome.canonical_payload() == saved.0.canonical_payload()
+            && outcome.identity().payload_hash() == saved.0.identity().payload_hash()
+            && outcome.start() == saved.0.start()
+            && outcome.results() == saved.0.results(),
+        "wire retry matches full independently saved original outcome, identity/bytes/hash/start/results",
+    )?;
+    flow.empty()?;
+    let room = flow.room()?;
+    let fresh = observe::fresh(flow.requester, room).await?;
+    require(
+        fresh.revision == resumed.revision
+            && fresh.phase == resumed.phase
+            && fresh.recipient.own_cards.len() == 2
+            && fresh.showdown_reveals.is_empty()
+            && resumed.showdown_reveals.is_empty()
+            && fresh
+                .recipient
+                .own_cards
+                .iter()
+                .all(|card| !resumed.recipient.own_cards.contains(card)),
+        "nonsubscriber sees only explicit fresh own-card projection, not implicit update or accounting",
+    )?;
+    Ok((request, resumed))
+}
+
+async fn duplicate(flow: &mut Flow<'_>, scenario: Scenario) -> Result {
+    observe::refill().await;
+    let error = match scenario {
+        Scenario::RetryPause => ProtocolError::SettlementPending {},
+        Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => ProtocolError::RoomUnavailable {},
+        Scenario::Between
+        | Scenario::Subscribed
+        | Scenario::Live
+        | Scenario::Authority
+        | Scenario::Expiry
+        | Scenario::Revoked => return Err("not a retry scenario".into()),
+    };
+    flow.denied("resume", error).await
+}
+
+async fn finish(flow: &mut Flow<'_>, input: (Scenario, RoomSnapshot)) -> Result {
+    match input.0 {
+        Scenario::RetryPause => {
+            flow.empty()?;
+            flow.denied("start", ProtocolError::IllegalAction {})
+                .await?;
+            observe::refill().await;
+            let resumed = flow.change("resume").await?;
+            require(
+                resumed.phase == Phase::ResultDisplay {},
+                "storage Resume did not remove pause; separate postcommit Resume does",
+            )?;
+        }
+        Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => {
+            lifecycle::terminal(flow.subscriber, &input.1).await?;
+            lifecycle::terminal(flow.requester, &input.1).await?;
+            require(
+                flow.table
+                    .members
+                    .iter()
+                    .all(|member| member.seat().is_err()),
+                "close releases membership only after exact completion",
+            )?;
+            require(
+                matches!(
+                    flow.table.settlements.try_recv(),
+                    Err(tokio::sync::mpsc::error::TryRecvError::Empty
+                        | tokio::sync::mpsc::error::TryRecvError::Disconnected)
+                ),
+                "terminal close leaves no extra settlement request",
+            )?;
+        }
+        Scenario::Between
+        | Scenario::Subscribed
+        | Scenario::Live
+        | Scenario::Authority
+        | Scenario::Expiry
+        | Scenario::Revoked => return Err("not a retry scenario".into()),
+    }
+    Ok(())
+}
diff --git a/backend/tests/admin_wire/scenario.rs b/backend/tests/admin_wire/scenario.rs
new file mode 100644
index 0000000..f7ff0ec
--- /dev/null
+++ b/backend/tests/admin_wire/scenario.rs
@@ -0,0 +1,135 @@
+use super::{Owned, Result, Scenario, lifecycle, observe, retry, security};
+use crate::{
+    http::Http,
+    socket,
+    support::Table,
+    wire::{self, require},
+};
+use openholdem_backend::{
+    engine::nlhe::view::PlayerView,
+    protocol::{dto::views::RoomSnapshot, errors::ProtocolError, events::ChangeKind},
+    ws::{RoomIdentity, commands::Snapshot, nlhe::NlheAdapter, settlement_port::SettlementRequest},
+};
+
+pub(super) struct Flow<'a> {
+    pub table: &'a mut Table,
+    pub requester: &'a mut socket::Socket,
+    pub subscriber: &'a mut socket::Socket,
+    pub extra: &'a mut Vec<socket::Socket>,
+}
+
+pub async fn run(
+    http: &mut Http,
+    owned: &mut Owned,
+    input: (Scenario, &security::Clock),
+) -> Result {
+    owned.table = Some(Table::new(&mut http.fixture, 2, 2).await?);
+    let table = owned.table.as_mut().ok_or("owned table")?;
+    owned
+        .sockets
+        .push(socket::connect(http.address, table.token(0)?).await?);
+    owned
+        .sockets
+        .push(socket::connect(http.address, table.token(1)?).await?);
+    let (requesters, subscribers) = owned.sockets.split_at_mut(1);
+    let mut flow = Flow {
+        table,
+        requester: requesters.first_mut().ok_or("requester")?,
+        subscriber: subscribers.first_mut().ok_or("subscriber")?,
+        extra: &mut owned.extra,
+    };
+    let room = flow.room()?;
+    wire::subscribe(flow.subscriber, room).await?;
+    match input.0 {
+        Scenario::Between => lifecycle::between(&mut flow).await?,
+        Scenario::Subscribed => lifecycle::subscribed(&mut flow).await?,
+        Scenario::Live => lifecycle::live(&mut flow).await?,
+        Scenario::RetryPause | Scenario::RetryCloseBefore | Scenario::RetryCloseAfter => {
+            retry::run(&mut flow, input.0).await?;
+        }
+        Scenario::Authority => security::authority(&mut flow, http).await?,
+        Scenario::Expiry => security::expiry(&mut flow, (http, input.1)).await?,
+        Scenario::Revoked => security::revoked(&mut flow).await?,
+    }
+    let (status, raw) = http.get(flow.table.tokens.last(), "/api/v1/rooms").await?;
+    let listing = crate::http::snapshot(status, serde_json::from_str(&raw)?)?;
+    let expected = if matches!(input.0, Scenario::Authority) {
+        2
+    } else {
+        1
+    };
+    require(
+        listing.rooms.len() == expected,
+        "room summaries after administration",
+    )
+}
+
+impl Flow<'_> {
+    pub fn room(&self) -> Result<RoomIdentity> {
+        Ok(self.table.member(0)?.identity())
+    }
+
+    pub async fn native(&self) -> Result<Snapshot<PlayerView>> {
+        Ok(self
+            .table
+            .handle
+            .snapshot::<NlheAdapter>(self.table.member(0)?)
+            .await?)
+    }
+
+    pub async fn change(&mut self, kind: &str) -> Result<RoomSnapshot> {
+        let revision = self.native().await?.revision.checked_next()?;
+        let room = self.room()?;
+        wire::command(self.requester, room, kind).await?;
+        observe::ack(self.requester, revision, None).await?;
+        let change = match kind {
+            "start" => ChangeKind::HandStarted,
+            _ => ChangeKind::StateChanged,
+        };
+        let view = observe::update(self.subscriber, change).await?;
+        require(
+            view.revision.0 == revision,
+            "publication matches accepted revision",
+        )?;
+        Ok(view)
+    }
+
+    pub async fn denied(&mut self, kind: &str, error: ProtocolError) -> Result {
+        let before = self.native().await?;
+        let room = self.room()?;
+        wire::command(self.requester, room, kind).await?;
+        observe::ack(self.requester, before.revision, Some(error)).await?;
+        let after = self.native().await?;
+        require(
+            before.revision == after.revision
+                && before.turn == after.turn
+                && before.view == after.view
+                && before.phase == after.phase,
+            "rejected wire command is mutation-free",
+        )?;
+        self.empty()
+    }
+
+    pub fn empty(&mut self) -> Result {
+        require(
+            matches!(
+                self.table.settlements.try_recv(),
+                Err(tokio::sync::mpsc::error::TryRecvError::Empty)
+            ),
+            "no extra settlement queued",
+        )
+    }
+
+    pub async fn request(&mut self) -> Result<SettlementRequest> {
+        Ok(
+            tokio::time::timeout(super::BOUND, self.table.settlements.recv())
+                .await?
+                .ok_or("settlement request")?,
+        )
+    }
+
+    pub async fn pending(&mut self) -> Result<RoomSnapshot> {
+        self.table.fold().await?;
+        observe::update(self.subscriber, ChangeKind::StateChanged).await
+    }
+}
diff --git a/backend/tests/admin_wire/security.rs b/backend/tests/admin_wire/security.rs
new file mode 100644
index 0000000..5a51e9d
--- /dev/null
+++ b/backend/tests/admin_wire/security.rs
@@ -0,0 +1,202 @@
+use super::{Result, observe, scenario::Flow};
+use crate::{
+    http::Http,
+    rooms, socket,
+    wire::{self, require},
+};
+use futures_util::StreamExt;
+use openholdem_backend::{
+    auth::{AuthError, Timestamp},
+    engine::ids::RoomId,
+    protocol::{errors::ProtocolError, events::ServerMessage},
+    ws::{RoomIdentity, commands::ActorError, nlhe::NlheAdapter},
+};
+use std::sync::atomic::{AtomicU64, Ordering};
+
+#[derive(Debug)]
+pub struct Clock(AtomicU64);
+
+impl Clock {
+    pub const fn new() -> Self {
+        Self(AtomicU64::new(1_000_000))
+    }
+}
+
+impl openholdem_backend::auth::Clock for Clock {
+    fn now(&self) -> std::result::Result<Timestamp, AuthError> {
+        Timestamp::new(self.0.load(Ordering::SeqCst))
+    }
+}
+
+pub async fn authority(flow: &mut Flow<'_>, http: &mut Http) -> Result {
+    let before = flow.native().await?;
+    let room = flow.room()?;
+    for kind in ["pause", "resume"] {
+        wire::command(flow.subscriber, room, kind).await?;
+        observe::ack(
+            flow.subscriber,
+            before.revision,
+            Some(ProtocolError::Forbidden {}),
+        )
+        .await?;
+    }
+    let foreign_token = http.fixture.guest().await?;
+    let creation = rooms::creation("Foreign", 2)?;
+    let foreign = http
+        .fixture
+        .registry
+        .create(http.fixture.context(&foreign_token), creation)
+        .await?;
+    for (identity, expected) in [
+        (
+            RoomIdentity {
+                incarnation_id: uuid::Uuid::from_u128(99),
+                ..room
+            },
+            ProtocolError::RoomUnavailable {},
+        ),
+        (foreign.handle.identity(), ProtocolError::Forbidden {}),
+        (
+            RoomIdentity {
+                room_id: RoomId::from_uuid(uuid::Uuid::from_u128(98)),
+                ..room
+            },
+            ProtocolError::RoomUnavailable {},
+        ),
+    ] {
+        for kind in ["pause", "resume"] {
+            observe::refill().await;
+            wire::command(flow.requester, identity, kind).await?;
+            boundary_error(flow.requester, &expected).await?;
+        }
+    }
+    for member in [flow.table.member(1)?, &foreign.handle] {
+        require(
+            matches!(
+                flow.table.handle.pause(member).await,
+                Err(ActorError::Forbidden)
+            ) && matches!(
+                flow.table.handle.resume(member).await,
+                Err(ActorError::Forbidden)
+            ),
+            "native nonadmin/foreign controls remain Forbidden",
+        )?;
+    }
+    let after = flow.native().await?;
+    require(
+        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
+        "wire and native authority denials leave room unchanged",
+    )?;
+    flow.empty()?;
+    Ok(())
+}
+
+async fn boundary_error(socket: &mut socket::Socket, expected: &ProtocolError) -> Result {
+    require(
+        matches!(socket::receive(socket).await?, ServerMessage::Error { error, .. } if error == *expected),
+        "exact foreign or released membership wire authority error",
+    )
+}
+
+pub async fn revoked(flow: &mut Flow<'_>) -> Result {
+    let room = flow.room()?;
+    flow.table
+        .handle
+        .depart_between_hands(flow.table.member(0)?)
+        .await?;
+    observe::update(
+        flow.subscriber,
+        openholdem_backend::protocol::events::ChangeKind::StateChanged,
+    )
+    .await?;
+    let before = flow
+        .table
+        .handle
+        .snapshot::<NlheAdapter>(flow.table.member(1)?)
+        .await?;
+    for kind in ["pause", "resume"] {
+        wire::command(flow.requester, room, kind).await?;
+        boundary_error(flow.requester, &ProtocolError::Forbidden {}).await?;
+    }
+    require(
+        matches!(
+            flow.table.handle.pause(flow.table.member(0)?).await,
+            Err(ActorError::Forbidden)
+        ) && matches!(
+            flow.table.handle.resume(flow.table.member(0)?).await,
+            Err(ActorError::Forbidden)
+        ),
+        "released admin membership cannot use native controls",
+    )?;
+    let after = flow
+        .table
+        .handle
+        .snapshot::<NlheAdapter>(flow.table.member(1)?)
+        .await?;
+    require(
+        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
+        "released wire membership denials preserve remaining actor state",
+    )?;
+    flow.empty()
+}
+
+pub async fn expiry(flow: &mut Flow<'_>, input: (&mut Http, &Clock)) -> Result {
+    let (http, clock) = input;
+    let room = flow.room()?;
+    flow.extra
+        .push(socket::connect(http.address, flow.table.token(0)?).await?);
+    clock.0.fetch_add(86_399, Ordering::SeqCst);
+    let token = http.fixture.guest().await?;
+    let member = http
+        .fixture
+        .registry
+        .join(http.fixture.context(&token), rooms::join(room))
+        .await?
+        .handle;
+    observe::update(
+        flow.subscriber,
+        openholdem_backend::protocol::events::ChangeKind::StateChanged,
+    )
+    .await?;
+    let before = flow.table.handle.snapshot::<NlheAdapter>(&member).await?;
+    clock.0.fetch_add(1, Ordering::SeqCst);
+    expired_control(flow.requester, (room, "pause")).await?;
+    expired_control(
+        flow.extra
+            .first_mut()
+            .ok_or("second expired admin socket")?,
+        (room, "resume"),
+    )
+    .await?;
+    require(
+        matches!(
+            flow.table.handle.pause(flow.table.member(0)?).await,
+            Err(ActorError::Forbidden)
+        ) && matches!(
+            flow.table.handle.resume(flow.table.member(0)?).await,
+            Err(ActorError::Forbidden)
+        ),
+        "expired admin native controls Forbidden",
+    )?;
+    let after = flow.table.handle.snapshot::<NlheAdapter>(&member).await?;
+    require(
+        before.revision == after.revision && before.view == after.view && before.turn == after.turn,
+        "expired wire controls cannot mutate actor or enqueue",
+    )?;
+    flow.empty()?;
+    flow.table.members.push(member);
+    flow.table.tokens.push(token);
+    Ok(())
+}
+
+async fn expired_control(socket: &mut socket::Socket, input: (RoomIdentity, &str)) -> Result {
+    wire::command(socket, input.0, input.1).await?;
+    let frame = tokio::time::timeout(super::BOUND, socket.next()).await?;
+    require(
+        matches!(
+            frame,
+            None | Some(Err(_) | Ok(tokio_tungstenite::tungstenite::Message::Close(_)))
+        ),
+        "expired authenticated socket closes without protected result or data",
+    )
+}
diff --git a/backend/tests/room_admin_wire.rs b/backend/tests/room_admin_wire.rs
new file mode 100644
index 0000000..ed3ab03
--- /dev/null
+++ b/backend/tests/room_admin_wire.rs
@@ -0,0 +1,60 @@
+#![doc = "Authenticated administration through the real WebSocket transport."]
+
+mod admin_wire;
+#[path = "support/database.rs"]
+mod database;
+#[path = "support/http_server.rs"]
+mod http;
+#[path = "support/room_fixture.rs"]
+mod rooms;
+#[path = "../examples/support/socket_transport.rs"]
+mod socket;
+#[path = "support/departure_fixture.rs"]
+mod support;
+#[path = "support/close_wire.rs"]
+mod wire;
+
+#[tokio::test]
+async fn authenticated_pause_blocks_start_until_separate_wire_resume() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Between).await
+}
+
+#[tokio::test]
+async fn subscribed_admin_receives_publication_before_control_ack() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Subscribed).await
+}
+
+#[tokio::test]
+async fn live_wire_pause_retains_exact_turn_deadline_until_matching_commit() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Live).await
+}
+
+#[tokio::test]
+async fn failed_wire_resume_retries_identical_outcome_without_unpausing() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::RetryPause).await
+}
+
+#[tokio::test]
+async fn wire_retry_preserves_close_requested_before_failure() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::RetryCloseBefore).await
+}
+
+#[tokio::test]
+async fn wire_retry_preserves_close_requested_after_failure() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::RetryCloseAfter).await
+}
+
+#[tokio::test]
+async fn nonadmin_and_foreign_wire_controls_preserve_authoritative_state() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Authority).await
+}
+
+#[tokio::test]
+async fn expired_authenticated_wire_controls_preserve_actor_and_queue() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Expiry).await
+}
+
+#[tokio::test]
+async fn revoked_membership_cannot_administer_via_wire_or_native_handles() -> rooms::TestResult {
+    admin_wire::exercise(admin_wire::Scenario::Revoked).await
+}
END UTC=2026-10-28T13:39:21.3504035Z EXIT=0 SECONDS=0.479036
G2 full staged diff emitted; whitespace and added-line credential scan PASS; await separate inspected commit invocation
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:39:30.1626136Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:30.2559966Z EXIT=0 SECONDS=0.093383
G2 staged precommit exact set PASS (7 paths)
START UTC=2026-10-28T13:39:30.2739874Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:30.3563393Z EXIT=0 SECONDS=0.0823519
START UTC=2026-10-28T13:39:30.3573403Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks -c trailer.ifexists=addIfDifferent commit -m test(ws): verify authenticated pause and resume flows --trailer Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
[master ffc0d5a] test(ws): verify authenticated pause and resume flows
 7 files changed, 930 insertions(+)
 create mode 100644 backend/tests/admin_wire/lifecycle.rs
 create mode 100644 backend/tests/admin_wire/mod.rs
 create mode 100644 backend/tests/admin_wire/observe.rs
 create mode 100644 backend/tests/admin_wire/retry.rs
 create mode 100644 backend/tests/admin_wire/scenario.rs
 create mode 100644 backend/tests/admin_wire/security.rs
 create mode 100644 backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:30.9280817Z EXIT=0 SECONDS=0.5707414
START UTC=2026-10-28T13:39:30.9300830Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
ffc0d5aa9e3eb945ffc36ec8e7e4295c8fe80dc1
END UTC=2026-10-28T13:39:31.0099631Z EXIT=0 SECONDS=0.0798801
START UTC=2026-10-28T13:39:31.0119646Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff-tree --no-commit-id --name-only -r HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:31.1060472Z EXIT=0 SECONDS=0.0940826
G2 committed exact set PASS (7 paths)
START UTC=2026-10-28T13:39:31.1080491Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:31.1871554Z EXIT=0 SECONDS=0.0791063
START UTC=2026-10-28T13:39:31.1911587Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --error-unmatch -- backend/tests/room_admin_wire.rs backend/tests/admin_wire/mod.rs backend/tests/admin_wire/observe.rs backend/tests/admin_wire/scenario.rs backend/tests/admin_wire/lifecycle.rs backend/tests/admin_wire/retry.rs backend/tests/admin_wire/security.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:39:31.2870992Z EXIT=0 SECONDS=0.0959405
START UTC=2026-10-28T13:39:31.2891034Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -1 --format=%an <%ae>|%cn <%ce>%n%B
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
Atlas <atlas@local.invalid>|Atlas <atlas@local.invalid>
test(ws): verify authenticated pause and resume flows

Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>

END UTC=2026-10-28T13:39:31.3746205Z EXIT=0 SECONDS=0.0855171
START UTC=2026-10-28T13:39:31.3840594Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD^{tree}
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
aaa4bea4b7c2f12da63f90bbf8296134c9c3960a
END UTC=2026-10-28T13:39:31.4634124Z EXIT=0 SECONDS=0.079353
START UTC=2026-10-28T13:39:31.4644161Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks archive --format=zip --output=C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-2.zip HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:39:31.8057005Z EXIT=0 SECONDS=0.3412844
START UTC=2026-10-28T13:39:32.2982393Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-tree -r --name-only HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
.cargo/config.toml
.gitattributes
.gitignore
.node-version
.nvmrc
.omo/notepads/openholdem-platform/development-resumed.md
.omo/notepads/openholdem-platform/task19-final-audit.md
.omo/notepads/openholdem-platform/task19-final-gate.md
.omo/notepads/openholdem-platform/task19-poison-fix.md
.omo/notepads/openholdem-platform/task19b-boundaries.md
.omo/notepads/openholdem-platform/task19b-discovery.md
.omo/notepads/openholdem-platform/task19b-live.md
.omo/notepads/openholdem-platform/task19b-mutations.md
.omo/notepads/openholdem-platform/task19b-parent-qa.md
.omo/notepads/openholdem-platform/task19b-runtime.md
.omo/notepads/openholdem-platform/task19c-resumed.md
.omo/notepads/openholdem-platform/task19c44-audit.md
.omo/notepads/openholdem-platform/task19c44-parent-qa.md
.omo/notepads/openholdem-platform/task20a-parent-gate.md
.omo/notepads/openholdem-platform/task20a-pause-resume.md
.omo/notepads/openholdem-platform/task20a-review.md
.omo/notepads/openholdem-platform/task20b1-authority.md
.omo/notepads/openholdem-platform/task20b1-parent-gate.md
.omo/notepads/openholdem-platform/task20b1-review.md
.omo/notepads/openholdem-platform/task20b2-format.md
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md
.omo/notepads/openholdem-platform/task20b2a-recovery.md
.omo/notepads/openholdem-platform/task20b2a-review.md
.omo/notepads/openholdem-platform/task20b2a-surface.md
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md
.omo/notepads/openholdem-platform/task20b2b-production.md
.omo/notepads/openholdem-platform/task20b2b-review.md
.omo/notepads/openholdem-platform/task20c-architecture.md
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md
.omo/notepads/openholdem-platform/task20c0-engine-release.md
.omo/notepads/openholdem-platform/task20c0-parent-gate.md
.omo/notepads/openholdem-platform/task20c0-review.md
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md
.omo/notepads/openholdem-platform/task20c1-actor-departure.md
.omo/notepads/openholdem-platform/task20c1-expiry-race.md
.omo/notepads/openholdem-platform/task20c1-parent-gate.md
.omo/notepads/openholdem-platform/task20c1-parent-progress.md
.omo/notepads/openholdem-platform/task20c1-review.md
.omo/notepads/openholdem-platform/task20c2-final-qa.md
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md
.omo/notepads/openholdem-platform/task20c2-gate-final.md
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md
.omo/notepads/openholdem-platform/task20c2-intentional-close.md
.omo/notepads/openholdem-platform/task20c2-product-landing.md
.omo/notepads/openholdem-platform/task20c2-progress-complete.md
.omo/notepads/openholdem-platform/task20c2-progress-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md
.omo/notepads/openholdem-platform/task20c2-review.md
.omo/notepads/openholdem-platform/task20c3-architecture.md
.omo/notepads/openholdem-platform/task20c3-contract.md
.omo/notepads/openholdem-platform/task20c3-core.md
.omo/notepads/openholdem-platform/task20c3-delivery.md
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md
.omo/notepads/openholdem-platform/task20c3-run3-gate.md
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md
.omo/notepads/openholdem-platform/task20c3-run4-gate.md
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md
.omo/notepads/openholdem-platform/task20c3-run4.md
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md
.omo/notepads/openholdem-platform/task44-resumed.md
.omo/plans/openholdem-platform.md
backend/Cargo.lock
backend/Cargo.toml
backend/examples/export_chip_fixtures.rs
backend/examples/export_protocol.rs
backend/examples/room_admin_consumer.rs
backend/examples/room_close_consumer.rs
backend/examples/room_departure_consumer.rs
backend/examples/room_http_consumer.rs
backend/examples/room_release_consumer.rs
backend/examples/room_settings_actor_consumer.rs
backend/examples/room_settings_service_consumer.rs
backend/examples/room_settlement_failure_consumer.rs
backend/examples/room_settlement_failure_native_consumer.rs
backend/examples/runtime_consumer.rs
backend/examples/support/admin_socket.rs
backend/examples/support/lobby_socket.rs
backend/examples/support/settings_scenario.rs
backend/examples/support/settings_service_scenario.rs
backend/examples/support/socket_transport.rs
backend/migrations/0001_identity_and_results.sql
backend/src/api/auth.rs
backend/src/api/error.rs
backend/src/api/headers.rs
backend/src/api/mod.rs
backend/src/api/room_mutations.rs
backend/src/api/room_mutations/input.rs
backend/src/api/rooms.rs
backend/src/api/session.rs
backend/src/api/stats.rs
backend/src/auth/clock.rs
backend/src/auth/csrf.rs
backend/src/auth/error.rs
backend/src/auth/leases.rs
backend/src/auth/lifecycle_tests.rs
backend/src/auth/limits.rs
backend/src/auth/mod.rs
backend/src/auth/mutations.rs
backend/src/auth/password_worker_tests.rs
backend/src/auth/passwords.rs
backend/src/auth/principal.rs
backend/src/auth/service.rs
backend/src/auth/sessions.rs
backend/src/auth/store.rs
backend/src/auth/store_tests.rs
backend/src/auth/supervisor.rs
backend/src/auth/tokens.rs
backend/src/chip_service.rs
backend/src/config.rs
backend/src/db/connection.rs
backend/src/db/hands.rs
backend/src/db/mod.rs
backend/src/db/persistence.rs
backend/src/db/persistence/transaction.rs
backend/src/db/persistence/writer.rs
backend/src/db/stats.rs
backend/src/engine/bounds.rs
backend/src/engine/cards.rs
backend/src/engine/chips/README.md
backend/src/engine/chips/cache.rs
backend/src/engine/chips/cache_tests.rs
backend/src/engine/chips/change.rs
backend/src/engine/chips/config.rs
backend/src/engine/chips/denominations.rs
backend/src/engine/chips/error.rs
backend/src/engine/chips/inventory.rs
backend/src/engine/chips/lease.rs
backend/src/engine/chips/mod.rs
backend/src/engine/errors.rs
backend/src/engine/ids.rs
backend/src/engine/lifecycle.rs
backend/src/engine/mod.rs
backend/src/engine/money.rs
backend/src/engine/nlhe/betting.rs
backend/src/engine/nlhe/betting/action.rs
backend/src/engine/nlhe/betting/legal.rs
backend/src/engine/nlhe/betting/round.rs
backend/src/engine/nlhe/deal.rs
backend/src/engine/nlhe/deal_tests.rs
backend/src/engine/nlhe/deck.rs
backend/src/engine/nlhe/evaluator.rs
backend/src/engine/nlhe/mod.rs
backend/src/engine/nlhe/pots.rs
backend/src/engine/nlhe/seating.rs
backend/src/engine/nlhe/settlement.rs
backend/src/engine/nlhe/settlement/awards.rs
backend/src/engine/nlhe/state.rs
backend/src/engine/nlhe/state/completion.rs
backend/src/engine/nlhe/state/hand.rs
backend/src/engine/nlhe/view.rs
backend/src/engine/nlhe/view/result.rs
backend/src/engine/nlhe/view/types.rs
backend/src/engine/outcome.rs
backend/src/engine/participants.rs
backend/src/engine/settlement.rs
backend/src/engine/traits.rs
backend/src/engine/types.rs
backend/src/lib.rs
backend/src/main.rs
backend/src/protocol/README.md
backend/src/protocol/adapter.rs
backend/src/protocol/dto.rs
backend/src/protocol/dto/counts.rs
backend/src/protocol/dto/lobby.rs
backend/src/protocol/dto/rest.rs
backend/src/protocol/dto/scalars.rs
backend/src/protocol/dto/settings.rs
backend/src/protocol/dto/views.rs
backend/src/protocol/errors.rs
backend/src/protocol/events.rs
backend/src/protocol/export.rs
backend/src/protocol/export/fixtures.rs
backend/src/protocol/export/fixtures/requests.rs
backend/src/protocol/mod.rs
backend/src/protocol/nlhe.rs
backend/src/protocol/nlhe/values.rs
backend/src/protocol/shape.rs
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure.rs
backend/src/ws/actor_departure_auth_tests.rs
backend/src/ws/actor_departure_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_members.rs
backend/src/ws/actor_settings.rs
backend/src/ws/actor_settings_tests.rs
backend/src/ws/actor_settlement.rs
backend/src/ws/actor_settlement_edges_tests.rs
backend/src/ws/actor_settlement_retry_tests.rs
backend/src/ws/actor_settlement_tests.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_transport.rs
backend/src/ws/admin.rs
backend/src/ws/admission.rs
backend/src/ws/clock.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/connection.rs
backend/src/ws/connection/activity.rs
backend/src/ws/creation.rs
backend/src/ws/delivery.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/src/ws/delivery_tests.rs
backend/src/ws/game.rs
backend/src/ws/handle.rs
backend/src/ws/handler.rs
backend/src/ws/limit_tests.rs
backend/src/ws/limits.rs
backend/src/ws/lobby.rs
backend/src/ws/lobby/tests.rs
backend/src/ws/lobby_live.rs
backend/src/ws/lobby_live/poison_tests.rs
backend/src/ws/lobby_live/producer.rs
backend/src/ws/lobby_live/tests.rs
backend/src/ws/lobby_parts.rs
backend/src/ws/mailbox.rs
backend/src/ws/mailbox_settings.rs
backend/src/ws/mod.rs
backend/src/ws/nlhe.rs
backend/src/ws/nlhe_transport.rs
backend/src/ws/outbound.rs
backend/src/ws/outbound_size_tests.rs
backend/src/ws/outbound_tests.rs
backend/src/ws/ownership.rs
backend/src/ws/prepared_settings.rs
backend/src/ws/presence.rs
backend/src/ws/registry.rs
backend/src/ws/runtime.rs
backend/src/ws/runtime/failure_tests.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/runtime/settings.rs
backend/src/ws/runtime/settings_tests.rs
backend/src/ws/settings.rs
backend/src/ws/settlement_port.rs
backend/src/ws/socket_budget.rs
backend/src/ws/socket_budget_tests.rs
backend/src/ws/transport.rs
backend/tests/action_bounds.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/auth_api.rs
backend/tests/auth_api/interruption.rs
backend/tests/auth_api/security.rs
backend/tests/auth_limits.rs
backend/tests/auth_passwords.rs
backend/tests/auth_policy.rs
backend/tests/auth_rotation.rs
backend/tests/auth_security.rs
backend/tests/betting_rounds.rs
backend/tests/betting_rounds/boundaries.rs
backend/tests/betting_rounds/edges.rs
backend/tests/betting_rounds/inventory.rs
backend/tests/betting_rounds/properties.rs
backend/tests/betting_support/mod.rs
backend/tests/cards_rng.rs
backend/tests/chip_bounds.rs
backend/tests/chip_cache.rs
backend/tests/chip_change.rs
backend/tests/chip_config.rs
backend/tests/chip_inventory.rs
backend/tests/chip_math.rs
backend/tests/chip_service.rs
backend/tests/completed_results.rs
backend/tests/completed_results/coordinator.rs
backend/tests/completed_results/edges.rs
backend/tests/custom_solver_actor.rs
backend/tests/database_constraints.rs
backend/tests/database_integrity.rs
backend/tests/database_schema.rs
backend/tests/domain_types.rs
backend/tests/engine_contract.rs
backend/tests/foundation.rs
backend/tests/hand_evaluation.rs
backend/tests/hand_lifecycle.rs
backend/tests/hand_lifecycle/failures.rs
backend/tests/hand_lifecycle/fixtures.rs
backend/tests/hand_lifecycle/inventory.rs
backend/tests/lobby_api.rs
backend/tests/lobby_counts.rs
backend/tests/lobby_live.rs
backend/tests/lobby_live/backpressure.rs
backend/tests/lobby_live/fifo.rs
backend/tests/lobby_live/phases.rs
backend/tests/lobby_live/recovery.rs
backend/tests/lobby_live/security.rs
backend/tests/lobby_live/wire.rs
backend/tests/lobby_parts.rs
backend/tests/lobby_parts_edges.rs
backend/tests/lobby_wire.rs
backend/tests/participant_snapshot.rs
backend/tests/pending_outcome.rs
backend/tests/pot_settlement.rs
backend/tests/pot_settlement/edges.rs
backend/tests/pot_settlement/inventory.rs
backend/tests/pot_settlement/properties.rs
backend/tests/pot_settlement/support.rs
backend/tests/projection_seat_ownership.rs
backend/tests/protocol_boundaries.rs
backend/tests/protocol_contract.rs
backend/tests/room_actor.rs
backend/tests/room_admin.rs
backend/tests/room_admin_wire.rs
backend/tests/room_admission.rs
backend/tests/room_cancellation.rs
backend/tests/room_close.rs
backend/tests/room_departure.rs
backend/tests/room_mutations/policy.rs
backend/tests/room_mutations/scenarios.rs
backend/tests/room_mutations/security.rs
backend/tests/room_release.rs
backend/tests/room_settings.rs
backend/tests/room_settings_service.rs
backend/tests/room_settings_updates.rs
backend/tests/room_settlement_failure.rs
backend/tests/room_settlement_failure_native.rs
backend/tests/runtime/fixture.rs
backend/tests/runtime/settings_authority.rs
backend/tests/runtime/settings_lease.rs
backend/tests/runtime/settings_modes.rs
backend/tests/runtime/settings_worker.rs
backend/tests/runtime_lifetime.rs
backend/tests/runtime_limits.rs
backend/tests/runtime_rooms.rs
backend/tests/seat_positions.rs
backend/tests/settlement_failure_native/controls.rs
backend/tests/settlement_failure_native/flow.rs
backend/tests/settlement_failure_native/mod.rs
backend/tests/settlement_failure_native/outcome.rs
backend/tests/settlement_failure_native/scenarios.rs
backend/tests/settlement_failure_wire/checks.rs
backend/tests/settlement_failure_wire/mod.rs
backend/tests/settlement_failure_wire/observations.rs
backend/tests/settlement_failure_wire/opening.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/settlement_failure_wire/transitions.rs
backend/tests/solver_cancellation.rs
backend/tests/solver_constructor.rs
backend/tests/solver_leases.rs
backend/tests/state_masking.rs
backend/tests/state_masking/edges.rs
backend/tests/state_masking/support.rs
backend/tests/support/actor_boundaries.rs
backend/tests/support/actor_fake.rs
backend/tests/support/actor_fixture.rs
backend/tests/support/actor_mailbox.rs
backend/tests/support/actor_settlement.rs
backend/tests/support/adapter_contract.rs
backend/tests/support/admin_edges.rs
backend/tests/support/auth.rs
backend/tests/support/auth_api.rs
backend/tests/support/auth_recovery.rs
backend/tests/support/award_contract.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_immediate.rs
backend/tests/support/close_progress.rs
backend/tests/support/close_wire.rs
backend/tests/support/completions.rs
backend/tests/support/database.rs
backend/tests/support/departure_edges.rs
backend/tests/support/departure_fixture.rs
backend/tests/support/departure_scenario.rs
backend/tests/support/departure_wire.rs
backend/tests/support/engine.rs
backend/tests/support/http_server.rs
backend/tests/support/lobby_actor.rs
backend/tests/support/lobby_http.rs
backend/tests/support/lobby_parts.rs
backend/tests/support/rejection_contract.rs
backend/tests/support/release_custom.rs
backend/tests/support/release_fixture.rs
backend/tests/support/room_edges.rs
backend/tests/support/room_fixture.rs
backend/tests/support/room_races.rs
backend/tests/support/rooms.rs
backend/tests/support/settings_edges.rs
backend/tests/support/settings_generic.rs
backend/tests/support/settings_mailbox.rs
backend/tests/ws_idle.rs
backend/tests/ws_idle/blocked.rs
backend/tests/ws_idle/capacity.rs
backend/tests/ws_idle/expiry.rs
backend/tests/ws_idle/fatal_storage.rs
backend/tests/ws_idle/probe.rs
backend/tests/ws_idle/rotation.rs
backend/tests/ws_idle/storage_failure.rs
backend/tests/ws_security.rs
backend/tests/ws_security/backpressure.rs
backend/tests/ws_security/handshake.rs
backend/tests/ws_security/hostile.rs
backend/tests/ws_security/interruption.rs
backend/tests/ws_security/ordering.rs
backend/tests/ws_security/raw.rs
backend/tests/ws_security/support.rs
backend/tests/ws_security/wire.rs
biome.json
clippy.toml
e2e/chip-preview.spec.ts
e2e/foundation.spec.ts
e2e/tsconfig.json
frontend/.npmrc
frontend/index.html
frontend/package-lock.json
frontend/package.json
frontend/playwright.config.ts
frontend/src/config.ts
frontend/src/foundation.test.ts
frontend/src/main.tsx
frontend/src/types/generated/.gitattributes
frontend/src/types/generated/biome.json
frontend/src/types/generated/client.schema.json
frontend/src/types/generated/fixtures.json
frontend/src/types/generated/protocol.ts
frontend/src/types/generated/rest-request.schema.json
frontend/src/types/generated/rest-response.schema.json
frontend/src/types/generated/server.schema.json
frontend/src/types/lobby-isolation.test.ts
frontend/src/types/lobby-test-support.ts
frontend/src/types/lobby-wire.test.ts
frontend/src/types/lobby.test.ts
frontend/src/types/lobby.ts
frontend/src/types/protocol-views.test.ts
frontend/src/types/protocol.test.ts
frontend/src/types/protocol.ts
frontend/src/utils/README.md
frontend/src/utils/change.property.test.ts
frontend/src/utils/change.ts
frontend/src/utils/chip-config.test.ts
frontend/src/utils/chip-preview-engine.test.ts
frontend/src/utils/chip-preview-engine.ts
frontend/src/utils/chip-preview-protocol.ts
frontend/src/utils/chip-preview.browser.ts
frontend/src/utils/chip-preview.ts
frontend/src/utils/chip-preview.worker.ts
frontend/src/utils/chips.test.ts
frontend/src/utils/chips.ts
frontend/src/utils/fixtures/biome.json
frontend/src/utils/fixtures/chips.json
frontend/src/utils/money.ts
frontend/tsconfig.json
frontend/vite.config.ts
frontend/vitest.config.ts
rust-toolchain.toml
rustfmt.toml
END UTC=2026-10-28T13:39:32.5770298Z EXIT=0 SECONDS=0.2787905
G2 archive HEAD inventory exact set PASS (471 paths)
.cargo/config.toml|18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF
.gitattributes|D60F352D0DB1404C70AFB4BB8B2CA3FD1C610572AA40720E8A0B7BAA7885418C
.gitignore|0F9C016490CF73671AE56BFFDB01FEA63C63C6B1C5505A882C392DB9244B3DA2
.node-version|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.nvmrc|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.omo/notepads/openholdem-platform/development-resumed.md|26819B9D8B9E65210011ECAF3E6E6351C1AF24D9B104E871996E60ACCFC8684D
.omo/notepads/openholdem-platform/task19b-boundaries.md|037AC4CDEA29EEAFFAA2E42BA572979958C671617204248595EF1CEEE2933D80
.omo/notepads/openholdem-platform/task19b-discovery.md|93C32E9D6C3697B1417CF5F6B5FA0F015870A06079AC060E94F56FDAC3622171
.omo/notepads/openholdem-platform/task19b-live.md|B43F7BBC68464605C285FF55533F7C191A4DC0167AF835A57E4D7699540520E8
.omo/notepads/openholdem-platform/task19b-mutations.md|66E315402983B69006A68EE68A76558C859B3E48F1D7CE25DB30E90DC5D717CB
.omo/notepads/openholdem-platform/task19b-parent-qa.md|A3AFFD662C14A4E06E6D769A6CB49BE8BC08EED448A732BBDD2EC5DFE5B0A88C
.omo/notepads/openholdem-platform/task19b-runtime.md|5DA3197637B5CB06F94D473031187BFDEDC0334E83C333B0FC8DCA66CDA6B321
.omo/notepads/openholdem-platform/task19c44-audit.md|1EFFD2A83E080060607EA3D3A13066D4AE04E730396A305E793C428B4ACEC764
.omo/notepads/openholdem-platform/task19c44-parent-qa.md|0A07809E7BEE6A4CDDFF1439877062FDFF4EFEF7BA3AA0A1A97C3C9AE067FBB7
.omo/notepads/openholdem-platform/task19c-resumed.md|E42D621EF24E6517892FF3C48D76DEA2847334E59909FC91E6FBF74EC7330433
.omo/notepads/openholdem-platform/task19-final-audit.md|1AA779D1E5280D5A46AC1FDC70C20F75F8DFB6A6FBD7768197CE744812EE5414
.omo/notepads/openholdem-platform/task19-final-gate.md|E76C498EAF8C8F8002DCB4E4FADCF84A3E5DB61B7227DE099737865AD3C2CF7A
.omo/notepads/openholdem-platform/task19-poison-fix.md|8E711BCB013B8304AC18B6999DD5D5D2C277362B4A05823B3816CA123E014830
.omo/notepads/openholdem-platform/task20a-parent-gate.md|8B6D92788633DBEC6DB12F960AE0E84B4EAAF063B7693ED04DBE1773D5142527
.omo/notepads/openholdem-platform/task20a-pause-resume.md|3F61125314052BBB614E3DA89E8D5836BE1502F7CAE2ED7F72BFB1747BA15DED
.omo/notepads/openholdem-platform/task20a-review.md|472E1A0D7CC72FB6F87AD34C20C919562DF6EE7681EA5C70E96D679C492DCFD6
.omo/notepads/openholdem-platform/task20b1-authority.md|73CD133D8740A9D596A57AF665878ABEA6574F1B649F8A5E799257956E97AAE4
.omo/notepads/openholdem-platform/task20b1-parent-gate.md|A3A546A3F08CF7800616B86E36AD2925D05DD0A56654F13384723913708B8C04
.omo/notepads/openholdem-platform/task20b1-review.md|4FA1C40D705851829E9F82DA0C7C1361425BA77EBF5162FC4249EDF4E1AC71BC
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md|04770C8FE9D1BBB0F9499773771AEBD6ADED79B284201CD2C231656409B62F09
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md|1CBBA8E5D790B828D1E6F257097F85B92B270035E5D4C69A8142691EFD8DD172
.omo/notepads/openholdem-platform/task20b2a-recovery.md|13C12689CB5189B040A1C5AD90BD701DF926DACBF93A2829D2E153830B78B52B
.omo/notepads/openholdem-platform/task20b2a-review.md|205BDB63EDA1DC624CC426AF4EC63D7D889F9B05BE4EE9FC417AA90F2CD0C5DF
.omo/notepads/openholdem-platform/task20b2a-surface.md|194AF4DCAC2FB8D0028A0BFABB8544E6EE55A23ED44D104186398625BBABAD05
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md|469580A951681D751D5B7BA27F508266C30F7BC2091A196CD8E9B443C6B891B4
.omo/notepads/openholdem-platform/task20b2b-production.md|5FC8ED67F8F94ABE4695A2962900611B0C832AEF22B2B744BC8258AEAC369217
.omo/notepads/openholdem-platform/task20b2b-review.md|A65B52EAFCF6B409501BE422B615904E6398906B1E54F634350088FC8E9E19DB
.omo/notepads/openholdem-platform/task20b2-format.md|56866B0CDCE99140405FC412E69DD1FFF28DF4924E2875C62DA50BF71BC43E6C
.omo/notepads/openholdem-platform/task20c0-engine-release.md|DBE89B274B9C65BBEB28D8305B6A257ED77B68D24E1AD4E2615A05BE2DABFB25
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md|BC7DC3E99A731D7B2551297481A78A84A65E14A030045F788B18716456A6354D
.omo/notepads/openholdem-platform/task20c0-parent-gate.md|BC76B29D5B7A7996313B2B6EB1D7A52B16B9D645B70B29E2D8F820C87574BF94
.omo/notepads/openholdem-platform/task20c0-review.md|2FF25058F472C70FECBE5E5D762012F0DE2C4720E474FE1C4DAAEF9FA037E4AE
.omo/notepads/openholdem-platform/task20c1-actor-departure.md|847827C6D1288F30E04DAF1676D00A45D46D8BE237EADF0A6CFBDD219A464CD5
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md|3793E706B5F44919C4DDDA7FC754FF5E503528DCB6A0D82303B7FD7CC523CD56
.omo/notepads/openholdem-platform/task20c1-expiry-race.md|EE02D6BB585813455B71C4ED3DB1C1458432211D0DC2E8EDC8DF3506D98FB408
.omo/notepads/openholdem-platform/task20c1-parent-gate.md|D963CF55FF02AD17D4DF0A8AB2F20934F1A59BCDBB5D69BF674356814B0536C2
.omo/notepads/openholdem-platform/task20c1-parent-progress.md|D415DE9579FAF24ECDFA2ADC8D1FB69A23D4F4F92A5ECFE16BC9E755E921BBBE
.omo/notepads/openholdem-platform/task20c1-review.md|B13EA53A302739F13B86EF11A0F4CB0ED0F82DD0E3D937529CBDE5F52C8B53F5
.omo/notepads/openholdem-platform/task20c2-final-qa.md|322B527754F0F2EA33F0FBB07C2277883083A4250257C4692484E3EDD4CB06CC
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md|5FA57204913E10A6041E2D507348F6171F4491E922BF00DD183789B188EEB396
.omo/notepads/openholdem-platform/task20c2-gate-final.md|B0EF4C6B83CD68A23F2556F0D81524732A42851742477595DD62951A544A373B
.omo/notepads/openholdem-platform/task20c2-intentional-close.md|B3FC9A8EB20283DECF6288ED2767BF74AA32DEF466BF3F11678CE33564866576
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md|5968F63BE65F0453529EC393190C80C80BA8233A9FB5B6A0DBD8B73E1CA543E2
.omo/notepads/openholdem-platform/task20c2-product-landing.md|399053E9FC644BD60A87390D7E8DE3054FB57498A84E60A5FFF9C0330A62525F
.omo/notepads/openholdem-platform/task20c2-progress-complete.md|F34055D239176CB2DF70903FA2A3D962D40B6A586CF115E23E3FF5081BF20101
.omo/notepads/openholdem-platform/task20c2-progress-fix.md|23A2C1BD138C2BCA4F7FA58C8AFC1771225847BD545A36C7F2C786E18D60CAAA
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md|A6D829AE069175BCAD1D72843B149AB42E02EC472F7425A6E67A3D068BC18635
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md|0646780B583B29E193F9393078D4A0C19791FC213AE53437FFE7C31AA3FBB066
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md|22D431C24D13CFC9EF7A1D64BDDBDD96675523EFE3C2B1EE75CCF02989A44C45
.omo/notepads/openholdem-platform/task20c2-review.md|29273D708129ABC5A39D4EAF26F84F327906FF97E12EDF922A844861AE77684B
.omo/notepads/openholdem-platform/task20c3-architecture.md|0421061527039512BDB0A80CE55DB22405D83E43C03FF60F32304A1CC57D7A86
.omo/notepads/openholdem-platform/task20c3-contract.md|3122117F5DF87DC053A1EC38F12A83F89F6D90DFBDC1C974DE3133016D3C9507
.omo/notepads/openholdem-platform/task20c3-core.md|0C7367F18295241908E5665222FBD4DE998EA93B199591B116144C40AE18CF37
.omo/notepads/openholdem-platform/task20c3-delivery.md|07399D313D6041A5566AC2E7E423A6DF3A23E9081762B9932B4969C5A7FC7219
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md|5883067081EC43DC5E2F8EC1590E32991ABC00889F6B515C4F1BA50EA60A7A01
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md|38493AB213E275F9D0286C055FCC1E88AC0CE7544ADC24DB8E5AF18C568507E0
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md|FACA791FCE79EEC719E26AE3196A04E6C9E519AF4F769B70ADA0D8071F217FD3
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md|5427CEA9E59D7B6151D46F29DAF69B903B142F912D2DE699100A766F9869BD28
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md|535A8349533FE4FB290B172D3F300FB60EAE9FE1F535489344DA01E3596E271F
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md|9C53D3F07E64B4C35F4F08A2A218970C63DEAC4C698FDE609BCF32F411D15E31
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md|9D869CAA2DEC0B88C8E3A0B8B5430F4A13A62EA59647154B81D18E35E9D9CD9A
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md|DED97E4B3F27C308F914486D2F8EFC95B450329745221658AB1DF7537E4E1586
.omo/notepads/openholdem-platform/task20c3-run3-gate.md|93242720FFE6449FA03A80347510BD970BB98BE9115BA59CDB073D6563C3C59B
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md|EB127926C259A77BDBAAACEC724A9FDE91A2ADDB5CD1BDDD629186E385416705
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md|23D76118D52878DCC2B0237951D12A3083EB3CDC3E9AF74719DD5292F5398E4E
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md|7DBFBAABA528E06374F2FC756245D51B55331C906E5A4218F872CE32CF33706C
.omo/notepads/openholdem-platform/task20c3-run4.md|13992E7C560028D01AA1E258C19B92AE9C4091508F55362D67292E795075EF58
.omo/notepads/openholdem-platform/task20c3-run4-gate.md|E99C5957A200D14A150995D90178E310115A3822F93784B58F73DF8665428EE3
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md|8A0ABC9B28679B53748975C0F75FA85EA9D57C20F77C3B0AC7D552744209B121
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md|C113549E976EC332971F862023FA0F03F7D538AE1BB2BC2BEFD79912BC985833
.omo/notepads/openholdem-platform/task20c-architecture.md|DB7D595F9C697694AA74DAF2437F6BDAA0D5AD0CC7416BF20A76C522DA6EA3BE
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md|7880ACF18DFD702EF4C8676A90CBDC6B0D4EA9901B936FA3144452AFC86796E9
.omo/notepads/openholdem-platform/task44-resumed.md|E994F2F5009212C6581C024E1009599B8A7D11088DB1899D75322FDE411089A6
.omo/plans/openholdem-platform.md|3AFBEF3E382E1471C73586033944396D78C5B892A34F74FDE9941FA10CB3FACB
backend/Cargo.lock|82B4995094CB6A3B3A66341A16381007445637743AE78773A540401962A695ED
backend/Cargo.toml|734DEFDB50CBD0E9D2F5EB332A41F95FF0DA242D57BE6C0BD4330A67A8EFE96F
backend/examples/export_chip_fixtures.rs|107312BA3BFCFC088A13C5170DA268CD9526C905783B669109F90541DE8EAB6F
backend/examples/export_protocol.rs|5A443F027976E738DAEEA746BE5ECB14AC7347B0956D5EF39B3F07BD6E14891B
backend/examples/room_admin_consumer.rs|26AF1DE0C5A1D70BCC911277EF50B9530ED595A0D7AA9DCEF0808C7987D70367
backend/examples/room_close_consumer.rs|907774CE6CDCA221AB423C7A4A881B6B63A73B70E8DE2B0CDE50CBC05B5C91D6
backend/examples/room_departure_consumer.rs|A5F009026390C724BFB8255F0D4E847D62221F78812908E97EC9564B74A5B78D
backend/examples/room_http_consumer.rs|A08C6EA0CB8725E4F402AD7D695855BC6EFC701158BCE975F924035B64B389AC
backend/examples/room_release_consumer.rs|A270B7C21E59C6B5C3FB0665D55D19EC753782151452251CBE4FF5D0B2ECD210
backend/examples/room_settings_actor_consumer.rs|6FB7516CCA79A26FDE0F006AC0CB34FB279C58F866BD1F247181F2BC28BF9039
backend/examples/room_settings_service_consumer.rs|8C89AB9088FF3C02E2CA3BDD259FB2307FED0ED3372EBFFD777063C4FC1A0DA4
backend/examples/room_settlement_failure_consumer.rs|3AF4742A9DA56E24064C319EF37028C3D2A21AE46A5810D8AC0706CA6F139FA9
backend/examples/room_settlement_failure_native_consumer.rs|06A5EF97D8377E38F459DD13FFCE6CCAEA910F33B43C6FCE504911EFA73AD648
backend/examples/runtime_consumer.rs|AB70785A0B577668118499A750255520ED8204D82222334966CDD12BAF8F3797
backend/examples/support/admin_socket.rs|47FB8821DF83E3F82D8858657DB35E8AA1BB4B0E83876C68064AD021FABEF2A9
backend/examples/support/lobby_socket.rs|77612D014876CB420E915C66DC1B6EF6F76191B03B62BFB485DFFB109FCF7DC2
backend/examples/support/settings_scenario.rs|446A4F3F36D41BE2646D532A30F4D586D3335663A982365A5EBF952B8CA4EA75
backend/examples/support/settings_service_scenario.rs|DE7C60C3D732B8F2D8BE34E040D7D21229BDF4DB80F744E455AC4D734867447C
backend/examples/support/socket_transport.rs|F2BA31EEE9C70C1CAF4750F9F341F6D20FFA180E18AB33AEF022737C736CC9F2
backend/migrations/0001_identity_and_results.sql|E4E70F942D7F33EE8B32426C091698F59BF82C74EA4065069CA9EB9D3A5EB27C
backend/src/api/auth.rs|5A7A1E7F8C6078676A830196533AC2AD5B11132565AC5E7EA295328EF9422191
backend/src/api/error.rs|8E7B895DB00856B5B9DF331DE3A7D34768EF8FC948A257D377F60DC9C0148ED5
backend/src/api/headers.rs|28E083CC3C8EEB0685AD324C3113C54156FAF3F9E7B8BEEF9B8726462B1CAE95
backend/src/api/mod.rs|A909B17D1D6066CB8AF6CAE478EC833A9DDC3623137F84C287CF60721C40A9BB
backend/src/api/room_mutations.rs|DFC8A787E7F98DAC3A183A4E9C75DA506D1FBA458A4A5DAEA3F0F9DA7981B2F9
backend/src/api/room_mutations/input.rs|3E0AD577D82D76D3264A19B0DA8CDA297AE12619BA8861AB0CB3C7AD4E4414DE
backend/src/api/rooms.rs|7DB3F5034E0B6D7A8357E15ACB52B3860D083F00AE084DC745DD8A38A698D7EC
backend/src/api/session.rs|80098A6AB36DC62665A2EA5BD5D2494C9D7434850F4BC27AD9371636B6BC03D3
backend/src/api/stats.rs|C4E1E1779B09F7E1BF12895D0875E94934B801161773BAA704932D83BE94C418
backend/src/auth/clock.rs|9A863D091A1531B41EA031E97B04AFD4BF909ECE03BC2E493AF63E6AC83537ED
backend/src/auth/csrf.rs|F4A22D5D20A8ECDD9F5EE8385848F97C4111AF48EB952D793A2E3DBA487B7D0D
backend/src/auth/error.rs|E77E05C99CB06ED493FD31A6838DC55F595FF525C37B38597C5E2C946B9868F5
backend/src/auth/leases.rs|E46E459921683EF3640DFFE047D9FD942BB61126AD5D4A07929FF5006FDE36F6
backend/src/auth/lifecycle_tests.rs|03FF06640BA226CC17B60820A0BC7C9319CE53E7F20819E5370C8CEDCE2F967B
backend/src/auth/limits.rs|EE7B7FD992CA6A3F785431602E03603E9D2899F1ED2F3ABEB4244796CB35B14C
backend/src/auth/mod.rs|DC6F60C158A53F78514011B6CAE7F89688EA465186251D2FDA2F236BEA903486
backend/src/auth/mutations.rs|CE90DFC2569ECCBE068CC112F1F416EACFB4FA3C380DE187BA3C7819100D400F
backend/src/auth/password_worker_tests.rs|4041026119FCB51D8CD12160979FA6174FF1DDD9EB279F752941B23C1693CBBB
backend/src/auth/passwords.rs|32C8261AD554B60D6B9EABCFAD5AD65FAAEAC9E9BB39D1BF259DA57FAB4B194D
backend/src/auth/principal.rs|4D8EA93169545E7462B5534717193B18A0232CA7F7974C3FCB03D714A75B9C8C
backend/src/auth/service.rs|204D2142434DCAC2733DB8D87460AFA0515EFBB2BE2D5CD83A61E349FD01038B
backend/src/auth/sessions.rs|26647BCD83122B64685FF0F51E442452C93FB9244925E40F9C7165E079D491A1
backend/src/auth/store.rs|99AF094F17D9223163B35B44149B440A8E4A4D60852FCABEB2DB7D32D369DBDF
backend/src/auth/store_tests.rs|84CBFC9B3B905C8E162A3D638634BAF915CC1E941BD69ABFF90359870576ED09
backend/src/auth/supervisor.rs|A09D6172AB29EAECAB935D1A90080B77B99ECE352D974FE1F70DA013AFDC76BF
backend/src/auth/tokens.rs|513CEFD42A5D638B22A67B362487D7B45B29E9612403795A3342A7C93F1D8FEB
backend/src/chip_service.rs|C29B50D50405F52E409F0FE1D7981CE5336BC150391998255B03FC042F0A2738
backend/src/config.rs|9CBCB3464A36F1012FFB43AA823B59591DAC5ACC873003EF7712BD9E1D8B7565
backend/src/db/connection.rs|92322069BB28F6BF0CBCD92D8859E2C8ACE6901D90DAEC9B929470140A2C75AA
backend/src/db/hands.rs|BD9F91FADF0A4259A9CE837E850090BCE234E9A0D288C2E578A52F7F4E604F79
backend/src/db/mod.rs|2792447A62E2018004835E3587E8851BCC5FFB77220EC5D33300CA217DF87E21
backend/src/db/persistence.rs|8007C14324517A9D267C0EA0EE9887C148DD9AF3CD785489A8032C88BC9E0478
backend/src/db/persistence/transaction.rs|267382E4962061C29CCAB4C76D990EB68EB78A00CEA8277884F3F3A972C2F3DF
backend/src/db/persistence/writer.rs|3AED787DC9409E60A29C6B029207C10E77E337EB622E27C16893E526CC7D1FB2
backend/src/db/stats.rs|4EBFA55B1396287985852E338DCFC1142395F3B254C8575A9973EED3C5F8D8C8
backend/src/engine/bounds.rs|0DD75CB4DBDCE4C723F937C54809C2C362008C5BA8CBD860DB8B714A1D621490
backend/src/engine/cards.rs|13246CCDC06514450ACE2DCB93B0E97917FCBB06844B5B1344179D101C766C51
backend/src/engine/chips/cache.rs|A51948B12291752020662446D03EF2EAEC74ADBE6BB660BA723664B5B48126E5
backend/src/engine/chips/cache_tests.rs|4106C1C73EC3A43ECA49F346CB65F3ADC7F651D497A1CE6A617D3D34CC0072F8
backend/src/engine/chips/change.rs|1E517450A5E3CEEE853B439CCF12F058DF83D85AE299222539D64E5C62D3844C
backend/src/engine/chips/config.rs|733F33011053BC87E0307E0E0F947BE4A4D6360CE9A37D64AF0AC5BAC9D9BAD2
backend/src/engine/chips/denominations.rs|BA37072D700F0BDDF9F4F36A2B0B26F3880FAD7B1538C1252C454FE3338409F7
backend/src/engine/chips/error.rs|47431E546A21523154FF20D7E3418A34C5DF61FA216553E3A93E9393C90D9853
backend/src/engine/chips/inventory.rs|30D4FD07437CBD814D71A3C536D732239CAABA29AF358335C23B2F8E6A84F5EA
backend/src/engine/chips/lease.rs|AD7FFE6D05A13059EA442DBA80A1FC14C1E66D5FD78267F5F229BCB7B21F20D0
backend/src/engine/chips/mod.rs|DE73DE3D223B4428727748D87CF314600881730D192CA19E7794FE5DCD0C0F4D
backend/src/engine/chips/README.md|F604BF378CF6BD974A36A8645894790A0AA7C21DDF6CC461C495B1562DC09E96
backend/src/engine/errors.rs|C9FC2FF67A7F60D3B47A7C7FFE36BE29B397207AF6E7BAB46D480C1D0394174C
backend/src/engine/ids.rs|908C0A5347158CA822003DFC9C12790DC1AB39E30D8B7B2110645C452B1FFACC
backend/src/engine/lifecycle.rs|37BCC3887E8BEB1D0DAC1C0FA070EC9B9574353B342B933E08BD2A6AB8EF2B14
backend/src/engine/mod.rs|34D7D5B3FC2A4A2B409CCB2E6232E2667D2C5244C05616E5738C111910F32E0E
backend/src/engine/money.rs|A44024C8B4056F10D297F23EA5F2034B3C0EBF59C385F54ABC3991E8F4E25E15
backend/src/engine/nlhe/betting.rs|5B384D1935CC98347FF32A889ABB8DF4EE3E0B9018CE43F2D09C039B5480368C
backend/src/engine/nlhe/betting/action.rs|0FBA2B16933AAAF5C40AA3CB555828301420652ACF97D1A90390D206AF179A18
backend/src/engine/nlhe/betting/legal.rs|43BAC880E3C7B495531AB1E238D0AF36068038533407D0099CF90E00A0FE367C
backend/src/engine/nlhe/betting/round.rs|4479A85972EED47FC4F19C44495B3F7701B6DB38A164AE4C349F08012AF9ECF3
backend/src/engine/nlhe/deal.rs|992B0AB6AF9A55710C58733F7FD923112E3C1002F7E0BFCBCAAFCB2DA34919C8
backend/src/engine/nlhe/deal_tests.rs|175DC5F01748FB3D3AA924166406E5D4D6531E20B1F376D5ACE6728D39C539B4
backend/src/engine/nlhe/deck.rs|DF9A928E9ED17F01A733851895D420AD87E0E3A6CF58D31A51009E1170FF7AA4
backend/src/engine/nlhe/evaluator.rs|4035B1A02368708E639EBD32CF0DF5E44601337F73B49E32A91BE2CDDD046088
backend/src/engine/nlhe/mod.rs|23FF2C7EADA899FE8FA5A95A33F9133640DC173C66E970401542AB7DA08DF1CE
backend/src/engine/nlhe/pots.rs|64F7DA7F536EE316F72BFFFD304372321881ABD70AE719FB4F9585265E286B28
backend/src/engine/nlhe/seating.rs|016CC91FB0554C9E414432675972A69B3554408341B87D7CCC9DBCC063569E91
backend/src/engine/nlhe/settlement.rs|505C07C6F39A64CB6547C632BC176BD2BD84EDC0796732C00167B110C00B09A8
backend/src/engine/nlhe/settlement/awards.rs|0FA6388D7C79E74CB7EAFEC92C2FF2E0777E86DA811658FEA459B85247D27D0A
backend/src/engine/nlhe/state.rs|B4A7039335408D89F092AC9B1654C6AA9B105ACC749779215360FAFC8740B8A2
backend/src/engine/nlhe/state/completion.rs|E20A4C7A09FC9317B2C00ABE5B470FB26DCE1811AB41B3C1889997E2B2A71243
backend/src/engine/nlhe/state/hand.rs|7E049A55E05DAD014BB718953BE7C08CF182D509F85CBA63CAE2E99A2103DA13
backend/src/engine/nlhe/view.rs|C6EAD74258FB9FE11DD5332C1D7EE820570CF2F4A194A2C518A71D136F52D8C6
backend/src/engine/nlhe/view/result.rs|701B7F1CE0B6322CBF880ADB69341E3B7FEA286022BB1EC51976DD54DE5BE1E3
backend/src/engine/nlhe/view/types.rs|240AAB1A9CAB119A3B41F268E57D848F4EDC7A04600737CA367942228F144426
backend/src/engine/outcome.rs|24E6CE66201BFF54197A469DDD43D1FA63CB060CF40211BC2FC22EB5A274846E
backend/src/engine/participants.rs|456DAA5CF774BF55FB1FC619A436A370F82CA707DB672D796E322A2845A7BB94
backend/src/engine/settlement.rs|8CF69B804A9A791F5CF28138D7C15986A850C4627DDB2F3CCAE955CC078FB279
backend/src/engine/traits.rs|0D7A69DE3AE90CEEAE47F3602DC9A0B5B78AA4C764C3D1FAC991ECB1CA289C04
backend/src/engine/types.rs|2F36B7A82B33BAA275132C92B5C0F046355A5DFE12580DB2A909323A92145CFC
backend/src/lib.rs|D1FB1F821AE679CE53DB9F12D2FADEB52EF3CA30866584B1AEB944EF7717B2BA
backend/src/main.rs|57DCDF6A0AC958140DB3122994E7419B20C75F4DCFE4818846E54456DC07111F
backend/src/protocol/adapter.rs|FF9734A5396C61C95032B91F1FD069DF63D48EF7D9705849A3DEB50EDC272E65
backend/src/protocol/dto.rs|18BC0E6D4F455601F77A322989D51B1C3E7D9F988D98005591F895220B54AD61
backend/src/protocol/dto/counts.rs|DD04817B10DFFFC3E1D02A5B2A5C4C21C8EF5DF20F162215B3C1102EFDE40546
backend/src/protocol/dto/lobby.rs|50B96DA1349087FD7368B991A5D081CEF8DB5AC0F4E9AAEB99CE9C1A858376BB
backend/src/protocol/dto/rest.rs|F0843CE92438A03682898AA29E99B8FD0F6D819D55C334CDC7BB6B9F4312197A
backend/src/protocol/dto/scalars.rs|4B77D9A46B1F90B2C772DAA3C2CDAD4D191A2500B779A38672EDAEEEDDAA1F3F
backend/src/protocol/dto/settings.rs|2D2C9F74B6F1386A4E68871206B11682EDF7F67592BD740F88C00A35F146E1E1
backend/src/protocol/dto/views.rs|0B3200F717A5EE3C510F6B170FA720DF03B2DC11286FFF15F3974847192B15B0
backend/src/protocol/errors.rs|18D17CA67F7C785BF4FA9D7A7296725C5CCB18527F3F4C2B3F1881C22DE80FA9
backend/src/protocol/events.rs|F67E6F609F82B399BCCDB01641868311A9B466C89B4607A9F5FCA9DB85B241B3
backend/src/protocol/export.rs|3C31D339BAFD361D5BDDF2B4B661D9A094D8E41617836E4665E0091AAE73B6B8
backend/src/protocol/export/fixtures.rs|2F61C5A2BDB96E654858F514AD00281A3F35A6633214D74D8AAAF3FED1D735C1
backend/src/protocol/export/fixtures/requests.rs|6AC781DE2692FC92B937AFC54C284843C2DB062EA1A93CC16F89DE678BA37C49
backend/src/protocol/mod.rs|BA940AA58324377C33D22D92DAA1D2D895B7893160F4BEFBC35DF24C2DFE19B0
backend/src/protocol/nlhe.rs|AAFE3341B126E1D7484CF7853FBC4D48B0A93147C0809D877B3DCE2D620C6840
backend/src/protocol/nlhe/values.rs|86472039F20752A824B3029E1DC98839E6B2A412D1F248EC4261EED2CEB6F4FD
backend/src/protocol/README.md|7EDD6A9B77A5A80BE57C3775D3AE19202D39E97E67AA3B46AA4E8282EA4C5953
backend/src/protocol/shape.rs|251FCD8E7D12BAF82FE987D7D5BD102C3D6815B5D77D7522BED0BEFC78932F2A
backend/src/ws/actor.rs|995609DC4F18FD9DBCC55ABCF103DEE4E1BDD40E57D4E135CB7CDA292AF5A8C5
backend/src/ws/actor_close.rs|49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B
backend/src/ws/actor_close_auth_tests.rs|A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A
backend/src/ws/actor_close_drain_tests.rs|1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773
backend/src/ws/actor_close_tests.rs|F43D11467DA25CD6986AB3AF4DF9A18C46772018766DB81176B94C538347A52F
backend/src/ws/actor_departure.rs|1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4
backend/src/ws/actor_departure_auth_tests.rs|3B3594EB1BABED8BC9F18A0507CF6F61A3835AAD6DB9CABE46433216CE9E6805
backend/src/ws/actor_departure_tests.rs|329EE6C7CC54DB5A71B10959DD9206FE8C97FFA695E9865E94D41AA1AE60B6FC
backend/src/ws/actor_drain.rs|0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06
backend/src/ws/actor_members.rs|D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756
backend/src/ws/actor_settings.rs|E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2
backend/src/ws/actor_settings_tests.rs|229B66231ACBDCEF4C62E4902BE172793DF7D08F46441E61260405CA97E077C5
backend/src/ws/actor_settlement.rs|7F289136A7E4FA43264BBB7F73EC48CA3F66F1A69777D07B853267664A0AE9DC
backend/src/ws/actor_settlement_edges_tests.rs|CC6B5D2106249F840A5478E729D8DDF7016DCDA71B70199A1010BA4AE2ACA837
backend/src/ws/actor_settlement_retry_tests.rs|77789B9F5B9FB7EF2CB01430B19A00B07353E6D1DB7EBCC09DBA1FB21B140938
backend/src/ws/actor_settlement_tests.rs|38854D6CC0AE5A06CC8BC61F47CD009F3439092668B9C9FE17B2F51A78CEED91
backend/src/ws/actor_state.rs|CDF17C76BCE9789E9334E2439C78F8AC2C304C4A74555387CE535EBB14B721B9
backend/src/ws/actor_tests.rs|0D074894F7A0DC7D776F80EEB038ACEDAF3621658DAF40230892D6079623E5F2
backend/src/ws/actor_transport.rs|C9481CC358371670350FF6E1AE0EBDD7A1793022815AACCF26BAFEFC308088B4
backend/src/ws/admin.rs|B7D15DFB263C92C5DDC43DE9B56DD85E18BB7A326AAD0564872A4252F74D0F75
backend/src/ws/admission.rs|181396DE2C66FAD03EE7C28AE19038063E610859B586024FCFFED95F41D30BDB
backend/src/ws/clock.rs|ADDC98C69EBAEDE84E978E0C63389331785CE3F7F99259461D051D50F5E1DAAA
backend/src/ws/codec.rs|B00BF6815F0FB02D1341AD24518A5878E6F84F6A6B89B2C356DC7F77E7EBF4CA
backend/src/ws/commands.rs|9CC4433B9D7295CE0A75B51E5B4A6A0CA70FF493C63624A92AA36E1B57D9F200
backend/src/ws/connection.rs|30F980D387A138F35F813E668D6351C87B979E12CD0F290F1B2B26C7701C96DF
backend/src/ws/connection/activity.rs|78FDEEB9DC76A7E722D9A1D6A9FA7DCBDA1AF0B74FD33C0EEC9DCDBE8A2A9879
backend/src/ws/creation.rs|DB49923A04125CA97CEA09312D16BE526D93787F98E32F6C1FD2EB8E73FFB13D
backend/src/ws/delivery.rs|45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466
backend/src/ws/delivery_binding.rs|AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910
backend/src/ws/delivery_close_tests.rs|6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B
backend/src/ws/delivery_rebind_tests.rs|8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85
backend/src/ws/delivery_tests.rs|4B5329DA2607E98E5EA9A897212716B249DFD58AFD2627A3B13622E7295AFB48
backend/src/ws/game.rs|DA09771D80DB7924A100941D75572FA90EC813251C11DC1C236C199CAEEDB9CD
backend/src/ws/handle.rs|4A8AE39B6F77685460692751F0AA646A387F066967BF6270C138A74892EB8E86
backend/src/ws/handler.rs|9C3538C42D7D31ECF5D5470317315D8E2380D571C6AFF4E8EC85773E0CBBEAE1
backend/src/ws/limit_tests.rs|C143388CF369C834183EB9669C407E6E55C40128634DA0945C5142A509ABCB0B
backend/src/ws/limits.rs|D5D07BEFB63E0ADDE516E5D184908AB3AE65C29DC40BB8218A2AA03F3EEE024B
backend/src/ws/lobby.rs|27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218
backend/src/ws/lobby/tests.rs|113C3E6F3BAFC69AEDD93B50A77D9D3125723B990451A3CA545ABED7352C074E
backend/src/ws/lobby_live.rs|23D67E9DF4C83C3C2AF60469757B95A6C7D6EC791590D076AE1ED566431E7F51
backend/src/ws/lobby_live/poison_tests.rs|B0E2A0ED2518C22C1AB60579566A3775FFC6DC17AA4AE88695607D1188E66129
backend/src/ws/lobby_live/producer.rs|17712D3821E7FA54C0D4E3688CE8A92584E400B0B0B114EB83F642E02FBF34F0
backend/src/ws/lobby_live/tests.rs|23533A480B7F77D4581686CE41EBCADE4F82ED539C113BC393B549B681CBFDAD
backend/src/ws/lobby_parts.rs|EBF55EDB8683221D6F22468A29623F3A2E468566CC18E0443BD7B18E08B047C8
backend/src/ws/mailbox.rs|AE59BABB8F4A25E23ED5DC9EB4E51B5BF05CA1AE86E9B0B6F4AE83225519D991
backend/src/ws/mailbox_settings.rs|A4CEA3078D482A439FEDD5B9C9C5D7A58FBAD274D9AA4F1148F84BD27F1EE8EF
backend/src/ws/mod.rs|CA380A526166D4D4FB07E5C561588E2BA2CC5D2623B2FEA090C3B60210BCE2CC
backend/src/ws/nlhe.rs|D5958C2F09EFA1C74898C01C007111509A90846AE50C3DD6D53B6170118EE2AB
backend/src/ws/nlhe_transport.rs|98FF24E1CB7CFC1635DF653F609D3D73D7F5ADA2746874705906A3E1861B52D5
backend/src/ws/outbound.rs|C823F465232B97467D6B44C5FB083A3662BEBACFC4EFD290FAD72CDD9E897B4C
backend/src/ws/outbound_size_tests.rs|6C2F726AC5EC6C15B1172CB73FE4353D33CDA3330BC27BED14A39133EC92FE3B
backend/src/ws/outbound_tests.rs|8DDCA3E0CE8538AED2C907109D5C049ABE553558A766E3C9D65EC3331426BFA0
backend/src/ws/ownership.rs|464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B
backend/src/ws/prepared_settings.rs|6627D6EACAEBF887CEA5AA88591A57C0646AF4A547BD584DB27E48D366A6E844
backend/src/ws/presence.rs|C731C72C030D69DADEB89510FC2CCF67EA635A90417DA2B4D7727FF383A482D0
backend/src/ws/registry.rs|3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC
backend/src/ws/runtime.rs|7DFE12F4B33E26C2F9C0542927B0C88E004645F3BE4F22F11CBB37BB8A9050F0
backend/src/ws/runtime/failure_tests.rs|98C72CF56AEB7B9F1F6AF74E8EF1A41B3375F2BFF30EA9835866C79FBBEDFBFD
backend/src/ws/runtime/ownership.rs|BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E
backend/src/ws/runtime/settings.rs|1103E776F3F96E91BD684A69ADC408D8A73FED85CDEDD3D9744633298891B7D7
backend/src/ws/runtime/settings_tests.rs|C3E9B717473577A48E3F0901E37A9E26FEC5264B8C2BDC642BCFDB4D55F43D8F
backend/src/ws/settings.rs|203639934828CAD3EEFF022EF1B7BE2A4078684E611C3E22B0A74B717E15F4F5
backend/src/ws/settlement_port.rs|A19E29E8FEF7F56E8311019C48E3C3D04D68DF36AB0382A1D97EA2746957A355
backend/src/ws/socket_budget.rs|ACA5EB45939398196F05FC1B56CF3726462EC3E1AE7EACA1C89B28B4F251CCE4
backend/src/ws/socket_budget_tests.rs|6B005184ABF7AD8A078814D83FF40A69925ED7C00D116B7B2841760D2C9BFA1E
backend/src/ws/transport.rs|B1D00861001AF21C98869D3FB0782E5048024FA57A81D9BFFA0CA253888CB9D3
backend/tests/action_bounds.rs|7418232BC3A4C87269743795C65A7FCA00477D153D39DCC51F06250648EBD58A
backend/tests/admin_wire/lifecycle.rs|D0EFC77525FB6EACFBC956ABE6F84835CA550B6BA89C4AF1658FDE13A099ECF8
backend/tests/admin_wire/mod.rs|96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D
backend/tests/admin_wire/observe.rs|0E25B1038CA00C7D6C1F9E1DC438B87FF63F303A31E6A93BB955E127C9AE0E72
backend/tests/admin_wire/retry.rs|29740F28276D42EE97C2887F8054E89677C783418C7C19B258C0CB94DC8CFABE
backend/tests/admin_wire/scenario.rs|3D4A8DC4130DC632CEBE29CB426F16FBD1F478F684190302D0903786DE341425
backend/tests/admin_wire/security.rs|A3835A654DCAF1D20A6B796F08A6B7A73FC709FE0E52E3215D7AA97C5AC86638
backend/tests/auth_api.rs|D2945E96F347F93A4F975E9DACE073DA12C35976D0AA0038A63FE15B6ECB0B7B
backend/tests/auth_api/interruption.rs|69531F460F212A2B6531E7E3C38C4ABFFCEB3119E2A95B4AE1092CAD9703FB39
backend/tests/auth_api/security.rs|51F42F241E5E4E3AA43A213B96B9DEB6A61BEE7D9AB0F9557D22B7258EB4731F
backend/tests/auth_limits.rs|69C76A344D998CF8D610D6FD19AF16AF6D1DD2F7AC388C2A4D3C501BB2437053
backend/tests/auth_passwords.rs|D46EBFD13317D7257B244CB66C614B621E764FF5DA0303E83E7C9EC1963CBF9A
backend/tests/auth_policy.rs|EB22D011A1E323B7C081880974676A34A79A07B71CEC142F734647F5B9280612
backend/tests/auth_rotation.rs|52363D7D88BB615E66F394E0748AD3178655E16FE4E9B51536502EBC4299492B
backend/tests/auth_security.rs|2B8351AA8E0202F301A88C250CE379148D292D7A8C6ACC257646F901D41B4AD7
backend/tests/betting_rounds.rs|347E3B77ACD1307432FB06F2F59C144101B8F24F0C48CE0D0243D16CAD5D8B3D
backend/tests/betting_rounds/boundaries.rs|AC8EDDEC3B7B2BB528D7EF8553E6329E3A5690ED07281C9F25A5349C05A2865D
backend/tests/betting_rounds/edges.rs|99D3BF11A7A86C2CA66A4F46133895D8EC5047FEF04AD85220704C37698AAC71
backend/tests/betting_rounds/inventory.rs|34CF72E199237A0FFB562E4116EDABC31B612760E31036A2DF54760BF5FCFE75
backend/tests/betting_rounds/properties.rs|839F31FEAD1C683DEEBEC4B13EB0B29F73050FAA3974B9D0E63B6ED2C785778F
backend/tests/betting_support/mod.rs|9672A75EC41A4503F613D3E9CAFF3605BFE44A380B8A723BEF48DDE54C5F9C08
backend/tests/cards_rng.rs|F4EB23759CCA922418DB5DC316B5061067874E7D04DFA1B2AAEF9700C28D3449
backend/tests/chip_bounds.rs|9020C11DC416F368A2B40DC1C32222718EFFF6D5C1771342DE8E195C508E7208
backend/tests/chip_cache.rs|20DC087A6DD6FB7CF2D699842CD7DCF71663B6946F189E3608A5A536A42492E5
backend/tests/chip_change.rs|EB4D7B275BF42A5CDA9C6E48F3CFF2AC72DA35E5D37E755E88962194F8419418
backend/tests/chip_config.rs|18B1B11497DE36B1A12519C015A9D5C19BDC284845E6BAEFCCFB6AAC6D0D6850
backend/tests/chip_inventory.rs|2FBDF595BEA8DF1998D13758738BEA81FA96F1FFD6B207E45820CE3FED58904B
backend/tests/chip_math.rs|60F145D6EB3CF18558C101FE82ADA093C247DCA1C23FE3B88D0377C3F688C053
backend/tests/chip_service.rs|96CD3F2FDA2C76D6BCC2FDB4A37A388FBB070BB0BF039016F60026BD5515AA8A
backend/tests/completed_results.rs|37C99D526FB98F7A74EC022B2C5B7E7BD5686D66D863414B411D8BC52FCE2926
backend/tests/completed_results/coordinator.rs|7A4FB797B5CAD87654984F5CF48E0A807B7A8EE401211B110A26D59C11C93A7E
backend/tests/completed_results/edges.rs|35B61961C321681EB79CF1B2E85B0DD6B403773FC4A1631BAABFCBDB3D8AC4F2
backend/tests/custom_solver_actor.rs|62C073EED4B61911203C49E6C493612706A27CC0D9E309C86EE7B7AFBF7102E5
backend/tests/database_constraints.rs|AFAD57DEDC2E327CB34CC64D05EA70A2B9395D67A0D744D2A5C21FD7518BFB6E
backend/tests/database_integrity.rs|80BCD629C92D961E108866750A91DA7BDB87C8DB0E33D39CA9894DCB66C59041
backend/tests/database_schema.rs|26D5EEA78D969194200F41C6E21D7EC75455D27CE13839D863A0153E1681B132
backend/tests/domain_types.rs|DFC1265E9C5746531CDACF73181738560E10D9B5520F3D496BCA90FAFAC03AB9
backend/tests/engine_contract.rs|E428D493D26465062C2869578CC8FF366AC6D918FCA458C7EAF5EA58BE6BF8CE
backend/tests/foundation.rs|1B012E15B21B72EDF1875C156507492C2CDF18FD0F285F436B262F674111801C
backend/tests/hand_evaluation.rs|31E1673674E3EFF5569213B11FD7DFB95CFB794FAAA0B44B37068BC53A4717E6
backend/tests/hand_lifecycle.rs|A0A3A95220B8B81DEE87E67D9D65A0029CF5AD6EBF63B02C206436B64CACF85A
backend/tests/hand_lifecycle/failures.rs|0450E22CFD9A471998F166CB1E001C087DABC4AA924528D6E11A9D82DC971DBB
backend/tests/hand_lifecycle/fixtures.rs|88E5EE53A8D5096BDFA5852899B4A18D1FF451FAB8C1E1B1915A63AA2F94848A
backend/tests/hand_lifecycle/inventory.rs|7B87C7121C20328D5BF01C10981D41F88F8CE541EA50FBAAA79D19B6B2DE9DFF
backend/tests/lobby_api.rs|9D0CCB73208D486B3D56206B99D942AC5E245C716171B193D9A5D3A17C1AE98D
backend/tests/lobby_counts.rs|7D02FEBEAC930562FE358A1A45EED994662DD34FD9F7B1F481C9C2AFEA009058
backend/tests/lobby_live.rs|64F1196539D20551979D12D1FCE19DD3DBCA986D20FC55A90DF2AFB1CD5C77E5
backend/tests/lobby_live/backpressure.rs|AC74779E1B28264B61085094855C35E5515D72C48A11C84C42CEEC89102C00E8
backend/tests/lobby_live/fifo.rs|50C483371D854139B0D0CAD1BB12D51CBD8554CD1E3B3B73567F50960F5F9EB8
backend/tests/lobby_live/phases.rs|807CB9287F82130DDCF212D921DF8A297D4B521E40BE0EF2EAAD62583C06420E
backend/tests/lobby_live/recovery.rs|DD919A845B4A8285B84851529A4CCEDB742C4E169E44399A7EC197667F7BCA56
backend/tests/lobby_live/security.rs|AEB8EC866F5CA18B42312086AB0B32BB0A033FB6AEAE649C87E0010A136880F8
backend/tests/lobby_live/wire.rs|3E092D556F22FBDDC0D5FD5DBBF1F8891B0B511FAB44D925ACC8FA2F4748FD70
backend/tests/lobby_parts.rs|F4DE9BA50249A23D74FBE3BFA992F1FA88A8CA481D53985C617E3111EAB32C4B
backend/tests/lobby_parts_edges.rs|FBF235FB6AF53FB9686512C018F9584978CCFB22A61ED324E5FBEAF25820D41B
backend/tests/lobby_wire.rs|9D11A918D2E96689F7CC7E1D8DD45E5237C5932FBA03A914B213A0BAC8C788ED
backend/tests/participant_snapshot.rs|CDF7DDFDC1A05EB48F716CB857DE240CD4005D3313F65277CABF0923D4203674
backend/tests/pending_outcome.rs|2BB4DEF59C077E84EECACEA993362DCD4A635B0677FDA463E1D189137D3A7274
backend/tests/pot_settlement.rs|59E12CDB76AD9AF04B4A8C0BB3AB42A6D8224B60B7164EE377C8B5BC4F2DCF22
backend/tests/pot_settlement/edges.rs|B62774D8002AF6905527C279AA9B0DBE47F84978380A789B6CD392739E2BBEBC
backend/tests/pot_settlement/inventory.rs|24358F96C3E31DECE1BC55AFE48C27A5E6AA06AD87EEA24EDCF555DCED432F8D
backend/tests/pot_settlement/properties.rs|29993F8FBC8CF2194F70F0B088937EBC3017B7460928E4064753972750DBA37B
backend/tests/pot_settlement/support.rs|1E5D144011610B6FED68EB21289FEBF15461AFA15094460BDCAEF63C17747741
backend/tests/projection_seat_ownership.rs|0C5DB9306894844C83A4DDEBE2C10F6F36A0480D9C55C9E5D07EB204B07722AD
backend/tests/protocol_boundaries.rs|E0B9ECB7209E2120AB0CCFF61028DB78360B401428A72E214C4B6839BC590396
backend/tests/protocol_contract.rs|FF7B045015E80AAC1F3F13B3BA8583B478EBA323EBBA9C44A95C1AEC8DA11394
backend/tests/room_actor.rs|5828C03E9F8C0314984521C08EE033C8C07AC02200EB1AA35446194D40F82392
backend/tests/room_admin.rs|FD775EF2CE007D89498C379F1D157D29885D1E7751E7A2FE26B427642CE19E79
backend/tests/room_admin_wire.rs|AC2B13C3F574FFE8973FF09B125712E0B826F03896DB04CEFA338B8F20035ED9
backend/tests/room_admission.rs|1FA49D8E79BE9444114F665522B0BF1C417CC175B165C630D2A5596B6B963550
backend/tests/room_cancellation.rs|7041238B8EB4B9331E7CFBEB3CB28A09261F3B66C2030C09AEA4DD0AD1D4C4F9
backend/tests/room_close.rs|735D4FB9887AF8B6AD206361EBFF4106080857749E5D0EFA6BED646A4B1092C5
backend/tests/room_departure.rs|A95C1625BFA1A84D576CC93594D0A19F7A139C5CB2A70BF301B37AC30DCCACB0
backend/tests/room_mutations/policy.rs|970F474274280C2631490773D9C26A15C5365D4ECDFFD7ACE5C86CD7F6A45C99
backend/tests/room_mutations/scenarios.rs|AD98629E81960F173F0F7A2FA3A542D105F91B770EDC0E70AC6629E54B726A64
backend/tests/room_mutations/security.rs|B23E249DB21AC2501F020D1837B7FEB032C03400BDA10CB45463B970FD5908F3
backend/tests/room_release.rs|3CC8FC485332CA2428CD1CE1EB3D3B89A4031868C7CC799191FF9975172B9985
backend/tests/room_settings.rs|7A78CF0FD01CB9AA470A252A2B8B123C8E3679BCEA2BA3DD1512C9E0FDB9C062
backend/tests/room_settings_service.rs|93C02F46B4E2876CE4837771CDFD98C83EDD042A7EE155CE02122955B9D0F855
backend/tests/room_settings_updates.rs|67F36F7AF37FA15BF73638A3503A9BDD7474E962E1C481BAE12541F33C73FE46
backend/tests/room_settlement_failure.rs|63F3D8566BD34D884DE32A66C2AD06671328CC0A555EAD31506E9E14317EC9E9
backend/tests/room_settlement_failure_native.rs|D74170B9F4DE8227BAAE70AA80BCCC7C7D10A908E40AA11F8E2AD7AB1A1402D6
backend/tests/runtime/fixture.rs|DDBBBE225274FA64C83CD3FA9BBE02F1F9BCA8454397FF4DA77D6A4D87F20E92
backend/tests/runtime/settings_authority.rs|81D34E71B180B26A34AD43FAF643CFAAF5DF251BDD4E96EB43FDE7C3F685813F
backend/tests/runtime/settings_lease.rs|F343A029E07A33E809F97284E64F3002FC0CF5A0DDD9A8053E498D7F4D18B182
backend/tests/runtime/settings_modes.rs|B1647BE8F85735E274CD0A71E3C10B835B4E1AEEE45C25223CBFB134114D7A8B
backend/tests/runtime/settings_worker.rs|8F13A08A9BAE10CF82B21FA386131295E855AF5DE529EECA89CE257EED83E2E1
backend/tests/runtime_lifetime.rs|2DEC592F2C13E2364C06E3307F9AA68CFFA55BF9732C8B3151B25694AC35125E
backend/tests/runtime_limits.rs|0888F92443DDAD596A0330C5C544F7F3FFEBDA0FA02E50D5604003AE9F1A2DEB
backend/tests/runtime_rooms.rs|194A95F5AAB46FD6751C1A905A1B82ABAC14F0CEFC1AE98BCFA22D5F3C3EFF21
backend/tests/seat_positions.rs|CD2567438FCCDE961D96CC840326D373E94F6364CEEF0A6B7195AC64E9358C6E
backend/tests/settlement_failure_native/controls.rs|9DD4476453403D093A0BB78AC86A4CD3365DEA76DF6E3B7433738848C54DC4C5
backend/tests/settlement_failure_native/flow.rs|D4EA3F508458A2955DD5385B220BEC1F416CED6C17ADBB4629521A70B35B9596
backend/tests/settlement_failure_native/mod.rs|00DCDEAEBAB5FF2F06CB03D0F5B158B62C82583EFC27692F1C211C20591529D9
backend/tests/settlement_failure_native/outcome.rs|D369DE315423A57340C4D8C58FC241815763E14EB97EB865CF5FB7740868C147
backend/tests/settlement_failure_native/scenarios.rs|A384A7AAB9791D0BBA24759E07DE176B148A940018D77E64E700D8191D5A167D
backend/tests/settlement_failure_wire/checks.rs|DEF750871B17D1C02EE4A902871CA4E9676490111B70AE922489A108C077F738
backend/tests/settlement_failure_wire/mod.rs|42DDFC72E975C6FE2F5ACE934FAB741EDE31744FA97863F039C8B6AC142E30F6
backend/tests/settlement_failure_wire/observations.rs|CAB5366433357B36843D1540C574A50F5F89FE9B437E02C42A0C9111FB3708FA
backend/tests/settlement_failure_wire/opening.rs|6FD67C50724D348BDA1B222CA479A6D410C006794306D9A2DF13BF61BA3D9DC9
backend/tests/settlement_failure_wire/scenario.rs|7D57250DF94AB3F07F8C703495024B741C60BFB554B2DD40D151A6A82B83682A
backend/tests/settlement_failure_wire/transitions.rs|0E73A8B8DE92320B85A3B936D0498929E03E6C7CA7101891105D2D228DC5C2F1
backend/tests/solver_cancellation.rs|7692CED6FA55FC962A7828010A2962EE26176EA6D8BBDC211B61A734425E0799
backend/tests/solver_constructor.rs|4928927B724A6117012E1338AF559D499CAA6AC16D7E80FE4CF7C3862E2C1211
backend/tests/solver_leases.rs|4EAD5A645497B37712E5E4EAAB3D4BD4EB82DDB3B82A21B6B02E42819CE87994
backend/tests/state_masking.rs|83909534A29442FCA411894758D102592584DBA10E6E97EA683780FEEBCE8B3E
backend/tests/state_masking/edges.rs|D676564E53EC5647689514CF947E1A2F63AD1C9B80E6A3388DD85094EBDEA29F
backend/tests/state_masking/support.rs|348595E3F771E713033CFD99075A9D756EFE291CDF063262BF7D0F89F8855C3B
backend/tests/support/actor_boundaries.rs|A0955D51A46A4AE5571DAAF9BAE1AED2427ABD8C519C147A230C43BB308E7BBE
backend/tests/support/actor_fake.rs|788A5E2158B636C21F3A676B1F390B45E0F0DD83CBC38DB303CADA23B0B242FE
backend/tests/support/actor_fixture.rs|CADFA3F1687B2545CB2C4A6558BDF670BAE27CEC3698C79812E098C446017E88
backend/tests/support/actor_mailbox.rs|E965C8DDA9958DE1CBD02862D4B83BFCFF6312634FE136F65AB93B6357E6E986
backend/tests/support/actor_settlement.rs|5FB6CAF0677E135DC3910A9DE50C1B099C75A602A39B1D14ABD87F9E6EB16C82
backend/tests/support/adapter_contract.rs|10DF14E1295E85E05F4827200A13C8E8149E52F94F4E4CF4A101D5CED3C20603
backend/tests/support/admin_edges.rs|4913BED833099090312DFA9044E188AC2DF2D08FE012D3D4EAB74467600B61CE
backend/tests/support/auth.rs|92F436F6224A5A5C70AA7712F8F94DB5DAA9666184C9F25AA70E0D5B776F3CC3
backend/tests/support/auth_api.rs|6A44CB91F3B6E5F9C5C47E33A7F6E022C0D001E5244D0E0384A6981A461D5646
backend/tests/support/auth_recovery.rs|D785CA87140B0BC82CA58092EE6C823EFF759A2CD6F9CB637592A8ABB519B082
backend/tests/support/award_contract.rs|8A3C96DB2692B9997E64B9091D33236AFD5C18F12A9CD0A41D9507B02DD8B1D5
backend/tests/support/close_deferred.rs|29234860D554C7437DC7FE4337DF288E21DDE18EE3EDA93A112B5C8EF9F4553E
backend/tests/support/close_immediate.rs|016A11A5D8B5136445ABBF507D63DA7536ECAEB2AFA61918A4FFD9E09617834E
backend/tests/support/close_progress.rs|CC3EBCB57615BE3C3644BE4BAB540085D24D98492BD45D0389BE85B9CCCC1770
backend/tests/support/close_wire.rs|15AE1A9AF6EBD6A51E1AF61C8CB2D5D38FDD1405901D3E0B6FA0B695E8970007
backend/tests/support/completions.rs|673B520C65A8E679A2B2981A7CABCC1540FAE63297892A0CA31051F3E63BDFBC
backend/tests/support/database.rs|0F09ADB731EC25E15B819ED5F429A54D25EC09369C21FC36A132FDFEE5B1FBDD
backend/tests/support/departure_edges.rs|809A3DC41310593BBEA657692405D4B7695893BD2D9FFD2A30FF6F1E05623A78
backend/tests/support/departure_fixture.rs|79A7150F092443D71E8ABB47735C4C89887DE04BCB717C29AED212DAB51ABA46
backend/tests/support/departure_scenario.rs|5EF2E1E1BDBBD8AB6603927B6E73649133DEE9F982908C66981EBB2EFF0564C2
backend/tests/support/departure_wire.rs|91E511CC1D230B7830CE3792F0906F6B98FF22BBE47FF2D7410771146F6ED701
backend/tests/support/engine.rs|5C6516E4448E8B74AACF9C888270240CD7005141042B3A5C442D716C2B40BD6F
backend/tests/support/http_server.rs|491508C7002F1E62BE9491CF19130C750057280AB6295ED7BC721F95B2BEEBAA
backend/tests/support/lobby_actor.rs|A390ABC720E1E82AFA22B727F8D668C05D0F7AE0BC2E0EABCABC06CB4AD2EC0B
backend/tests/support/lobby_http.rs|B2D7E5B5282882E9D2B7E5DA2085B10B14096F1D3FA662A044DFFA48DAE9D47C
backend/tests/support/lobby_parts.rs|D23F1C9410F729CAED34BDE0A70761E6B62F0809217EA0DF8BB660E9386A86A8
backend/tests/support/rejection_contract.rs|7685D0201A3AD03ED536604BEB24727DA453F9AB2E21C42F8CBE5CC885B111A9
backend/tests/support/release_custom.rs|C829CC37EBD47EB7B7FBF0BC867B87E1229BB3595846B16C706F2505DB6254A0
backend/tests/support/release_fixture.rs|EA2D0D289FDA20987EF54FC3EA532F0AD0A67C2995C2CC4980D821E496BEAC0F
backend/tests/support/room_edges.rs|FE4D3EECE881103B7099B3B10441934D755DD5CAF57EC38C75152B69CCAD4FE7
backend/tests/support/room_fixture.rs|64143797800DF1D76D200DD77B3EB6883DF9446457BBB8439D39604179667755
backend/tests/support/room_races.rs|AD7A7383BEBE03178CF4E8BCFACE3789A3AFD114046CBB8F5314FB926F2CF4AC
backend/tests/support/rooms.rs|981DCEFD356B7DED096B42AC56610DA817BBE8B870D4E57A2459FCC64B70B6B2
backend/tests/support/settings_edges.rs|7A017D2DA165D3256AF11AE83142A931A54C84E446ED503E36C7367F883507EE
backend/tests/support/settings_generic.rs|A21C5D6558CD1B49A0E8D2F3A1C7FC3D73CF5A3FB2FD289E986945610620573C
backend/tests/support/settings_mailbox.rs|B7C2320B3C24945E7E5B63E5389559D2857BB1E5C14EFEBEB98713CA9BF3FA66
backend/tests/ws_idle.rs|9F0C907C4666B78FFB0A99D2FE1C822F0AC71EC6D6454F247F244BE65931F5F1
backend/tests/ws_idle/blocked.rs|F55E5E6BC15ECA5B1C31925FF1DB8A0B479294B3EAB4717738C1166683C42D7D
backend/tests/ws_idle/capacity.rs|59AE21E9EDAA9AC9DBD836A894A3D93E893D432E77628138763EAE91336ADBDC
backend/tests/ws_idle/expiry.rs|9EFB9F2F45A17E19C8C73308B9EE9889482AFAA10C8C9848EC19E5467A8FC4D8
backend/tests/ws_idle/fatal_storage.rs|BFEA1E526448B383F3A2DE824CF9DEA34827C2F2873856721C78CB2D2DAE2857
backend/tests/ws_idle/probe.rs|45509FA08AE756CF6B2605E988373785BAD4C4595E80AC1E8C1B76BA8C82C9D2
backend/tests/ws_idle/rotation.rs|DF764A3E2E1E7B1D8F2FBB754FA643E0591D6E0F108C9F1DF487709E6468550D
backend/tests/ws_idle/storage_failure.rs|4FB11F77FADDAA3673593DEBB4CE9B97E95E82BA875FA3C14835AA87C50E5236
backend/tests/ws_security.rs|7024E1CB58E5A3651D9DD0BCA4A8BE666EDE2FF8C7881C4A44F75D5E16062FD0
backend/tests/ws_security/backpressure.rs|2B88758F0E776A1304CD6192EBBEE4E88DCA6E50E921ACF7EE50B6BBC682F81C
backend/tests/ws_security/handshake.rs|2E5A197E1448B01183EB1E2F86132796A9417D74EB2F8D4118297ECEC882DC93
backend/tests/ws_security/hostile.rs|0E3ED28001091F802B5A73CE2406F24FFC78987D1A1731E321B93DEAA821E3CB
backend/tests/ws_security/interruption.rs|F30C258C22453D6210E535A120EF62ACD2DC177BC969BB7DEFFC62BB1A70602E
backend/tests/ws_security/ordering.rs|8BB86641655C09F58F2F3420462B9912441F975ADD3DFCA18CDA35E8ED347837
backend/tests/ws_security/raw.rs|29982D211D43E2A6EB366FABDD767F7DEE7BB2BB7E3D5D76DACE769117C65FFC
backend/tests/ws_security/support.rs|2CD7A9A81B9660CAAF9C104278B4A84742D292747A7AD327BD7E33FBE751A261
backend/tests/ws_security/wire.rs|B2D2180E57C84A46E363332690F77C10FC513F193FFBA37647F78313CD44F89C
biome.json|64B018F28E71034D9E0143C558E8C4D396B5CBAF885E1FEC39F1C6A9489DA556
clippy.toml|AFECC90F9F58A74BD0EAEB3956E6CB8C2B5A9FCF03D296C58EDA5C9165C88160
e2e/chip-preview.spec.ts|C9B94819FEA537DCC8FF0F76EA575E757AE8456759747DDB312B206A3F881A54
e2e/foundation.spec.ts|91DC7D39F2DEADFB3CF0D420056DA9C023D5FF5592935F9FB8F811B59C031A6F
e2e/tsconfig.json|61F39ED65B8D5BF8039FAE1419B6199AD66790795453C52247273BEF8B599212
frontend/.npmrc|3B88D1057ADD6F92EC23DC22DD017E312DED13A042DEB0BA6F08BAD85D936456
frontend/index.html|8B20B8EA56F9A3366FA35A3F3807B0EAB44D919BA620E4B0A4474B4B2CCB1106
frontend/package.json|C309E70E94474208D4B751717F01B28D865A3A8A3D18A268EA7BFF9F5C592DA4
frontend/package-lock.json|C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B
frontend/playwright.config.ts|C888357DEED5E7538794654ED7BA8E44CD18D5250C8DBB5FCF35DC100F381D59
frontend/src/config.ts|B87397B593D5FC52EF110A637A089D5A619D2644AD08C266C7A124CBF70AB269
frontend/src/foundation.test.ts|3A9EF5A71718F0A0177358E19CFC69CE34B1DA757FD8E1CA237C8744BFE8AA73
frontend/src/main.tsx|02F24ECBB7D6F4BF79432E95CFD37F7108477343B06C877AE9993A07414CF1C4
frontend/src/types/generated/.gitattributes|A79691A93B46E49CE460C26EF22AFCC03D6ECA1E63BF2EDBC20E96159510F6C9
frontend/src/types/generated/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/types/generated/client.schema.json|4FED581D535490A6F0496857BCE68A13401EDDF8492822186C19EDB7F89BFD04
frontend/src/types/generated/fixtures.json|75B00C093BCFA162F2CC39B067B9A38E451141CAD28423BF4777A3B4A9B5DE41
frontend/src/types/generated/protocol.ts|38743A8A9974BFCB65CFB00DACBF6E76F0D25F36E4BFD794811F194472CC7D37
frontend/src/types/generated/rest-request.schema.json|E05701DC50362A88EF4F12541C6ADDF12A6D5D2214527DE8A7DA00A75A18C5AD
frontend/src/types/generated/rest-response.schema.json|9457C54E7F47D25003935F7E1D3AC4E9DF84978B472DB2AA4122104563AD6397
frontend/src/types/generated/server.schema.json|5C0D3BF57F2C506C23D681654B66BF1F8CF120242082F4978F8AA1C44A3A7815
frontend/src/types/lobby.test.ts|AA99E8A20E14A07D7F08544F582E5E62281286B7DA8516F63EBBE69647C1B24C
frontend/src/types/lobby.ts|F1FFB45D57C54945EFAC1E22EC85C50D5119E03F5CFCC6383C96872CE090625D
frontend/src/types/lobby-isolation.test.ts|9AC5DF43E069944CA5FF8DBC3B11A0CBE46F78D68E10C492579A25058119CB4C
frontend/src/types/lobby-test-support.ts|106BA62E64F30B51587AF324CCBBFE6D323F242E1CC4E55ED250485490D09FD1
frontend/src/types/lobby-wire.test.ts|1037580BB8CF73BDD45393AB175A9788072EB4260E626F3DDBDEA4859CDC25CD
frontend/src/types/protocol.test.ts|FE4C4651FE0E08B4361334AAC5D1F0403FFDB633C47C72E70818718C40E22687
frontend/src/types/protocol.ts|9E0E82CEA93EC38964B7BCF9AB50E365F99A8F4CBD898A2878B23BF7139B07F6
frontend/src/types/protocol-views.test.ts|F65F168B3B28EB426BD2A92581FAE64206D90D90722A31176B9D309ACDA870E9
frontend/src/utils/change.property.test.ts|B25630F912DD8D7BD312727703DA31F1FCD89A774AE0510D8DD594D4832AAD09
frontend/src/utils/change.ts|4B8EF6BAAC0C6772FE9D60E03A0F5BDD45EB87344EE623E07F9704C543013476
frontend/src/utils/chip-config.test.ts|B31957EC2F90375B89212D8F2B80C674F5500A0F94D67380C2C322DA40A8BD2A
frontend/src/utils/chip-preview.browser.ts|FAEE23218D59F1D9C6BCD0BF73A0F7D986924322AA4C38D2FE40D0581F0977C9
frontend/src/utils/chip-preview.ts|2D2727B8F8A48D9FD8922C0A4EA555BBD610C5B222D5CAC46C2E05A8CBBDD96B
frontend/src/utils/chip-preview.worker.ts|153077C3427E9420FAD70244BEC908BF44BE2143730CE42183ECCA66A87FF3DA
frontend/src/utils/chip-preview-engine.test.ts|3A62264A6FA58F94175F89264D2D96FDB10916AACDC5583E2970F09F349FCAF3
frontend/src/utils/chip-preview-engine.ts|78ADBBA21747AD1F4CBA2A6B5E2192052A44045302965BE5FBEF4C7ACDF743A7
frontend/src/utils/chip-preview-protocol.ts|EB22D7F79170AC22957B2BB571520674EE583627C54C7EE2584E56143F378E9D
frontend/src/utils/chips.test.ts|EE3DD06D0F2B75B01809FF98B388E9AB74B7494CADF389342A39AB27A86ADD06
frontend/src/utils/chips.ts|BFA6AE10B63FFB6B821C7AEAE78AF689742396BFBB93A3B675337EBC39A56D39
frontend/src/utils/fixtures/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/utils/fixtures/chips.json|3C5495860A9F0FFED04D1F9736D613F12D4DDB1712E8EDC19D66C4988AF804E1
frontend/src/utils/money.ts|069EC18262738655DE48E2738F36037C1524A0CB5CF0F0C35096B42A97DF387A
frontend/src/utils/README.md|CF67748CD7564CF25502D52C8940F1D535DAA238F416651666C06A269FCA40B9
frontend/tsconfig.json|4E07EB05A82993AB5D43B827926A8942BB28BEB169E60AE59E5B8CDF41440ED0
frontend/vite.config.ts|5240308EBEB01504B9A13BF043E020EE88103A35041C31DE34ED03E48BCB37FD
frontend/vitest.config.ts|C4E8F4B94F3F4D42A67AB478EC135E04A5F6CEC947409078301788D3149C826C
rustfmt.toml|45E07033C8CD89ED400EE4E96EC608E338E89822233ABD6E56C85040ECE66520
rust-toolchain.toml|72F7DD8C9FDF9C1FCD8EB8BF9326D4BC66833E4EBF4BC2932636E2B85EFCB7AF
G2 future working-tree new paths absent=1
START UTC=2026-10-28T13:39:33.1976146Z COMMAND=rtk proxy cargo metadata --locked --no-deps --format-version 1 --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-2/backend/Cargo.toml
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
{"packages":[{"name":"openholdem-backend","version":"0.1.0","id":"path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-2/backend#openholdem-backend@0.1.0","license":null,"license_file":null,"description":"OpenHoldem backend foundation","source":null,"dependencies":[{"name":"argon2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","zeroize"],"target":null,"registry":null},{"name":"axum","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.8.9","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["ws"],"target":null,"registry":null},{"name":"futures-util","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.3.34","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["sink","std"],"target":null,"registry":null},{"name":"rand","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.2","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","os_rng","unbiased"],"target":null,"registry":null},{"name":"rand_chacha","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"schemars","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.2.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"serde","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.229","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["derive"],"target":null,"registry":null},{"name":"serde_json","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.154","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sha2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.11.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sqlx","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["runtime-tokio","sqlite-bundled","migrate","macros"],"target":null,"registry":null},{"name":"subtle","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.6.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"thiserror","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.0.21","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["macros","rt-multi-thread","signal","sync","time"],"target":null,"registry":null},{"name":"ts-rs","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=12.0.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["no-serde-warnings"],"target":null,"registry":null},{"name":"url","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.5.8","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"uuid","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.23.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["serde"],"target":null,"registry":null},{"name":"zeroize","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.8.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"proptest","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.12.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["test-util"],"target":null,"registry":null},{"name":"tokio-tungstenite","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.29.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tower","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["util"],"target":null,"registry":null}],"targets":[{"kind":["lib"],"crate_types":["lib"],"name":"openholdem_backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\src\\lib.rs","edition":"2024","doc":true,"doctest":true,"test":true},{"kind":["bin"],"crate_types":["bin"],"name":"openholdem-backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\src\\main.rs","edition":"2024","doc":true,"doctest":false,"test":true},{"kind":["example"],"crate_types":["bin"],"name":"export_chip_fixtures","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\export_chip_fixtures.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"export_protocol","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\export_protocol.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_admin_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_admin_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_close_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_close_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_departure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_departure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_http_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_http_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_release_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_release_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_actor_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_settings_actor_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_service_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_settings_service_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_settlement_failure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_native_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\room_settlement_failure_native_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"runtime_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\examples\\runtime_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["test"],"crate_types":["bin"],"name":"action_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\action_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_passwords","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_passwords.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_policy","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_policy.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_rotation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_rotation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\auth_security.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"betting_rounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\betting_rounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"cards_rng","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\cards_rng.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_cache","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_cache.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_change","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_change.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_config","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_config.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_inventory","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_inventory.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_math","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_math.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\chip_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"completed_results","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\completed_results.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"custom_solver_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\custom_solver_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_constraints","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\database_constraints.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_integrity","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\database_integrity.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_schema","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\database_schema.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"domain_types","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\domain_types.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"engine_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\engine_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"foundation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\foundation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_evaluation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\hand_evaluation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_lifecycle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\hand_lifecycle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_counts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_counts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_live","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_live.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_parts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts_edges","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_parts_edges.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_wire","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\lobby_wire.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"participant_snapshot","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\participant_snapshot.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pending_outcome","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\pending_outcome.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pot_settlement","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\pot_settlement.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"projection_seat_ownership","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\projection_seat_ownership.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_boundaries","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\protocol_boundaries.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\protocol_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admin","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_admin.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admin_wire","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_admin_wire.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admission","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_admission.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_close","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_close.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_departure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_departure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_release","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_release.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_settings.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_settings_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_updates","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_settings_updates.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_settlement_failure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure_native","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\room_settlement_failure_native.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_lifetime","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\runtime_lifetime.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\runtime_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_rooms","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\runtime_rooms.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"seat_positions","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\seat_positions.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\solver_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_constructor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\solver_constructor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_leases","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\solver_leases.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"state_masking","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\state_masking.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_idle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\ws_idle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\tests\\ws_security.rs","edition":"2024","doc":false,"doctest":false,"test":true}],"features":{},"manifest_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend\\Cargo.toml","metadata":null,"publish":[],"authors":[],"categories":[],"keywords":[],"readme":null,"repository":null,"homepage":null,"documentation":null,"edition":"2024","links":null,"default_run":null,"rust_version":"1.99.0"}],"workspace_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-2/backend#openholdem-backend@0.1.0"],"workspace_default_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-2/backend#openholdem-backend@0.1.0"],"resolve":null,"target_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","build_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","version":1,"workspace_root":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-2\\backend","metadata":null}
END UTC=2026-10-28T13:39:33.3000011Z EXIT=0 SECONDS=0.1023865
G2 metadata proves existing MAIN/backend/target BEFORE build; cwd=C:/Users/leovo/Desktop/Programmieren/HostedPoker; no overrides
START UTC=2026-10-28T13:39:33.3452414Z COMMAND=rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-2/backend/Cargo.toml --all-targets --all-features -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-2\backend)
    Finished `dev` profile [unoptimized] target(s) in 13.43s
END UTC=2026-10-28T13:39:46.9997436Z EXIT=0 SECONDS=13.6545022
START UTC=2026-10-28T13:39:47.0027460Z COMMAND=rtk proxy cargo test --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-2/backend/Cargo.toml --all-features --test room_admin_wire -- --nocapture
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-2\backend)
    Finished `test` profile [unoptimized] target(s) in 11.53s
     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test subscribed_admin_receives_publication_before_control_ack ... ok
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_before_failure ... ok
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_after_failure ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.28s

END UTC=2026-10-28T13:40:00.5183645Z EXIT=0 SECONDS=13.5156185
Frozen approved product/config/locks/foreign files PASS rows=620
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:40:25.2759968Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:25.3726757Z EXIT=0 SECONDS=0.0966789
START UTC=2026-10-28T13:40:25.3833802Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks status --short
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 M .omo/plans/openholdem-platform.md
?? .omo/boulder.json
?? .omo/drafts/
?? .omo/notepads/openholdem-platform/decisions.md
?? .omo/notepads/openholdem-platform/disk-cleanup-result.md
?? .omo/notepads/openholdem-platform/disk-priority.md
?? .omo/notepads/openholdem-platform/issues.md
?? .omo/notepads/openholdem-platform/learnings.md
?? .omo/notepads/openholdem-platform/problems.md
?? .omo/notepads/openholdem-platform/recovery-status.md
?? .omo/notepads/openholdem-platform/resume-20261023.md
?? .omo/notepads/openholdem-platform/root-delivery.md
?? .omo/notepads/openholdem-platform/single-checkout-migration.md
?? .omo/notepads/openholdem-platform/single-checkout.md
?? .omo/notepads/openholdem-platform/task-10-learnings.md
?? .omo/notepads/openholdem-platform/task-11-learnings.md
?? .omo/notepads/openholdem-platform/task-12-learnings.md
?? .omo/notepads/openholdem-platform/task-13-learnings.md
?? .omo/notepads/openholdem-platform/task-14-learnings.md
?? .omo/notepads/openholdem-platform/task-15-audit.md
?? .omo/notepads/openholdem-platform/task-15-learnings.md
?? .omo/notepads/openholdem-platform/task-16-audit.md
?? .omo/notepads/openholdem-platform/task-16-learnings.md
?? .omo/notepads/openholdem-platform/task-25-audit.md
?? .omo/notepads/openholdem-platform/task-25-learnings.md
?? .omo/notepads/openholdem-platform/task-3-learnings.md
?? .omo/notepads/openholdem-platform/task-4-learnings.md
?? .omo/notepads/openholdem-platform/task-5-learnings.md
?? .omo/notepads/openholdem-platform/task-6-learnings.md
?? .omo/notepads/openholdem-platform/task-7-learnings.md
?? .omo/notepads/openholdem-platform/task-8-learnings.md
?? .omo/notepads/openholdem-platform/task-9-learnings.md
?? .omo/notepads/openholdem-platform/task17-audit.md
?? .omo/notepads/openholdem-platform/task17-learnings.md
?? .omo/notepads/openholdem-platform/task18-audit.md
?? .omo/notepads/openholdem-platform/task18-learnings.md
?? .omo/notepads/openholdem-platform/task18a-learnings.md
?? .omo/notepads/openholdem-platform/task18ab-parent-verification.md
?? .omo/notepads/openholdem-platform/task18b-learnings.md
?? .omo/notepads/openholdem-platform/task18c-learnings.md
?? .omo/notepads/openholdem-platform/task19-decisions.md
?? .omo/notepads/openholdem-platform/task19a-learnings.md
?? .omo/notepads/openholdem-platform/task19a-parent-verification.md
?? .omo/notepads/openholdem-platform/task19b-learnings.md
?? .omo/notepads/openholdem-platform/task19c-learnings.md
?? .omo/notepads/openholdem-platform/task20-baseline.md
?? .omo/notepads/openholdem-platform/task20-source-handoff.md
?? .omo/notepads/openholdem-platform/task20b-design.md
?? .omo/notepads/openholdem-platform/task20c2-commit-plan.md
?? .omo/notepads/openholdem-platform/task20c2-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20c2-lint-diagnostics.md
?? .omo/notepads/openholdem-platform/task20c2-parent-progress.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-compile.md
?? .omo/notepads/openholdem-platform/task20c2-recovery-inventory.md
?? .omo/notepads/openholdem-platform/task20c3-handoff.md
?? .omo/notepads/openholdem-platform/task20c3-plan.md
?? .omo/notepads/openholdem-platform/task20c3-recovery-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-native-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-validation.md
?? .omo/notepads/openholdem-platform/task20c3-resume2-wire-source.md
?? .omo/notepads/openholdem-platform/task20c3-resume2.md
?? .omo/notepads/openholdem-platform/task20c3-resume3.md
?? .omo/notepads/openholdem-platform/task20c3-run3-fixture-composition.md
?? .omo/notepads/openholdem-platform/task20c3-run4-evidence-landing.md
?? .omo/notepads/openholdem-platform/task20d1-clippy-first.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-second.log
?? .omo/notepads/openholdem-platform/task20d1-clippy-third.log
?? .omo/notepads/openholdem-platform/task20d1-correction-after.log
?? .omo/notepads/openholdem-platform/task20d1-correction-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-correction-before.log
?? .omo/notepads/openholdem-platform/task20d1-correction-build.log
?? .omo/notepads/openholdem-platform/task20d1-correction-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-correction-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-correction-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-correction-test.log
?? .omo/notepads/openholdem-platform/task20d1-correction-verify.ps1
?? .omo/notepads/openholdem-platform/task20d1-expanded-first.log
?? .omo/notepads/openholdem-platform/task20d1-expanded-green.log
?? .omo/notepads/openholdem-platform/task20d1-extraction-green.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.log
?? .omo/notepads/openholdem-platform/task20d1-final-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-final-backend.log
?? .omo/notepads/openholdem-platform/task20d1-final-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-final-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-final-focused.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-final-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-final-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-final-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-audit.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-backend.log
?? .omo/notepads/openholdem-platform/task20d1-gate-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-clippy.log
?? .omo/notepads/openholdem-platform/task20d1-gate-close-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.log
?? .omo/notepads/openholdem-platform/task20d1-gate-evidence.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-final-recheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-final.log
?? .omo/notepads/openholdem-platform/task20d1-gate-fmt.log
?? .omo/notepads/openholdem-platform/task20d1-gate-focused.log
?? .omo/notepads/openholdem-platform/task20d1-gate-freeze.csv
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-build.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-lint.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-test.log
?? .omo/notepads/openholdem-platform/task20d1-gate-frontend-typecheck.log
?? .omo/notepads/openholdem-platform/task20d1-gate-initial.log
?? .omo/notepads/openholdem-platform/task20d1-gate-native-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate-run.ps1
?? .omo/notepads/openholdem-platform/task20d1-gate-wire-consumer.log
?? .omo/notepads/openholdem-platform/task20d1-gate.md
?? .omo/notepads/openholdem-platform/task20d1-implementation.md
?? .omo/notepads/openholdem-platform/task20d1-initial-green.log
?? .omo/notepads/openholdem-platform/task20d1-initial-inventory.log
?? .omo/notepads/openholdem-platform/task20d1-landing.md
?? .omo/notepads/openholdem-platform/task20d1-measure.ps1
?? .omo/notepads/openholdem-platform/task20d1-parent-qa.md
?? .omo/notepads/openholdem-platform/task20d1-preflight.ps1
?? .omo/notepads/openholdem-platform/task20d1-red.log
?? .omo/notepads/openholdem-platform/task20d1-verification.md
?? .omo/notepads/openholdem-platform/task20d1-verify.ps1
?? .omo/notepads/openholdem-platform/task44-cleanup.md
?? .omo/notepads/openholdem-platform/task44-learnings.md
?? .omo/notepads/openholdem-platform/task44-manual.md
?? .omo/notepads/openholdem-platform/task44-rawredgreen.md
?? .omo/notepads/openholdem-platform/task8-9-root-verification.md
?? .omo/notepads/openholdem-platform/wave1-integration.md
?? .omo/notepads/openholdem-platform/ws-idle-renewal.md
?? .omo/run-continuation/
?? .omo/ulw-execute/
?? .playwright-mcp/
?? backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:25.5513620Z EXIT=0 SECONDS=0.1679818
START UTC=2026-10-28T13:40:25.5553665Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --stat
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
 .omo/plans/openholdem-platform.md | 81 +++++++++++++++++++++++++++++----------
 1 file changed, 61 insertions(+), 20 deletions(-)
END UTC=2026-10-28T13:40:25.6611565Z EXIT=0 SECONDS=0.10579
START UTC=2026-10-28T13:40:25.6621578Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -10 --oneline
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
ffc0d5a test(ws): verify authenticated pause and resume flows
4d57bf7 feat(ws): enable authenticated pause and resume controls
f20557e docs: record approved settlement failure retry delivery
01d4ed1 docs: record settlement failure retry contract and proofs
fa4c3e5 test(rooms): add authenticated settlement failure retry consumer
d5c937d test(rooms): prove failed settlement retry through authenticated sockets
2770eb0 test(rooms): add native settlement failure retry consumer
003c134 test(rooms): prove identical native settlement failure retries
d172337 feat(rooms): retry explicit settlement failures with owned receipts
ca60274 test(rooms): compose close proofs from focused socket helpers
END UTC=2026-10-28T13:40:25.7494643Z EXIT=0 SECONDS=0.0873065
START UTC=2026-10-28T13:40:25.7519682Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks add -- backend/examples/room_admin_wire_consumer.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:25.8461402Z EXIT=0 SECONDS=0.094172
START UTC=2026-10-28T13:40:25.8471414Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:25.9313107Z EXIT=0 SECONDS=0.0841693
G3 staged exact set PASS (1 paths)
START UTC=2026-10-28T13:40:25.9383904Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:26.0161684Z EXIT=0 SECONDS=0.077778
START UTC=2026-10-28T13:40:26.0171693Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --no-ext-diff --unified=3
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
diff --git a/backend/examples/room_admin_wire_consumer.rs b/backend/examples/room_admin_wire_consumer.rs
new file mode 100644
index 0000000..33ae56d
--- /dev/null
+++ b/backend/examples/room_admin_wire_consumer.rs
@@ -0,0 +1,35 @@
+#![doc = "Standalone authenticated wire administration fulfillment consumer."]
+
+#[path = "../tests/admin_wire/mod.rs"]
+mod admin_wire;
+#[path = "../tests/support/database.rs"]
+mod database;
+#[path = "../tests/support/http_server.rs"]
+mod http;
+#[path = "../tests/support/room_fixture.rs"]
+mod rooms;
+#[path = "support/socket_transport.rs"]
+mod socket;
+#[path = "../tests/support/departure_fixture.rs"]
+mod support;
+#[path = "../tests/support/close_wire.rs"]
+mod wire;
+
+#[tokio::main(flavor = "current_thread")]
+async fn main() -> rooms::TestResult {
+    use admin_wire::{Scenario, exercise};
+    for scenario in [
+        Scenario::Between,
+        Scenario::Subscribed,
+        Scenario::Live,
+        Scenario::RetryPause,
+        Scenario::RetryCloseBefore,
+        Scenario::RetryCloseAfter,
+        Scenario::Authority,
+        Scenario::Expiry,
+        Scenario::Revoked,
+    ] {
+        exercise(scenario).await?;
+    }
+    Ok(())
+}
END UTC=2026-10-28T13:40:26.1257677Z EXIT=0 SECONDS=0.1085984
G3 full staged diff emitted; whitespace and added-line credential scan PASS; await separate inspected commit invocation
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
START UTC=2026-10-28T13:40:34.6306320Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:34.7121941Z EXIT=0 SECONDS=0.0815621
G3 staged precommit exact set PASS (1 paths)
START UTC=2026-10-28T13:40:34.7289820Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:34.8075413Z EXIT=0 SECONDS=0.0785593
START UTC=2026-10-28T13:40:34.8095446Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks -c trailer.ifexists=addIfDifferent commit -m test(ws): add authenticated administration consumer --trailer Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
[master d08a4fb] test(ws): add authenticated administration consumer
 1 file changed, 35 insertions(+)
 create mode 100644 backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:35.3690346Z EXIT=0 SECONDS=0.55949
START UTC=2026-10-28T13:40:35.3710409Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
d08a4fb6b5babc3defc17752b2ae163932edd69b
END UTC=2026-10-28T13:40:35.4463895Z EXIT=0 SECONDS=0.0753486
START UTC=2026-10-28T13:40:35.4473906Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff-tree --no-commit-id --name-only -r HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:35.5327307Z EXIT=0 SECONDS=0.0853401
G3 committed exact set PASS (1 paths)
START UTC=2026-10-28T13:40:35.5352351Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:35.6119464Z EXIT=0 SECONDS=0.0767113
START UTC=2026-10-28T13:40:35.6174548Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --error-unmatch -- backend/examples/room_admin_wire_consumer.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
END UTC=2026-10-28T13:40:35.7054196Z EXIT=0 SECONDS=0.0879648
START UTC=2026-10-28T13:40:35.7064220Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log -1 --format=%an <%ae>|%cn <%ce>%n%B
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
Atlas <atlas@local.invalid>|Atlas <atlas@local.invalid>
test(ws): add authenticated administration consumer

Co-authored-by: sisyphus-dev-ai <sisyphus-dev-ai@users.noreply.github.com>

END UTC=2026-10-28T13:40:35.7910152Z EXIT=0 SECONDS=0.0845932
START UTC=2026-10-28T13:40:35.8005243Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks rev-parse HEAD^{tree}
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
f1da37b539ed8680eefc36ac2b23433556466b34
END UTC=2026-10-28T13:40:35.8821341Z EXIT=0 SECONDS=0.0816098
START UTC=2026-10-28T13:40:35.8836627Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks archive --format=zip --output=C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-3.zip HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:40:36.2106243Z EXIT=0 SECONDS=0.3269616
START UTC=2026-10-28T13:40:36.6780235Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-tree -r --name-only HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
.cargo/config.toml
.gitattributes
.gitignore
.node-version
.nvmrc
.omo/notepads/openholdem-platform/development-resumed.md
.omo/notepads/openholdem-platform/task19-final-audit.md
.omo/notepads/openholdem-platform/task19-final-gate.md
.omo/notepads/openholdem-platform/task19-poison-fix.md
.omo/notepads/openholdem-platform/task19b-boundaries.md
.omo/notepads/openholdem-platform/task19b-discovery.md
.omo/notepads/openholdem-platform/task19b-live.md
.omo/notepads/openholdem-platform/task19b-mutations.md
.omo/notepads/openholdem-platform/task19b-parent-qa.md
.omo/notepads/openholdem-platform/task19b-runtime.md
.omo/notepads/openholdem-platform/task19c-resumed.md
.omo/notepads/openholdem-platform/task19c44-audit.md
.omo/notepads/openholdem-platform/task19c44-parent-qa.md
.omo/notepads/openholdem-platform/task20a-parent-gate.md
.omo/notepads/openholdem-platform/task20a-pause-resume.md
.omo/notepads/openholdem-platform/task20a-review.md
.omo/notepads/openholdem-platform/task20b1-authority.md
.omo/notepads/openholdem-platform/task20b1-parent-gate.md
.omo/notepads/openholdem-platform/task20b1-review.md
.omo/notepads/openholdem-platform/task20b2-format.md
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md
.omo/notepads/openholdem-platform/task20b2a-recovery.md
.omo/notepads/openholdem-platform/task20b2a-review.md
.omo/notepads/openholdem-platform/task20b2a-surface.md
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md
.omo/notepads/openholdem-platform/task20b2b-production.md
.omo/notepads/openholdem-platform/task20b2b-review.md
.omo/notepads/openholdem-platform/task20c-architecture.md
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md
.omo/notepads/openholdem-platform/task20c0-engine-release.md
.omo/notepads/openholdem-platform/task20c0-parent-gate.md
.omo/notepads/openholdem-platform/task20c0-review.md
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md
.omo/notepads/openholdem-platform/task20c1-actor-departure.md
.omo/notepads/openholdem-platform/task20c1-expiry-race.md
.omo/notepads/openholdem-platform/task20c1-parent-gate.md
.omo/notepads/openholdem-platform/task20c1-parent-progress.md
.omo/notepads/openholdem-platform/task20c1-review.md
.omo/notepads/openholdem-platform/task20c2-final-qa.md
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md
.omo/notepads/openholdem-platform/task20c2-gate-final.md
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md
.omo/notepads/openholdem-platform/task20c2-intentional-close.md
.omo/notepads/openholdem-platform/task20c2-product-landing.md
.omo/notepads/openholdem-platform/task20c2-progress-complete.md
.omo/notepads/openholdem-platform/task20c2-progress-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md
.omo/notepads/openholdem-platform/task20c2-review.md
.omo/notepads/openholdem-platform/task20c3-architecture.md
.omo/notepads/openholdem-platform/task20c3-contract.md
.omo/notepads/openholdem-platform/task20c3-core.md
.omo/notepads/openholdem-platform/task20c3-delivery.md
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md
.omo/notepads/openholdem-platform/task20c3-run3-gate.md
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md
.omo/notepads/openholdem-platform/task20c3-run4-gate.md
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md
.omo/notepads/openholdem-platform/task20c3-run4.md
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md
.omo/notepads/openholdem-platform/task44-resumed.md
.omo/plans/openholdem-platform.md
backend/Cargo.lock
backend/Cargo.toml
backend/examples/export_chip_fixtures.rs
backend/examples/export_protocol.rs
backend/examples/room_admin_consumer.rs
backend/examples/room_admin_wire_consumer.rs
backend/examples/room_close_consumer.rs
backend/examples/room_departure_consumer.rs
backend/examples/room_http_consumer.rs
backend/examples/room_release_consumer.rs
backend/examples/room_settings_actor_consumer.rs
backend/examples/room_settings_service_consumer.rs
backend/examples/room_settlement_failure_consumer.rs
backend/examples/room_settlement_failure_native_consumer.rs
backend/examples/runtime_consumer.rs
backend/examples/support/admin_socket.rs
backend/examples/support/lobby_socket.rs
backend/examples/support/settings_scenario.rs
backend/examples/support/settings_service_scenario.rs
backend/examples/support/socket_transport.rs
backend/migrations/0001_identity_and_results.sql
backend/src/api/auth.rs
backend/src/api/error.rs
backend/src/api/headers.rs
backend/src/api/mod.rs
backend/src/api/room_mutations.rs
backend/src/api/room_mutations/input.rs
backend/src/api/rooms.rs
backend/src/api/session.rs
backend/src/api/stats.rs
backend/src/auth/clock.rs
backend/src/auth/csrf.rs
backend/src/auth/error.rs
backend/src/auth/leases.rs
backend/src/auth/lifecycle_tests.rs
backend/src/auth/limits.rs
backend/src/auth/mod.rs
backend/src/auth/mutations.rs
backend/src/auth/password_worker_tests.rs
backend/src/auth/passwords.rs
backend/src/auth/principal.rs
backend/src/auth/service.rs
backend/src/auth/sessions.rs
backend/src/auth/store.rs
backend/src/auth/store_tests.rs
backend/src/auth/supervisor.rs
backend/src/auth/tokens.rs
backend/src/chip_service.rs
backend/src/config.rs
backend/src/db/connection.rs
backend/src/db/hands.rs
backend/src/db/mod.rs
backend/src/db/persistence.rs
backend/src/db/persistence/transaction.rs
backend/src/db/persistence/writer.rs
backend/src/db/stats.rs
backend/src/engine/bounds.rs
backend/src/engine/cards.rs
backend/src/engine/chips/README.md
backend/src/engine/chips/cache.rs
backend/src/engine/chips/cache_tests.rs
backend/src/engine/chips/change.rs
backend/src/engine/chips/config.rs
backend/src/engine/chips/denominations.rs
backend/src/engine/chips/error.rs
backend/src/engine/chips/inventory.rs
backend/src/engine/chips/lease.rs
backend/src/engine/chips/mod.rs
backend/src/engine/errors.rs
backend/src/engine/ids.rs
backend/src/engine/lifecycle.rs
backend/src/engine/mod.rs
backend/src/engine/money.rs
backend/src/engine/nlhe/betting.rs
backend/src/engine/nlhe/betting/action.rs
backend/src/engine/nlhe/betting/legal.rs
backend/src/engine/nlhe/betting/round.rs
backend/src/engine/nlhe/deal.rs
backend/src/engine/nlhe/deal_tests.rs
backend/src/engine/nlhe/deck.rs
backend/src/engine/nlhe/evaluator.rs
backend/src/engine/nlhe/mod.rs
backend/src/engine/nlhe/pots.rs
backend/src/engine/nlhe/seating.rs
backend/src/engine/nlhe/settlement.rs
backend/src/engine/nlhe/settlement/awards.rs
backend/src/engine/nlhe/state.rs
backend/src/engine/nlhe/state/completion.rs
backend/src/engine/nlhe/state/hand.rs
backend/src/engine/nlhe/view.rs
backend/src/engine/nlhe/view/result.rs
backend/src/engine/nlhe/view/types.rs
backend/src/engine/outcome.rs
backend/src/engine/participants.rs
backend/src/engine/settlement.rs
backend/src/engine/traits.rs
backend/src/engine/types.rs
backend/src/lib.rs
backend/src/main.rs
backend/src/protocol/README.md
backend/src/protocol/adapter.rs
backend/src/protocol/dto.rs
backend/src/protocol/dto/counts.rs
backend/src/protocol/dto/lobby.rs
backend/src/protocol/dto/rest.rs
backend/src/protocol/dto/scalars.rs
backend/src/protocol/dto/settings.rs
backend/src/protocol/dto/views.rs
backend/src/protocol/errors.rs
backend/src/protocol/events.rs
backend/src/protocol/export.rs
backend/src/protocol/export/fixtures.rs
backend/src/protocol/export/fixtures/requests.rs
backend/src/protocol/mod.rs
backend/src/protocol/nlhe.rs
backend/src/protocol/nlhe/values.rs
backend/src/protocol/shape.rs
backend/src/ws/actor.rs
backend/src/ws/actor_close.rs
backend/src/ws/actor_close_auth_tests.rs
backend/src/ws/actor_close_drain_tests.rs
backend/src/ws/actor_close_tests.rs
backend/src/ws/actor_departure.rs
backend/src/ws/actor_departure_auth_tests.rs
backend/src/ws/actor_departure_tests.rs
backend/src/ws/actor_drain.rs
backend/src/ws/actor_members.rs
backend/src/ws/actor_settings.rs
backend/src/ws/actor_settings_tests.rs
backend/src/ws/actor_settlement.rs
backend/src/ws/actor_settlement_edges_tests.rs
backend/src/ws/actor_settlement_retry_tests.rs
backend/src/ws/actor_settlement_tests.rs
backend/src/ws/actor_state.rs
backend/src/ws/actor_tests.rs
backend/src/ws/actor_transport.rs
backend/src/ws/admin.rs
backend/src/ws/admission.rs
backend/src/ws/clock.rs
backend/src/ws/codec.rs
backend/src/ws/commands.rs
backend/src/ws/connection.rs
backend/src/ws/connection/activity.rs
backend/src/ws/creation.rs
backend/src/ws/delivery.rs
backend/src/ws/delivery_binding.rs
backend/src/ws/delivery_close_tests.rs
backend/src/ws/delivery_rebind_tests.rs
backend/src/ws/delivery_tests.rs
backend/src/ws/game.rs
backend/src/ws/handle.rs
backend/src/ws/handler.rs
backend/src/ws/limit_tests.rs
backend/src/ws/limits.rs
backend/src/ws/lobby.rs
backend/src/ws/lobby/tests.rs
backend/src/ws/lobby_live.rs
backend/src/ws/lobby_live/poison_tests.rs
backend/src/ws/lobby_live/producer.rs
backend/src/ws/lobby_live/tests.rs
backend/src/ws/lobby_parts.rs
backend/src/ws/mailbox.rs
backend/src/ws/mailbox_settings.rs
backend/src/ws/mod.rs
backend/src/ws/nlhe.rs
backend/src/ws/nlhe_transport.rs
backend/src/ws/outbound.rs
backend/src/ws/outbound_size_tests.rs
backend/src/ws/outbound_tests.rs
backend/src/ws/ownership.rs
backend/src/ws/prepared_settings.rs
backend/src/ws/presence.rs
backend/src/ws/registry.rs
backend/src/ws/runtime.rs
backend/src/ws/runtime/failure_tests.rs
backend/src/ws/runtime/ownership.rs
backend/src/ws/runtime/settings.rs
backend/src/ws/runtime/settings_tests.rs
backend/src/ws/settings.rs
backend/src/ws/settlement_port.rs
backend/src/ws/socket_budget.rs
backend/src/ws/socket_budget_tests.rs
backend/src/ws/transport.rs
backend/tests/action_bounds.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/auth_api.rs
backend/tests/auth_api/interruption.rs
backend/tests/auth_api/security.rs
backend/tests/auth_limits.rs
backend/tests/auth_passwords.rs
backend/tests/auth_policy.rs
backend/tests/auth_rotation.rs
backend/tests/auth_security.rs
backend/tests/betting_rounds.rs
backend/tests/betting_rounds/boundaries.rs
backend/tests/betting_rounds/edges.rs
backend/tests/betting_rounds/inventory.rs
backend/tests/betting_rounds/properties.rs
backend/tests/betting_support/mod.rs
backend/tests/cards_rng.rs
backend/tests/chip_bounds.rs
backend/tests/chip_cache.rs
backend/tests/chip_change.rs
backend/tests/chip_config.rs
backend/tests/chip_inventory.rs
backend/tests/chip_math.rs
backend/tests/chip_service.rs
backend/tests/completed_results.rs
backend/tests/completed_results/coordinator.rs
backend/tests/completed_results/edges.rs
backend/tests/custom_solver_actor.rs
backend/tests/database_constraints.rs
backend/tests/database_integrity.rs
backend/tests/database_schema.rs
backend/tests/domain_types.rs
backend/tests/engine_contract.rs
backend/tests/foundation.rs
backend/tests/hand_evaluation.rs
backend/tests/hand_lifecycle.rs
backend/tests/hand_lifecycle/failures.rs
backend/tests/hand_lifecycle/fixtures.rs
backend/tests/hand_lifecycle/inventory.rs
backend/tests/lobby_api.rs
backend/tests/lobby_counts.rs
backend/tests/lobby_live.rs
backend/tests/lobby_live/backpressure.rs
backend/tests/lobby_live/fifo.rs
backend/tests/lobby_live/phases.rs
backend/tests/lobby_live/recovery.rs
backend/tests/lobby_live/security.rs
backend/tests/lobby_live/wire.rs
backend/tests/lobby_parts.rs
backend/tests/lobby_parts_edges.rs
backend/tests/lobby_wire.rs
backend/tests/participant_snapshot.rs
backend/tests/pending_outcome.rs
backend/tests/pot_settlement.rs
backend/tests/pot_settlement/edges.rs
backend/tests/pot_settlement/inventory.rs
backend/tests/pot_settlement/properties.rs
backend/tests/pot_settlement/support.rs
backend/tests/projection_seat_ownership.rs
backend/tests/protocol_boundaries.rs
backend/tests/protocol_contract.rs
backend/tests/room_actor.rs
backend/tests/room_admin.rs
backend/tests/room_admin_wire.rs
backend/tests/room_admission.rs
backend/tests/room_cancellation.rs
backend/tests/room_close.rs
backend/tests/room_departure.rs
backend/tests/room_mutations/policy.rs
backend/tests/room_mutations/scenarios.rs
backend/tests/room_mutations/security.rs
backend/tests/room_release.rs
backend/tests/room_settings.rs
backend/tests/room_settings_service.rs
backend/tests/room_settings_updates.rs
backend/tests/room_settlement_failure.rs
backend/tests/room_settlement_failure_native.rs
backend/tests/runtime/fixture.rs
backend/tests/runtime/settings_authority.rs
backend/tests/runtime/settings_lease.rs
backend/tests/runtime/settings_modes.rs
backend/tests/runtime/settings_worker.rs
backend/tests/runtime_lifetime.rs
backend/tests/runtime_limits.rs
backend/tests/runtime_rooms.rs
backend/tests/seat_positions.rs
backend/tests/settlement_failure_native/controls.rs
backend/tests/settlement_failure_native/flow.rs
backend/tests/settlement_failure_native/mod.rs
backend/tests/settlement_failure_native/outcome.rs
backend/tests/settlement_failure_native/scenarios.rs
backend/tests/settlement_failure_wire/checks.rs
backend/tests/settlement_failure_wire/mod.rs
backend/tests/settlement_failure_wire/observations.rs
backend/tests/settlement_failure_wire/opening.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/settlement_failure_wire/transitions.rs
backend/tests/solver_cancellation.rs
backend/tests/solver_constructor.rs
backend/tests/solver_leases.rs
backend/tests/state_masking.rs
backend/tests/state_masking/edges.rs
backend/tests/state_masking/support.rs
backend/tests/support/actor_boundaries.rs
backend/tests/support/actor_fake.rs
backend/tests/support/actor_fixture.rs
backend/tests/support/actor_mailbox.rs
backend/tests/support/actor_settlement.rs
backend/tests/support/adapter_contract.rs
backend/tests/support/admin_edges.rs
backend/tests/support/auth.rs
backend/tests/support/auth_api.rs
backend/tests/support/auth_recovery.rs
backend/tests/support/award_contract.rs
backend/tests/support/close_deferred.rs
backend/tests/support/close_immediate.rs
backend/tests/support/close_progress.rs
backend/tests/support/close_wire.rs
backend/tests/support/completions.rs
backend/tests/support/database.rs
backend/tests/support/departure_edges.rs
backend/tests/support/departure_fixture.rs
backend/tests/support/departure_scenario.rs
backend/tests/support/departure_wire.rs
backend/tests/support/engine.rs
backend/tests/support/http_server.rs
backend/tests/support/lobby_actor.rs
backend/tests/support/lobby_http.rs
backend/tests/support/lobby_parts.rs
backend/tests/support/rejection_contract.rs
backend/tests/support/release_custom.rs
backend/tests/support/release_fixture.rs
backend/tests/support/room_edges.rs
backend/tests/support/room_fixture.rs
backend/tests/support/room_races.rs
backend/tests/support/rooms.rs
backend/tests/support/settings_edges.rs
backend/tests/support/settings_generic.rs
backend/tests/support/settings_mailbox.rs
backend/tests/ws_idle.rs
backend/tests/ws_idle/blocked.rs
backend/tests/ws_idle/capacity.rs
backend/tests/ws_idle/expiry.rs
backend/tests/ws_idle/fatal_storage.rs
backend/tests/ws_idle/probe.rs
backend/tests/ws_idle/rotation.rs
backend/tests/ws_idle/storage_failure.rs
backend/tests/ws_security.rs
backend/tests/ws_security/backpressure.rs
backend/tests/ws_security/handshake.rs
backend/tests/ws_security/hostile.rs
backend/tests/ws_security/interruption.rs
backend/tests/ws_security/ordering.rs
backend/tests/ws_security/raw.rs
backend/tests/ws_security/support.rs
backend/tests/ws_security/wire.rs
biome.json
clippy.toml
e2e/chip-preview.spec.ts
e2e/foundation.spec.ts
e2e/tsconfig.json
frontend/.npmrc
frontend/index.html
frontend/package-lock.json
frontend/package.json
frontend/playwright.config.ts
frontend/src/config.ts
frontend/src/foundation.test.ts
frontend/src/main.tsx
frontend/src/types/generated/.gitattributes
frontend/src/types/generated/biome.json
frontend/src/types/generated/client.schema.json
frontend/src/types/generated/fixtures.json
frontend/src/types/generated/protocol.ts
frontend/src/types/generated/rest-request.schema.json
frontend/src/types/generated/rest-response.schema.json
frontend/src/types/generated/server.schema.json
frontend/src/types/lobby-isolation.test.ts
frontend/src/types/lobby-test-support.ts
frontend/src/types/lobby-wire.test.ts
frontend/src/types/lobby.test.ts
frontend/src/types/lobby.ts
frontend/src/types/protocol-views.test.ts
frontend/src/types/protocol.test.ts
frontend/src/types/protocol.ts
frontend/src/utils/README.md
frontend/src/utils/change.property.test.ts
frontend/src/utils/change.ts
frontend/src/utils/chip-config.test.ts
frontend/src/utils/chip-preview-engine.test.ts
frontend/src/utils/chip-preview-engine.ts
frontend/src/utils/chip-preview-protocol.ts
frontend/src/utils/chip-preview.browser.ts
frontend/src/utils/chip-preview.ts
frontend/src/utils/chip-preview.worker.ts
frontend/src/utils/chips.test.ts
frontend/src/utils/chips.ts
frontend/src/utils/fixtures/biome.json
frontend/src/utils/fixtures/chips.json
frontend/src/utils/money.ts
frontend/tsconfig.json
frontend/vite.config.ts
frontend/vitest.config.ts
rust-toolchain.toml
rustfmt.toml
END UTC=2026-10-28T13:40:36.9463533Z EXIT=0 SECONDS=0.2683298
G3 archive HEAD inventory exact set PASS (472 paths)
.cargo/config.toml|18CAA08F632696861C59E483FB4287A419FBB5169FDA12B9998B7D92DE1311CF
.gitattributes|D60F352D0DB1404C70AFB4BB8B2CA3FD1C610572AA40720E8A0B7BAA7885418C
.gitignore|0F9C016490CF73671AE56BFFDB01FEA63C63C6B1C5505A882C392DB9244B3DA2
.node-version|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.nvmrc|73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F
.omo/notepads/openholdem-platform/development-resumed.md|26819B9D8B9E65210011ECAF3E6E6351C1AF24D9B104E871996E60ACCFC8684D
.omo/notepads/openholdem-platform/task19b-boundaries.md|037AC4CDEA29EEAFFAA2E42BA572979958C671617204248595EF1CEEE2933D80
.omo/notepads/openholdem-platform/task19b-discovery.md|93C32E9D6C3697B1417CF5F6B5FA0F015870A06079AC060E94F56FDAC3622171
.omo/notepads/openholdem-platform/task19b-live.md|B43F7BBC68464605C285FF55533F7C191A4DC0167AF835A57E4D7699540520E8
.omo/notepads/openholdem-platform/task19b-mutations.md|66E315402983B69006A68EE68A76558C859B3E48F1D7CE25DB30E90DC5D717CB
.omo/notepads/openholdem-platform/task19b-parent-qa.md|A3AFFD662C14A4E06E6D769A6CB49BE8BC08EED448A732BBDD2EC5DFE5B0A88C
.omo/notepads/openholdem-platform/task19b-runtime.md|5DA3197637B5CB06F94D473031187BFDEDC0334E83C333B0FC8DCA66CDA6B321
.omo/notepads/openholdem-platform/task19c44-audit.md|1EFFD2A83E080060607EA3D3A13066D4AE04E730396A305E793C428B4ACEC764
.omo/notepads/openholdem-platform/task19c44-parent-qa.md|0A07809E7BEE6A4CDDFF1439877062FDFF4EFEF7BA3AA0A1A97C3C9AE067FBB7
.omo/notepads/openholdem-platform/task19c-resumed.md|E42D621EF24E6517892FF3C48D76DEA2847334E59909FC91E6FBF74EC7330433
.omo/notepads/openholdem-platform/task19-final-audit.md|1AA779D1E5280D5A46AC1FDC70C20F75F8DFB6A6FBD7768197CE744812EE5414
.omo/notepads/openholdem-platform/task19-final-gate.md|E76C498EAF8C8F8002DCB4E4FADCF84A3E5DB61B7227DE099737865AD3C2CF7A
.omo/notepads/openholdem-platform/task19-poison-fix.md|8E711BCB013B8304AC18B6999DD5D5D2C277362B4A05823B3816CA123E014830
.omo/notepads/openholdem-platform/task20a-parent-gate.md|8B6D92788633DBEC6DB12F960AE0E84B4EAAF063B7693ED04DBE1773D5142527
.omo/notepads/openholdem-platform/task20a-pause-resume.md|3F61125314052BBB614E3DA89E8D5836BE1502F7CAE2ED7F72BFB1747BA15DED
.omo/notepads/openholdem-platform/task20a-review.md|472E1A0D7CC72FB6F87AD34C20C919562DF6EE7681EA5C70E96D679C492DCFD6
.omo/notepads/openholdem-platform/task20b1-authority.md|73CD133D8740A9D596A57AF665878ABEA6574F1B649F8A5E799257956E97AAE4
.omo/notepads/openholdem-platform/task20b1-parent-gate.md|A3A546A3F08CF7800616B86E36AD2925D05DD0A56654F13384723913708B8C04
.omo/notepads/openholdem-platform/task20b1-review.md|4FA1C40D705851829E9F82DA0C7C1361425BA77EBF5162FC4249EDF4E1AC71BC
.omo/notepads/openholdem-platform/task20b2a-lint-fix.md|04770C8FE9D1BBB0F9499773771AEBD6ADED79B284201CD2C231656409B62F09
.omo/notepads/openholdem-platform/task20b2a-parent-gate.md|1CBBA8E5D790B828D1E6F257097F85B92B270035E5D4C69A8142691EFD8DD172
.omo/notepads/openholdem-platform/task20b2a-recovery.md|13C12689CB5189B040A1C5AD90BD701DF926DACBF93A2829D2E153830B78B52B
.omo/notepads/openholdem-platform/task20b2a-review.md|205BDB63EDA1DC624CC426AF4EC63D7D889F9B05BE4EE9FC417AA90F2CD0C5DF
.omo/notepads/openholdem-platform/task20b2a-surface.md|194AF4DCAC2FB8D0028A0BFABB8544E6EE55A23ED44D104186398625BBABAD05
.omo/notepads/openholdem-platform/task20b2b-parent-gate.md|469580A951681D751D5B7BA27F508266C30F7BC2091A196CD8E9B443C6B891B4
.omo/notepads/openholdem-platform/task20b2b-production.md|5FC8ED67F8F94ABE4695A2962900611B0C832AEF22B2B744BC8258AEAC369217
.omo/notepads/openholdem-platform/task20b2b-review.md|A65B52EAFCF6B409501BE422B615904E6398906B1E54F634350088FC8E9E19DB
.omo/notepads/openholdem-platform/task20b2-format.md|56866B0CDCE99140405FC412E69DD1FFF28DF4924E2875C62DA50BF71BC43E6C
.omo/notepads/openholdem-platform/task20c0-engine-release.md|DBE89B274B9C65BBEB28D8305B6A257ED77B68D24E1AD4E2615A05BE2DABFB25
.omo/notepads/openholdem-platform/task20c0-engine-release-contract.md|BC7DC3E99A731D7B2551297481A78A84A65E14A030045F788B18716456A6354D
.omo/notepads/openholdem-platform/task20c0-parent-gate.md|BC76B29D5B7A7996313B2B6EB1D7A52B16B9D645B70B29E2D8F820C87574BF94
.omo/notepads/openholdem-platform/task20c0-review.md|2FF25058F472C70FECBE5E5D762012F0DE2C4720E474FE1C4DAAEF9FA037E4AE
.omo/notepads/openholdem-platform/task20c1-actor-departure.md|847827C6D1288F30E04DAF1676D00A45D46D8BE237EADF0A6CFBDD219A464CD5
.omo/notepads/openholdem-platform/task20c1-actor-departure-contract.md|3793E706B5F44919C4DDDA7FC754FF5E503528DCB6A0D82303B7FD7CC523CD56
.omo/notepads/openholdem-platform/task20c1-expiry-race.md|EE02D6BB585813455B71C4ED3DB1C1458432211D0DC2E8EDC8DF3506D98FB408
.omo/notepads/openholdem-platform/task20c1-parent-gate.md|D963CF55FF02AD17D4DF0A8AB2F20934F1A59BCDBB5D69BF674356814B0536C2
.omo/notepads/openholdem-platform/task20c1-parent-progress.md|D415DE9579FAF24ECDFA2ADC8D1FB69A23D4F4F92A5ECFE16BC9E755E921BBBE
.omo/notepads/openholdem-platform/task20c1-review.md|B13EA53A302739F13B86EF11A0F4CB0ED0F82DD0E3D937529CBDE5F52C8B53F5
.omo/notepads/openholdem-platform/task20c2-final-qa.md|322B527754F0F2EA33F0FBB07C2277883083A4250257C4692484E3EDD4CB06CC
.omo/notepads/openholdem-platform/task20c2-frontend-gate.md|5FA57204913E10A6041E2D507348F6171F4491E922BF00DD183789B188EEB396
.omo/notepads/openholdem-platform/task20c2-gate-final.md|B0EF4C6B83CD68A23F2556F0D81524732A42851742477595DD62951A544A373B
.omo/notepads/openholdem-platform/task20c2-intentional-close.md|B3FC9A8EB20283DECF6288ED2767BF74AA32DEF466BF3F11678CE33564866576
.omo/notepads/openholdem-platform/task20c2-intentional-close-contract.md|5968F63BE65F0453529EC393190C80C80BA8233A9FB5B6A0DBD8B73E1CA543E2
.omo/notepads/openholdem-platform/task20c2-product-landing.md|399053E9FC644BD60A87390D7E8DE3054FB57498A84E60A5FFF9C0330A62525F
.omo/notepads/openholdem-platform/task20c2-progress-complete.md|F34055D239176CB2DF70903FA2A3D962D40B6A586CF115E23E3FF5081BF20101
.omo/notepads/openholdem-platform/task20c2-progress-fix.md|23A2C1BD138C2BCA4F7FA58C8AFC1771225847BD545A36C7F2C786E18D60CAAA
.omo/notepads/openholdem-platform/task20c2-rebind-lint-fix.md|A6D829AE069175BCAD1D72843B149AB42E02EC472F7425A6E67A3D068BC18635
.omo/notepads/openholdem-platform/task20c2-rebind-proof.md|0646780B583B29E193F9393078D4A0C19791FC213AE53437FFE7C31AA3FBB066
.omo/notepads/openholdem-platform/task20c2-recovered-qa.md|22D431C24D13CFC9EF7A1D64BDDBDD96675523EFE3C2B1EE75CCF02989A44C45
.omo/notepads/openholdem-platform/task20c2-review.md|29273D708129ABC5A39D4EAF26F84F327906FF97E12EDF922A844861AE77684B
.omo/notepads/openholdem-platform/task20c3-architecture.md|0421061527039512BDB0A80CE55DB22405D83E43C03FF60F32304A1CC57D7A86
.omo/notepads/openholdem-platform/task20c3-contract.md|3122117F5DF87DC053A1EC38F12A83F89F6D90DFBDC1C974DE3133016D3C9507
.omo/notepads/openholdem-platform/task20c3-core.md|0C7367F18295241908E5665222FBD4DE998EA93B199591B116144C40AE18CF37
.omo/notepads/openholdem-platform/task20c3-delivery.md|07399D313D6041A5566AC2E7E423A6DF3A23E9081762B9932B4969C5A7FC7219
.omo/notepads/openholdem-platform/task20c3-resume2-private-proof.md|5883067081EC43DC5E2F8EC1590E32991ABC00889F6B515C4F1BA50EA60A7A01
.omo/notepads/openholdem-platform/task20c3-resume2-strict-fix.md|38493AB213E275F9D0286C055FCC1E88AC0CE7544ADC24DB8E5AF18C568507E0
.omo/notepads/openholdem-platform/task20c3-resume3-native-execution.md|FACA791FCE79EEC719E26AE3196A04E6C9E519AF4F769B70ADA0D8071F217FD3
.omo/notepads/openholdem-platform/task20c3-run3-commit-plan.md|5427CEA9E59D7B6151D46F29DAF69B903B142F912D2DE699100A766F9869BD28
.omo/notepads/openholdem-platform/task20c3-run3-expiry-fixture.md|535A8349533FE4FB290B172D3F300FB60EAE9FE1F535489344DA01E3596E271F
.omo/notepads/openholdem-platform/task20c3-run3-final-qa.md|9C53D3F07E64B4C35F4F08A2A218970C63DEAC4C698FDE609BCF32F411D15E31
.omo/notepads/openholdem-platform/task20c3-run3-fixture-recovery.md|9D869CAA2DEC0B88C8E3A0B8B5430F4A13A62EA59647154B81D18E35E9D9CD9A
.omo/notepads/openholdem-platform/task20c3-run3-frontend-static.md|DED97E4B3F27C308F914486D2F8EFC95B450329745221658AB1DF7537E4E1586
.omo/notepads/openholdem-platform/task20c3-run3-gate.md|93242720FFE6449FA03A80347510BD970BB98BE9115BA59CDB073D6563C3C59B
.omo/notepads/openholdem-platform/task20c3-run3-parent-qa.md|EB127926C259A77BDBAAACEC724A9FDE91A2ADDB5CD1BDDD629186E385416705
.omo/notepads/openholdem-platform/task20c3-run3-private-strict.md|23D76118D52878DCC2B0237951D12A3083EB3CDC3E9AF74719DD5292F5398E4E
.omo/notepads/openholdem-platform/task20c3-run3-wire-execution.md|7DBFBAABA528E06374F2FC756245D51B55331C906E5A4218F872CE32CF33706C
.omo/notepads/openholdem-platform/task20c3-run4.md|13992E7C560028D01AA1E258C19B92AE9C4091508F55362D67292E795075EF58
.omo/notepads/openholdem-platform/task20c3-run4-gate.md|E99C5957A200D14A150995D90178E310115A3822F93784B58F73DF8665428EE3
.omo/notepads/openholdem-platform/task20c3-run4-product-landing.md|8A0ABC9B28679B53748975C0F75FA85EA9D57C20F77C3B0AC7D552744209B121
.omo/notepads/openholdem-platform/task20c3-temp39024-identification.md|C113549E976EC332971F862023FA0F03F7D538AE1BB2BC2BEFD79912BC985833
.omo/notepads/openholdem-platform/task20c-architecture.md|DB7D595F9C697694AA74DAF2437F6BDAA0D5AD0CC7416BF20A76C522DA6EA3BE
.omo/notepads/openholdem-platform/task20c-ownership-boundary.md|7880ACF18DFD702EF4C8676A90CBDC6B0D4EA9901B936FA3144452AFC86796E9
.omo/notepads/openholdem-platform/task44-resumed.md|E994F2F5009212C6581C024E1009599B8A7D11088DB1899D75322FDE411089A6
.omo/plans/openholdem-platform.md|3AFBEF3E382E1471C73586033944396D78C5B892A34F74FDE9941FA10CB3FACB
backend/Cargo.lock|82B4995094CB6A3B3A66341A16381007445637743AE78773A540401962A695ED
backend/Cargo.toml|734DEFDB50CBD0E9D2F5EB332A41F95FF0DA242D57BE6C0BD4330A67A8EFE96F
backend/examples/export_chip_fixtures.rs|107312BA3BFCFC088A13C5170DA268CD9526C905783B669109F90541DE8EAB6F
backend/examples/export_protocol.rs|5A443F027976E738DAEEA746BE5ECB14AC7347B0956D5EF39B3F07BD6E14891B
backend/examples/room_admin_consumer.rs|26AF1DE0C5A1D70BCC911277EF50B9530ED595A0D7AA9DCEF0808C7987D70367
backend/examples/room_admin_wire_consumer.rs|323359038A9D4D5049C2FE532599C57E23DA6CCDE070E10AFB105943380665CC
backend/examples/room_close_consumer.rs|907774CE6CDCA221AB423C7A4A881B6B63A73B70E8DE2B0CDE50CBC05B5C91D6
backend/examples/room_departure_consumer.rs|A5F009026390C724BFB8255F0D4E847D62221F78812908E97EC9564B74A5B78D
backend/examples/room_http_consumer.rs|A08C6EA0CB8725E4F402AD7D695855BC6EFC701158BCE975F924035B64B389AC
backend/examples/room_release_consumer.rs|A270B7C21E59C6B5C3FB0665D55D19EC753782151452251CBE4FF5D0B2ECD210
backend/examples/room_settings_actor_consumer.rs|6FB7516CCA79A26FDE0F006AC0CB34FB279C58F866BD1F247181F2BC28BF9039
backend/examples/room_settings_service_consumer.rs|8C89AB9088FF3C02E2CA3BDD259FB2307FED0ED3372EBFFD777063C4FC1A0DA4
backend/examples/room_settlement_failure_consumer.rs|3AF4742A9DA56E24064C319EF37028C3D2A21AE46A5810D8AC0706CA6F139FA9
backend/examples/room_settlement_failure_native_consumer.rs|06A5EF97D8377E38F459DD13FFCE6CCAEA910F33B43C6FCE504911EFA73AD648
backend/examples/runtime_consumer.rs|AB70785A0B577668118499A750255520ED8204D82222334966CDD12BAF8F3797
backend/examples/support/admin_socket.rs|47FB8821DF83E3F82D8858657DB35E8AA1BB4B0E83876C68064AD021FABEF2A9
backend/examples/support/lobby_socket.rs|77612D014876CB420E915C66DC1B6EF6F76191B03B62BFB485DFFB109FCF7DC2
backend/examples/support/settings_scenario.rs|446A4F3F36D41BE2646D532A30F4D586D3335663A982365A5EBF952B8CA4EA75
backend/examples/support/settings_service_scenario.rs|DE7C60C3D732B8F2D8BE34E040D7D21229BDF4DB80F744E455AC4D734867447C
backend/examples/support/socket_transport.rs|F2BA31EEE9C70C1CAF4750F9F341F6D20FFA180E18AB33AEF022737C736CC9F2
backend/migrations/0001_identity_and_results.sql|E4E70F942D7F33EE8B32426C091698F59BF82C74EA4065069CA9EB9D3A5EB27C
backend/src/api/auth.rs|5A7A1E7F8C6078676A830196533AC2AD5B11132565AC5E7EA295328EF9422191
backend/src/api/error.rs|8E7B895DB00856B5B9DF331DE3A7D34768EF8FC948A257D377F60DC9C0148ED5
backend/src/api/headers.rs|28E083CC3C8EEB0685AD324C3113C54156FAF3F9E7B8BEEF9B8726462B1CAE95
backend/src/api/mod.rs|A909B17D1D6066CB8AF6CAE478EC833A9DDC3623137F84C287CF60721C40A9BB
backend/src/api/room_mutations.rs|DFC8A787E7F98DAC3A183A4E9C75DA506D1FBA458A4A5DAEA3F0F9DA7981B2F9
backend/src/api/room_mutations/input.rs|3E0AD577D82D76D3264A19B0DA8CDA297AE12619BA8861AB0CB3C7AD4E4414DE
backend/src/api/rooms.rs|7DB3F5034E0B6D7A8357E15ACB52B3860D083F00AE084DC745DD8A38A698D7EC
backend/src/api/session.rs|80098A6AB36DC62665A2EA5BD5D2494C9D7434850F4BC27AD9371636B6BC03D3
backend/src/api/stats.rs|C4E1E1779B09F7E1BF12895D0875E94934B801161773BAA704932D83BE94C418
backend/src/auth/clock.rs|9A863D091A1531B41EA031E97B04AFD4BF909ECE03BC2E493AF63E6AC83537ED
backend/src/auth/csrf.rs|F4A22D5D20A8ECDD9F5EE8385848F97C4111AF48EB952D793A2E3DBA487B7D0D
backend/src/auth/error.rs|E77E05C99CB06ED493FD31A6838DC55F595FF525C37B38597C5E2C946B9868F5
backend/src/auth/leases.rs|E46E459921683EF3640DFFE047D9FD942BB61126AD5D4A07929FF5006FDE36F6
backend/src/auth/lifecycle_tests.rs|03FF06640BA226CC17B60820A0BC7C9319CE53E7F20819E5370C8CEDCE2F967B
backend/src/auth/limits.rs|EE7B7FD992CA6A3F785431602E03603E9D2899F1ED2F3ABEB4244796CB35B14C
backend/src/auth/mod.rs|DC6F60C158A53F78514011B6CAE7F89688EA465186251D2FDA2F236BEA903486
backend/src/auth/mutations.rs|CE90DFC2569ECCBE068CC112F1F416EACFB4FA3C380DE187BA3C7819100D400F
backend/src/auth/password_worker_tests.rs|4041026119FCB51D8CD12160979FA6174FF1DDD9EB279F752941B23C1693CBBB
backend/src/auth/passwords.rs|32C8261AD554B60D6B9EABCFAD5AD65FAAEAC9E9BB39D1BF259DA57FAB4B194D
backend/src/auth/principal.rs|4D8EA93169545E7462B5534717193B18A0232CA7F7974C3FCB03D714A75B9C8C
backend/src/auth/service.rs|204D2142434DCAC2733DB8D87460AFA0515EFBB2BE2D5CD83A61E349FD01038B
backend/src/auth/sessions.rs|26647BCD83122B64685FF0F51E442452C93FB9244925E40F9C7165E079D491A1
backend/src/auth/store.rs|99AF094F17D9223163B35B44149B440A8E4A4D60852FCABEB2DB7D32D369DBDF
backend/src/auth/store_tests.rs|84CBFC9B3B905C8E162A3D638634BAF915CC1E941BD69ABFF90359870576ED09
backend/src/auth/supervisor.rs|A09D6172AB29EAECAB935D1A90080B77B99ECE352D974FE1F70DA013AFDC76BF
backend/src/auth/tokens.rs|513CEFD42A5D638B22A67B362487D7B45B29E9612403795A3342A7C93F1D8FEB
backend/src/chip_service.rs|C29B50D50405F52E409F0FE1D7981CE5336BC150391998255B03FC042F0A2738
backend/src/config.rs|9CBCB3464A36F1012FFB43AA823B59591DAC5ACC873003EF7712BD9E1D8B7565
backend/src/db/connection.rs|92322069BB28F6BF0CBCD92D8859E2C8ACE6901D90DAEC9B929470140A2C75AA
backend/src/db/hands.rs|BD9F91FADF0A4259A9CE837E850090BCE234E9A0D288C2E578A52F7F4E604F79
backend/src/db/mod.rs|2792447A62E2018004835E3587E8851BCC5FFB77220EC5D33300CA217DF87E21
backend/src/db/persistence.rs|8007C14324517A9D267C0EA0EE9887C148DD9AF3CD785489A8032C88BC9E0478
backend/src/db/persistence/transaction.rs|267382E4962061C29CCAB4C76D990EB68EB78A00CEA8277884F3F3A972C2F3DF
backend/src/db/persistence/writer.rs|3AED787DC9409E60A29C6B029207C10E77E337EB622E27C16893E526CC7D1FB2
backend/src/db/stats.rs|4EBFA55B1396287985852E338DCFC1142395F3B254C8575A9973EED3C5F8D8C8
backend/src/engine/bounds.rs|0DD75CB4DBDCE4C723F937C54809C2C362008C5BA8CBD860DB8B714A1D621490
backend/src/engine/cards.rs|13246CCDC06514450ACE2DCB93B0E97917FCBB06844B5B1344179D101C766C51
backend/src/engine/chips/cache.rs|A51948B12291752020662446D03EF2EAEC74ADBE6BB660BA723664B5B48126E5
backend/src/engine/chips/cache_tests.rs|4106C1C73EC3A43ECA49F346CB65F3ADC7F651D497A1CE6A617D3D34CC0072F8
backend/src/engine/chips/change.rs|1E517450A5E3CEEE853B439CCF12F058DF83D85AE299222539D64E5C62D3844C
backend/src/engine/chips/config.rs|733F33011053BC87E0307E0E0F947BE4A4D6360CE9A37D64AF0AC5BAC9D9BAD2
backend/src/engine/chips/denominations.rs|BA37072D700F0BDDF9F4F36A2B0B26F3880FAD7B1538C1252C454FE3338409F7
backend/src/engine/chips/error.rs|47431E546A21523154FF20D7E3418A34C5DF61FA216553E3A93E9393C90D9853
backend/src/engine/chips/inventory.rs|30D4FD07437CBD814D71A3C536D732239CAABA29AF358335C23B2F8E6A84F5EA
backend/src/engine/chips/lease.rs|AD7FFE6D05A13059EA442DBA80A1FC14C1E66D5FD78267F5F229BCB7B21F20D0
backend/src/engine/chips/mod.rs|DE73DE3D223B4428727748D87CF314600881730D192CA19E7794FE5DCD0C0F4D
backend/src/engine/chips/README.md|F604BF378CF6BD974A36A8645894790A0AA7C21DDF6CC461C495B1562DC09E96
backend/src/engine/errors.rs|C9FC2FF67A7F60D3B47A7C7FFE36BE29B397207AF6E7BAB46D480C1D0394174C
backend/src/engine/ids.rs|908C0A5347158CA822003DFC9C12790DC1AB39E30D8B7B2110645C452B1FFACC
backend/src/engine/lifecycle.rs|37BCC3887E8BEB1D0DAC1C0FA070EC9B9574353B342B933E08BD2A6AB8EF2B14
backend/src/engine/mod.rs|34D7D5B3FC2A4A2B409CCB2E6232E2667D2C5244C05616E5738C111910F32E0E
backend/src/engine/money.rs|A44024C8B4056F10D297F23EA5F2034B3C0EBF59C385F54ABC3991E8F4E25E15
backend/src/engine/nlhe/betting.rs|5B384D1935CC98347FF32A889ABB8DF4EE3E0B9018CE43F2D09C039B5480368C
backend/src/engine/nlhe/betting/action.rs|0FBA2B16933AAAF5C40AA3CB555828301420652ACF97D1A90390D206AF179A18
backend/src/engine/nlhe/betting/legal.rs|43BAC880E3C7B495531AB1E238D0AF36068038533407D0099CF90E00A0FE367C
backend/src/engine/nlhe/betting/round.rs|4479A85972EED47FC4F19C44495B3F7701B6DB38A164AE4C349F08012AF9ECF3
backend/src/engine/nlhe/deal.rs|992B0AB6AF9A55710C58733F7FD923112E3C1002F7E0BFCBCAAFCB2DA34919C8
backend/src/engine/nlhe/deal_tests.rs|175DC5F01748FB3D3AA924166406E5D4D6531E20B1F376D5ACE6728D39C539B4
backend/src/engine/nlhe/deck.rs|DF9A928E9ED17F01A733851895D420AD87E0E3A6CF58D31A51009E1170FF7AA4
backend/src/engine/nlhe/evaluator.rs|4035B1A02368708E639EBD32CF0DF5E44601337F73B49E32A91BE2CDDD046088
backend/src/engine/nlhe/mod.rs|23FF2C7EADA899FE8FA5A95A33F9133640DC173C66E970401542AB7DA08DF1CE
backend/src/engine/nlhe/pots.rs|64F7DA7F536EE316F72BFFFD304372321881ABD70AE719FB4F9585265E286B28
backend/src/engine/nlhe/seating.rs|016CC91FB0554C9E414432675972A69B3554408341B87D7CCC9DBCC063569E91
backend/src/engine/nlhe/settlement.rs|505C07C6F39A64CB6547C632BC176BD2BD84EDC0796732C00167B110C00B09A8
backend/src/engine/nlhe/settlement/awards.rs|0FA6388D7C79E74CB7EAFEC92C2FF2E0777E86DA811658FEA459B85247D27D0A
backend/src/engine/nlhe/state.rs|B4A7039335408D89F092AC9B1654C6AA9B105ACC749779215360FAFC8740B8A2
backend/src/engine/nlhe/state/completion.rs|E20A4C7A09FC9317B2C00ABE5B470FB26DCE1811AB41B3C1889997E2B2A71243
backend/src/engine/nlhe/state/hand.rs|7E049A55E05DAD014BB718953BE7C08CF182D509F85CBA63CAE2E99A2103DA13
backend/src/engine/nlhe/view.rs|C6EAD74258FB9FE11DD5332C1D7EE820570CF2F4A194A2C518A71D136F52D8C6
backend/src/engine/nlhe/view/result.rs|701B7F1CE0B6322CBF880ADB69341E3B7FEA286022BB1EC51976DD54DE5BE1E3
backend/src/engine/nlhe/view/types.rs|240AAB1A9CAB119A3B41F268E57D848F4EDC7A04600737CA367942228F144426
backend/src/engine/outcome.rs|24E6CE66201BFF54197A469DDD43D1FA63CB060CF40211BC2FC22EB5A274846E
backend/src/engine/participants.rs|456DAA5CF774BF55FB1FC619A436A370F82CA707DB672D796E322A2845A7BB94
backend/src/engine/settlement.rs|8CF69B804A9A791F5CF28138D7C15986A850C4627DDB2F3CCAE955CC078FB279
backend/src/engine/traits.rs|0D7A69DE3AE90CEEAE47F3602DC9A0B5B78AA4C764C3D1FAC991ECB1CA289C04
backend/src/engine/types.rs|2F36B7A82B33BAA275132C92B5C0F046355A5DFE12580DB2A909323A92145CFC
backend/src/lib.rs|D1FB1F821AE679CE53DB9F12D2FADEB52EF3CA30866584B1AEB944EF7717B2BA
backend/src/main.rs|57DCDF6A0AC958140DB3122994E7419B20C75F4DCFE4818846E54456DC07111F
backend/src/protocol/adapter.rs|FF9734A5396C61C95032B91F1FD069DF63D48EF7D9705849A3DEB50EDC272E65
backend/src/protocol/dto.rs|18BC0E6D4F455601F77A322989D51B1C3E7D9F988D98005591F895220B54AD61
backend/src/protocol/dto/counts.rs|DD04817B10DFFFC3E1D02A5B2A5C4C21C8EF5DF20F162215B3C1102EFDE40546
backend/src/protocol/dto/lobby.rs|50B96DA1349087FD7368B991A5D081CEF8DB5AC0F4E9AAEB99CE9C1A858376BB
backend/src/protocol/dto/rest.rs|F0843CE92438A03682898AA29E99B8FD0F6D819D55C334CDC7BB6B9F4312197A
backend/src/protocol/dto/scalars.rs|4B77D9A46B1F90B2C772DAA3C2CDAD4D191A2500B779A38672EDAEEEDDAA1F3F
backend/src/protocol/dto/settings.rs|2D2C9F74B6F1386A4E68871206B11682EDF7F67592BD740F88C00A35F146E1E1
backend/src/protocol/dto/views.rs|0B3200F717A5EE3C510F6B170FA720DF03B2DC11286FFF15F3974847192B15B0
backend/src/protocol/errors.rs|18D17CA67F7C785BF4FA9D7A7296725C5CCB18527F3F4C2B3F1881C22DE80FA9
backend/src/protocol/events.rs|F67E6F609F82B399BCCDB01641868311A9B466C89B4607A9F5FCA9DB85B241B3
backend/src/protocol/export.rs|3C31D339BAFD361D5BDDF2B4B661D9A094D8E41617836E4665E0091AAE73B6B8
backend/src/protocol/export/fixtures.rs|2F61C5A2BDB96E654858F514AD00281A3F35A6633214D74D8AAAF3FED1D735C1
backend/src/protocol/export/fixtures/requests.rs|6AC781DE2692FC92B937AFC54C284843C2DB062EA1A93CC16F89DE678BA37C49
backend/src/protocol/mod.rs|BA940AA58324377C33D22D92DAA1D2D895B7893160F4BEFBC35DF24C2DFE19B0
backend/src/protocol/nlhe.rs|AAFE3341B126E1D7484CF7853FBC4D48B0A93147C0809D877B3DCE2D620C6840
backend/src/protocol/nlhe/values.rs|86472039F20752A824B3029E1DC98839E6B2A412D1F248EC4261EED2CEB6F4FD
backend/src/protocol/README.md|7EDD6A9B77A5A80BE57C3775D3AE19202D39E97E67AA3B46AA4E8282EA4C5953
backend/src/protocol/shape.rs|251FCD8E7D12BAF82FE987D7D5BD102C3D6815B5D77D7522BED0BEFC78932F2A
backend/src/ws/actor.rs|995609DC4F18FD9DBCC55ABCF103DEE4E1BDD40E57D4E135CB7CDA292AF5A8C5
backend/src/ws/actor_close.rs|49523134F33912DE90B2D3D980533A5CBCBABE6A0B702BAB6DC701C04BE1DA2B
backend/src/ws/actor_close_auth_tests.rs|A50BD4E00603EE94CB8A8F23D4B1974951C9B56B2B8CED9515B4535166D8473A
backend/src/ws/actor_close_drain_tests.rs|1411580757192ADA101FFE2A345F26ED65798381BDA2C2C6C9197C28EAEE9773
backend/src/ws/actor_close_tests.rs|F43D11467DA25CD6986AB3AF4DF9A18C46772018766DB81176B94C538347A52F
backend/src/ws/actor_departure.rs|1290E7D409D838032841EC482B640D07B5AC0C4BE4654C010535BB200A5FBCF4
backend/src/ws/actor_departure_auth_tests.rs|3B3594EB1BABED8BC9F18A0507CF6F61A3835AAD6DB9CABE46433216CE9E6805
backend/src/ws/actor_departure_tests.rs|329EE6C7CC54DB5A71B10959DD9206FE8C97FFA695E9865E94D41AA1AE60B6FC
backend/src/ws/actor_drain.rs|0A05E55BCB0EF20651440A3BBECB903F37AA64814BE523C07246544E84772F06
backend/src/ws/actor_members.rs|D503FF5B758B5AAC3FC2AE74C4EF06E8F0BBE3C212C0FCBC005CC47618001756
backend/src/ws/actor_settings.rs|E2F42507D1339588E7E0307DB73EE3F995F1DB668A55705C5313D33DF1AFDDB2
backend/src/ws/actor_settings_tests.rs|229B66231ACBDCEF4C62E4902BE172793DF7D08F46441E61260405CA97E077C5
backend/src/ws/actor_settlement.rs|7F289136A7E4FA43264BBB7F73EC48CA3F66F1A69777D07B853267664A0AE9DC
backend/src/ws/actor_settlement_edges_tests.rs|CC6B5D2106249F840A5478E729D8DDF7016DCDA71B70199A1010BA4AE2ACA837
backend/src/ws/actor_settlement_retry_tests.rs|77789B9F5B9FB7EF2CB01430B19A00B07353E6D1DB7EBCC09DBA1FB21B140938
backend/src/ws/actor_settlement_tests.rs|38854D6CC0AE5A06CC8BC61F47CD009F3439092668B9C9FE17B2F51A78CEED91
backend/src/ws/actor_state.rs|CDF17C76BCE9789E9334E2439C78F8AC2C304C4A74555387CE535EBB14B721B9
backend/src/ws/actor_tests.rs|0D074894F7A0DC7D776F80EEB038ACEDAF3621658DAF40230892D6079623E5F2
backend/src/ws/actor_transport.rs|C9481CC358371670350FF6E1AE0EBDD7A1793022815AACCF26BAFEFC308088B4
backend/src/ws/admin.rs|B7D15DFB263C92C5DDC43DE9B56DD85E18BB7A326AAD0564872A4252F74D0F75
backend/src/ws/admission.rs|181396DE2C66FAD03EE7C28AE19038063E610859B586024FCFFED95F41D30BDB
backend/src/ws/clock.rs|ADDC98C69EBAEDE84E978E0C63389331785CE3F7F99259461D051D50F5E1DAAA
backend/src/ws/codec.rs|B00BF6815F0FB02D1341AD24518A5878E6F84F6A6B89B2C356DC7F77E7EBF4CA
backend/src/ws/commands.rs|9CC4433B9D7295CE0A75B51E5B4A6A0CA70FF493C63624A92AA36E1B57D9F200
backend/src/ws/connection.rs|30F980D387A138F35F813E668D6351C87B979E12CD0F290F1B2B26C7701C96DF
backend/src/ws/connection/activity.rs|78FDEEB9DC76A7E722D9A1D6A9FA7DCBDA1AF0B74FD33C0EEC9DCDBE8A2A9879
backend/src/ws/creation.rs|DB49923A04125CA97CEA09312D16BE526D93787F98E32F6C1FD2EB8E73FFB13D
backend/src/ws/delivery.rs|45AFAB2FF1856F6F9A106E2478809E8C582747912269EFF4663FD63FD2685466
backend/src/ws/delivery_binding.rs|AA81C38B2713C56CFCC214F5E774687126BE2BA0AB866A5E6C97211885F49910
backend/src/ws/delivery_close_tests.rs|6DCBFA8E790209D70A2FF9A411A0B3CCF8B268407E1B3E910B498ABD9BE85D7B
backend/src/ws/delivery_rebind_tests.rs|8D01B0546B10D6A7E0931137CC448CA5A5165421B36F067DBD63EC9849215B85
backend/src/ws/delivery_tests.rs|4B5329DA2607E98E5EA9A897212716B249DFD58AFD2627A3B13622E7295AFB48
backend/src/ws/game.rs|DA09771D80DB7924A100941D75572FA90EC813251C11DC1C236C199CAEEDB9CD
backend/src/ws/handle.rs|4A8AE39B6F77685460692751F0AA646A387F066967BF6270C138A74892EB8E86
backend/src/ws/handler.rs|9C3538C42D7D31ECF5D5470317315D8E2380D571C6AFF4E8EC85773E0CBBEAE1
backend/src/ws/limit_tests.rs|C143388CF369C834183EB9669C407E6E55C40128634DA0945C5142A509ABCB0B
backend/src/ws/limits.rs|D5D07BEFB63E0ADDE516E5D184908AB3AE65C29DC40BB8218A2AA03F3EEE024B
backend/src/ws/lobby.rs|27535FBAE573C826CCD7371E0F7CE25DC9D255B5A9EFD5F8B0607AA346C9C218
backend/src/ws/lobby/tests.rs|113C3E6F3BAFC69AEDD93B50A77D9D3125723B990451A3CA545ABED7352C074E
backend/src/ws/lobby_live.rs|23D67E9DF4C83C3C2AF60469757B95A6C7D6EC791590D076AE1ED566431E7F51
backend/src/ws/lobby_live/poison_tests.rs|B0E2A0ED2518C22C1AB60579566A3775FFC6DC17AA4AE88695607D1188E66129
backend/src/ws/lobby_live/producer.rs|17712D3821E7FA54C0D4E3688CE8A92584E400B0B0B114EB83F642E02FBF34F0
backend/src/ws/lobby_live/tests.rs|23533A480B7F77D4581686CE41EBCADE4F82ED539C113BC393B549B681CBFDAD
backend/src/ws/lobby_parts.rs|EBF55EDB8683221D6F22468A29623F3A2E468566CC18E0443BD7B18E08B047C8
backend/src/ws/mailbox.rs|AE59BABB8F4A25E23ED5DC9EB4E51B5BF05CA1AE86E9B0B6F4AE83225519D991
backend/src/ws/mailbox_settings.rs|A4CEA3078D482A439FEDD5B9C9C5D7A58FBAD274D9AA4F1148F84BD27F1EE8EF
backend/src/ws/mod.rs|CA380A526166D4D4FB07E5C561588E2BA2CC5D2623B2FEA090C3B60210BCE2CC
backend/src/ws/nlhe.rs|D5958C2F09EFA1C74898C01C007111509A90846AE50C3DD6D53B6170118EE2AB
backend/src/ws/nlhe_transport.rs|98FF24E1CB7CFC1635DF653F609D3D73D7F5ADA2746874705906A3E1861B52D5
backend/src/ws/outbound.rs|C823F465232B97467D6B44C5FB083A3662BEBACFC4EFD290FAD72CDD9E897B4C
backend/src/ws/outbound_size_tests.rs|6C2F726AC5EC6C15B1172CB73FE4353D33CDA3330BC27BED14A39133EC92FE3B
backend/src/ws/outbound_tests.rs|8DDCA3E0CE8538AED2C907109D5C049ABE553558A766E3C9D65EC3331426BFA0
backend/src/ws/ownership.rs|464680322C1049387473FE50253D72D94CD031B4788B2A7E6C4F1FBD710E912B
backend/src/ws/prepared_settings.rs|6627D6EACAEBF887CEA5AA88591A57C0646AF4A547BD584DB27E48D366A6E844
backend/src/ws/presence.rs|C731C72C030D69DADEB89510FC2CCF67EA635A90417DA2B4D7727FF383A482D0
backend/src/ws/registry.rs|3FD329B53FB20EA4F78B10604D49A285096C7B418BB1DCD005034D322D0DA0EC
backend/src/ws/runtime.rs|7DFE12F4B33E26C2F9C0542927B0C88E004645F3BE4F22F11CBB37BB8A9050F0
backend/src/ws/runtime/failure_tests.rs|98C72CF56AEB7B9F1F6AF74E8EF1A41B3375F2BFF30EA9835866C79FBBEDFBFD
backend/src/ws/runtime/ownership.rs|BC35F96A7AD9509ADFE93B0DCC977409307F1890A956156697265EFD0314404E
backend/src/ws/runtime/settings.rs|1103E776F3F96E91BD684A69ADC408D8A73FED85CDEDD3D9744633298891B7D7
backend/src/ws/runtime/settings_tests.rs|C3E9B717473577A48E3F0901E37A9E26FEC5264B8C2BDC642BCFDB4D55F43D8F
backend/src/ws/settings.rs|203639934828CAD3EEFF022EF1B7BE2A4078684E611C3E22B0A74B717E15F4F5
backend/src/ws/settlement_port.rs|A19E29E8FEF7F56E8311019C48E3C3D04D68DF36AB0382A1D97EA2746957A355
backend/src/ws/socket_budget.rs|ACA5EB45939398196F05FC1B56CF3726462EC3E1AE7EACA1C89B28B4F251CCE4
backend/src/ws/socket_budget_tests.rs|6B005184ABF7AD8A078814D83FF40A69925ED7C00D116B7B2841760D2C9BFA1E
backend/src/ws/transport.rs|B1D00861001AF21C98869D3FB0782E5048024FA57A81D9BFFA0CA253888CB9D3
backend/tests/action_bounds.rs|7418232BC3A4C87269743795C65A7FCA00477D153D39DCC51F06250648EBD58A
backend/tests/admin_wire/lifecycle.rs|D0EFC77525FB6EACFBC956ABE6F84835CA550B6BA89C4AF1658FDE13A099ECF8
backend/tests/admin_wire/mod.rs|96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D
backend/tests/admin_wire/observe.rs|0E25B1038CA00C7D6C1F9E1DC438B87FF63F303A31E6A93BB955E127C9AE0E72
backend/tests/admin_wire/retry.rs|29740F28276D42EE97C2887F8054E89677C783418C7C19B258C0CB94DC8CFABE
backend/tests/admin_wire/scenario.rs|3D4A8DC4130DC632CEBE29CB426F16FBD1F478F684190302D0903786DE341425
backend/tests/admin_wire/security.rs|A3835A654DCAF1D20A6B796F08A6B7A73FC709FE0E52E3215D7AA97C5AC86638
backend/tests/auth_api.rs|D2945E96F347F93A4F975E9DACE073DA12C35976D0AA0038A63FE15B6ECB0B7B
backend/tests/auth_api/interruption.rs|69531F460F212A2B6531E7E3C38C4ABFFCEB3119E2A95B4AE1092CAD9703FB39
backend/tests/auth_api/security.rs|51F42F241E5E4E3AA43A213B96B9DEB6A61BEE7D9AB0F9557D22B7258EB4731F
backend/tests/auth_limits.rs|69C76A344D998CF8D610D6FD19AF16AF6D1DD2F7AC388C2A4D3C501BB2437053
backend/tests/auth_passwords.rs|D46EBFD13317D7257B244CB66C614B621E764FF5DA0303E83E7C9EC1963CBF9A
backend/tests/auth_policy.rs|EB22D011A1E323B7C081880974676A34A79A07B71CEC142F734647F5B9280612
backend/tests/auth_rotation.rs|52363D7D88BB615E66F394E0748AD3178655E16FE4E9B51536502EBC4299492B
backend/tests/auth_security.rs|2B8351AA8E0202F301A88C250CE379148D292D7A8C6ACC257646F901D41B4AD7
backend/tests/betting_rounds.rs|347E3B77ACD1307432FB06F2F59C144101B8F24F0C48CE0D0243D16CAD5D8B3D
backend/tests/betting_rounds/boundaries.rs|AC8EDDEC3B7B2BB528D7EF8553E6329E3A5690ED07281C9F25A5349C05A2865D
backend/tests/betting_rounds/edges.rs|99D3BF11A7A86C2CA66A4F46133895D8EC5047FEF04AD85220704C37698AAC71
backend/tests/betting_rounds/inventory.rs|34CF72E199237A0FFB562E4116EDABC31B612760E31036A2DF54760BF5FCFE75
backend/tests/betting_rounds/properties.rs|839F31FEAD1C683DEEBEC4B13EB0B29F73050FAA3974B9D0E63B6ED2C785778F
backend/tests/betting_support/mod.rs|9672A75EC41A4503F613D3E9CAFF3605BFE44A380B8A723BEF48DDE54C5F9C08
backend/tests/cards_rng.rs|F4EB23759CCA922418DB5DC316B5061067874E7D04DFA1B2AAEF9700C28D3449
backend/tests/chip_bounds.rs|9020C11DC416F368A2B40DC1C32222718EFFF6D5C1771342DE8E195C508E7208
backend/tests/chip_cache.rs|20DC087A6DD6FB7CF2D699842CD7DCF71663B6946F189E3608A5A536A42492E5
backend/tests/chip_change.rs|EB4D7B275BF42A5CDA9C6E48F3CFF2AC72DA35E5D37E755E88962194F8419418
backend/tests/chip_config.rs|18B1B11497DE36B1A12519C015A9D5C19BDC284845E6BAEFCCFB6AAC6D0D6850
backend/tests/chip_inventory.rs|2FBDF595BEA8DF1998D13758738BEA81FA96F1FFD6B207E45820CE3FED58904B
backend/tests/chip_math.rs|60F145D6EB3CF18558C101FE82ADA093C247DCA1C23FE3B88D0377C3F688C053
backend/tests/chip_service.rs|96CD3F2FDA2C76D6BCC2FDB4A37A388FBB070BB0BF039016F60026BD5515AA8A
backend/tests/completed_results.rs|37C99D526FB98F7A74EC022B2C5B7E7BD5686D66D863414B411D8BC52FCE2926
backend/tests/completed_results/coordinator.rs|7A4FB797B5CAD87654984F5CF48E0A807B7A8EE401211B110A26D59C11C93A7E
backend/tests/completed_results/edges.rs|35B61961C321681EB79CF1B2E85B0DD6B403773FC4A1631BAABFCBDB3D8AC4F2
backend/tests/custom_solver_actor.rs|62C073EED4B61911203C49E6C493612706A27CC0D9E309C86EE7B7AFBF7102E5
backend/tests/database_constraints.rs|AFAD57DEDC2E327CB34CC64D05EA70A2B9395D67A0D744D2A5C21FD7518BFB6E
backend/tests/database_integrity.rs|80BCD629C92D961E108866750A91DA7BDB87C8DB0E33D39CA9894DCB66C59041
backend/tests/database_schema.rs|26D5EEA78D969194200F41C6E21D7EC75455D27CE13839D863A0153E1681B132
backend/tests/domain_types.rs|DFC1265E9C5746531CDACF73181738560E10D9B5520F3D496BCA90FAFAC03AB9
backend/tests/engine_contract.rs|E428D493D26465062C2869578CC8FF366AC6D918FCA458C7EAF5EA58BE6BF8CE
backend/tests/foundation.rs|1B012E15B21B72EDF1875C156507492C2CDF18FD0F285F436B262F674111801C
backend/tests/hand_evaluation.rs|31E1673674E3EFF5569213B11FD7DFB95CFB794FAAA0B44B37068BC53A4717E6
backend/tests/hand_lifecycle.rs|A0A3A95220B8B81DEE87E67D9D65A0029CF5AD6EBF63B02C206436B64CACF85A
backend/tests/hand_lifecycle/failures.rs|0450E22CFD9A471998F166CB1E001C087DABC4AA924528D6E11A9D82DC971DBB
backend/tests/hand_lifecycle/fixtures.rs|88E5EE53A8D5096BDFA5852899B4A18D1FF451FAB8C1E1B1915A63AA2F94848A
backend/tests/hand_lifecycle/inventory.rs|7B87C7121C20328D5BF01C10981D41F88F8CE541EA50FBAAA79D19B6B2DE9DFF
backend/tests/lobby_api.rs|9D0CCB73208D486B3D56206B99D942AC5E245C716171B193D9A5D3A17C1AE98D
backend/tests/lobby_counts.rs|7D02FEBEAC930562FE358A1A45EED994662DD34FD9F7B1F481C9C2AFEA009058
backend/tests/lobby_live.rs|64F1196539D20551979D12D1FCE19DD3DBCA986D20FC55A90DF2AFB1CD5C77E5
backend/tests/lobby_live/backpressure.rs|AC74779E1B28264B61085094855C35E5515D72C48A11C84C42CEEC89102C00E8
backend/tests/lobby_live/fifo.rs|50C483371D854139B0D0CAD1BB12D51CBD8554CD1E3B3B73567F50960F5F9EB8
backend/tests/lobby_live/phases.rs|807CB9287F82130DDCF212D921DF8A297D4B521E40BE0EF2EAAD62583C06420E
backend/tests/lobby_live/recovery.rs|DD919A845B4A8285B84851529A4CCEDB742C4E169E44399A7EC197667F7BCA56
backend/tests/lobby_live/security.rs|AEB8EC866F5CA18B42312086AB0B32BB0A033FB6AEAE649C87E0010A136880F8
backend/tests/lobby_live/wire.rs|3E092D556F22FBDDC0D5FD5DBBF1F8891B0B511FAB44D925ACC8FA2F4748FD70
backend/tests/lobby_parts.rs|F4DE9BA50249A23D74FBE3BFA992F1FA88A8CA481D53985C617E3111EAB32C4B
backend/tests/lobby_parts_edges.rs|FBF235FB6AF53FB9686512C018F9584978CCFB22A61ED324E5FBEAF25820D41B
backend/tests/lobby_wire.rs|9D11A918D2E96689F7CC7E1D8DD45E5237C5932FBA03A914B213A0BAC8C788ED
backend/tests/participant_snapshot.rs|CDF7DDFDC1A05EB48F716CB857DE240CD4005D3313F65277CABF0923D4203674
backend/tests/pending_outcome.rs|2BB4DEF59C077E84EECACEA993362DCD4A635B0677FDA463E1D189137D3A7274
backend/tests/pot_settlement.rs|59E12CDB76AD9AF04B4A8C0BB3AB42A6D8224B60B7164EE377C8B5BC4F2DCF22
backend/tests/pot_settlement/edges.rs|B62774D8002AF6905527C279AA9B0DBE47F84978380A789B6CD392739E2BBEBC
backend/tests/pot_settlement/inventory.rs|24358F96C3E31DECE1BC55AFE48C27A5E6AA06AD87EEA24EDCF555DCED432F8D
backend/tests/pot_settlement/properties.rs|29993F8FBC8CF2194F70F0B088937EBC3017B7460928E4064753972750DBA37B
backend/tests/pot_settlement/support.rs|1E5D144011610B6FED68EB21289FEBF15461AFA15094460BDCAEF63C17747741
backend/tests/projection_seat_ownership.rs|0C5DB9306894844C83A4DDEBE2C10F6F36A0480D9C55C9E5D07EB204B07722AD
backend/tests/protocol_boundaries.rs|E0B9ECB7209E2120AB0CCFF61028DB78360B401428A72E214C4B6839BC590396
backend/tests/protocol_contract.rs|FF7B045015E80AAC1F3F13B3BA8583B478EBA323EBBA9C44A95C1AEC8DA11394
backend/tests/room_actor.rs|5828C03E9F8C0314984521C08EE033C8C07AC02200EB1AA35446194D40F82392
backend/tests/room_admin.rs|FD775EF2CE007D89498C379F1D157D29885D1E7751E7A2FE26B427642CE19E79
backend/tests/room_admin_wire.rs|AC2B13C3F574FFE8973FF09B125712E0B826F03896DB04CEFA338B8F20035ED9
backend/tests/room_admission.rs|1FA49D8E79BE9444114F665522B0BF1C417CC175B165C630D2A5596B6B963550
backend/tests/room_cancellation.rs|7041238B8EB4B9331E7CFBEB3CB28A09261F3B66C2030C09AEA4DD0AD1D4C4F9
backend/tests/room_close.rs|735D4FB9887AF8B6AD206361EBFF4106080857749E5D0EFA6BED646A4B1092C5
backend/tests/room_departure.rs|A95C1625BFA1A84D576CC93594D0A19F7A139C5CB2A70BF301B37AC30DCCACB0
backend/tests/room_mutations/policy.rs|970F474274280C2631490773D9C26A15C5365D4ECDFFD7ACE5C86CD7F6A45C99
backend/tests/room_mutations/scenarios.rs|AD98629E81960F173F0F7A2FA3A542D105F91B770EDC0E70AC6629E54B726A64
backend/tests/room_mutations/security.rs|B23E249DB21AC2501F020D1837B7FEB032C03400BDA10CB45463B970FD5908F3
backend/tests/room_release.rs|3CC8FC485332CA2428CD1CE1EB3D3B89A4031868C7CC799191FF9975172B9985
backend/tests/room_settings.rs|7A78CF0FD01CB9AA470A252A2B8B123C8E3679BCEA2BA3DD1512C9E0FDB9C062
backend/tests/room_settings_service.rs|93C02F46B4E2876CE4837771CDFD98C83EDD042A7EE155CE02122955B9D0F855
backend/tests/room_settings_updates.rs|67F36F7AF37FA15BF73638A3503A9BDD7474E962E1C481BAE12541F33C73FE46
backend/tests/room_settlement_failure.rs|63F3D8566BD34D884DE32A66C2AD06671328CC0A555EAD31506E9E14317EC9E9
backend/tests/room_settlement_failure_native.rs|D74170B9F4DE8227BAAE70AA80BCCC7C7D10A908E40AA11F8E2AD7AB1A1402D6
backend/tests/runtime/fixture.rs|DDBBBE225274FA64C83CD3FA9BBE02F1F9BCA8454397FF4DA77D6A4D87F20E92
backend/tests/runtime/settings_authority.rs|81D34E71B180B26A34AD43FAF643CFAAF5DF251BDD4E96EB43FDE7C3F685813F
backend/tests/runtime/settings_lease.rs|F343A029E07A33E809F97284E64F3002FC0CF5A0DDD9A8053E498D7F4D18B182
backend/tests/runtime/settings_modes.rs|B1647BE8F85735E274CD0A71E3C10B835B4E1AEEE45C25223CBFB134114D7A8B
backend/tests/runtime/settings_worker.rs|8F13A08A9BAE10CF82B21FA386131295E855AF5DE529EECA89CE257EED83E2E1
backend/tests/runtime_lifetime.rs|2DEC592F2C13E2364C06E3307F9AA68CFFA55BF9732C8B3151B25694AC35125E
backend/tests/runtime_limits.rs|0888F92443DDAD596A0330C5C544F7F3FFEBDA0FA02E50D5604003AE9F1A2DEB
backend/tests/runtime_rooms.rs|194A95F5AAB46FD6751C1A905A1B82ABAC14F0CEFC1AE98BCFA22D5F3C3EFF21
backend/tests/seat_positions.rs|CD2567438FCCDE961D96CC840326D373E94F6364CEEF0A6B7195AC64E9358C6E
backend/tests/settlement_failure_native/controls.rs|9DD4476453403D093A0BB78AC86A4CD3365DEA76DF6E3B7433738848C54DC4C5
backend/tests/settlement_failure_native/flow.rs|D4EA3F508458A2955DD5385B220BEC1F416CED6C17ADBB4629521A70B35B9596
backend/tests/settlement_failure_native/mod.rs|00DCDEAEBAB5FF2F06CB03D0F5B158B62C82583EFC27692F1C211C20591529D9
backend/tests/settlement_failure_native/outcome.rs|D369DE315423A57340C4D8C58FC241815763E14EB97EB865CF5FB7740868C147
backend/tests/settlement_failure_native/scenarios.rs|A384A7AAB9791D0BBA24759E07DE176B148A940018D77E64E700D8191D5A167D
backend/tests/settlement_failure_wire/checks.rs|DEF750871B17D1C02EE4A902871CA4E9676490111B70AE922489A108C077F738
backend/tests/settlement_failure_wire/mod.rs|42DDFC72E975C6FE2F5ACE934FAB741EDE31744FA97863F039C8B6AC142E30F6
backend/tests/settlement_failure_wire/observations.rs|CAB5366433357B36843D1540C574A50F5F89FE9B437E02C42A0C9111FB3708FA
backend/tests/settlement_failure_wire/opening.rs|6FD67C50724D348BDA1B222CA479A6D410C006794306D9A2DF13BF61BA3D9DC9
backend/tests/settlement_failure_wire/scenario.rs|7D57250DF94AB3F07F8C703495024B741C60BFB554B2DD40D151A6A82B83682A
backend/tests/settlement_failure_wire/transitions.rs|0E73A8B8DE92320B85A3B936D0498929E03E6C7CA7101891105D2D228DC5C2F1
backend/tests/solver_cancellation.rs|7692CED6FA55FC962A7828010A2962EE26176EA6D8BBDC211B61A734425E0799
backend/tests/solver_constructor.rs|4928927B724A6117012E1338AF559D499CAA6AC16D7E80FE4CF7C3862E2C1211
backend/tests/solver_leases.rs|4EAD5A645497B37712E5E4EAAB3D4BD4EB82DDB3B82A21B6B02E42819CE87994
backend/tests/state_masking.rs|83909534A29442FCA411894758D102592584DBA10E6E97EA683780FEEBCE8B3E
backend/tests/state_masking/edges.rs|D676564E53EC5647689514CF947E1A2F63AD1C9B80E6A3388DD85094EBDEA29F
backend/tests/state_masking/support.rs|348595E3F771E713033CFD99075A9D756EFE291CDF063262BF7D0F89F8855C3B
backend/tests/support/actor_boundaries.rs|A0955D51A46A4AE5571DAAF9BAE1AED2427ABD8C519C147A230C43BB308E7BBE
backend/tests/support/actor_fake.rs|788A5E2158B636C21F3A676B1F390B45E0F0DD83CBC38DB303CADA23B0B242FE
backend/tests/support/actor_fixture.rs|CADFA3F1687B2545CB2C4A6558BDF670BAE27CEC3698C79812E098C446017E88
backend/tests/support/actor_mailbox.rs|E965C8DDA9958DE1CBD02862D4B83BFCFF6312634FE136F65AB93B6357E6E986
backend/tests/support/actor_settlement.rs|5FB6CAF0677E135DC3910A9DE50C1B099C75A602A39B1D14ABD87F9E6EB16C82
backend/tests/support/adapter_contract.rs|10DF14E1295E85E05F4827200A13C8E8149E52F94F4E4CF4A101D5CED3C20603
backend/tests/support/admin_edges.rs|4913BED833099090312DFA9044E188AC2DF2D08FE012D3D4EAB74467600B61CE
backend/tests/support/auth.rs|92F436F6224A5A5C70AA7712F8F94DB5DAA9666184C9F25AA70E0D5B776F3CC3
backend/tests/support/auth_api.rs|6A44CB91F3B6E5F9C5C47E33A7F6E022C0D001E5244D0E0384A6981A461D5646
backend/tests/support/auth_recovery.rs|D785CA87140B0BC82CA58092EE6C823EFF759A2CD6F9CB637592A8ABB519B082
backend/tests/support/award_contract.rs|8A3C96DB2692B9997E64B9091D33236AFD5C18F12A9CD0A41D9507B02DD8B1D5
backend/tests/support/close_deferred.rs|29234860D554C7437DC7FE4337DF288E21DDE18EE3EDA93A112B5C8EF9F4553E
backend/tests/support/close_immediate.rs|016A11A5D8B5136445ABBF507D63DA7536ECAEB2AFA61918A4FFD9E09617834E
backend/tests/support/close_progress.rs|CC3EBCB57615BE3C3644BE4BAB540085D24D98492BD45D0389BE85B9CCCC1770
backend/tests/support/close_wire.rs|15AE1A9AF6EBD6A51E1AF61C8CB2D5D38FDD1405901D3E0B6FA0B695E8970007
backend/tests/support/completions.rs|673B520C65A8E679A2B2981A7CABCC1540FAE63297892A0CA31051F3E63BDFBC
backend/tests/support/database.rs|0F09ADB731EC25E15B819ED5F429A54D25EC09369C21FC36A132FDFEE5B1FBDD
backend/tests/support/departure_edges.rs|809A3DC41310593BBEA657692405D4B7695893BD2D9FFD2A30FF6F1E05623A78
backend/tests/support/departure_fixture.rs|79A7150F092443D71E8ABB47735C4C89887DE04BCB717C29AED212DAB51ABA46
backend/tests/support/departure_scenario.rs|5EF2E1E1BDBBD8AB6603927B6E73649133DEE9F982908C66981EBB2EFF0564C2
backend/tests/support/departure_wire.rs|91E511CC1D230B7830CE3792F0906F6B98FF22BBE47FF2D7410771146F6ED701
backend/tests/support/engine.rs|5C6516E4448E8B74AACF9C888270240CD7005141042B3A5C442D716C2B40BD6F
backend/tests/support/http_server.rs|491508C7002F1E62BE9491CF19130C750057280AB6295ED7BC721F95B2BEEBAA
backend/tests/support/lobby_actor.rs|A390ABC720E1E82AFA22B727F8D668C05D0F7AE0BC2E0EABCABC06CB4AD2EC0B
backend/tests/support/lobby_http.rs|B2D7E5B5282882E9D2B7E5DA2085B10B14096F1D3FA662A044DFFA48DAE9D47C
backend/tests/support/lobby_parts.rs|D23F1C9410F729CAED34BDE0A70761E6B62F0809217EA0DF8BB660E9386A86A8
backend/tests/support/rejection_contract.rs|7685D0201A3AD03ED536604BEB24727DA453F9AB2E21C42F8CBE5CC885B111A9
backend/tests/support/release_custom.rs|C829CC37EBD47EB7B7FBF0BC867B87E1229BB3595846B16C706F2505DB6254A0
backend/tests/support/release_fixture.rs|EA2D0D289FDA20987EF54FC3EA532F0AD0A67C2995C2CC4980D821E496BEAC0F
backend/tests/support/room_edges.rs|FE4D3EECE881103B7099B3B10441934D755DD5CAF57EC38C75152B69CCAD4FE7
backend/tests/support/room_fixture.rs|64143797800DF1D76D200DD77B3EB6883DF9446457BBB8439D39604179667755
backend/tests/support/room_races.rs|AD7A7383BEBE03178CF4E8BCFACE3789A3AFD114046CBB8F5314FB926F2CF4AC
backend/tests/support/rooms.rs|981DCEFD356B7DED096B42AC56610DA817BBE8B870D4E57A2459FCC64B70B6B2
backend/tests/support/settings_edges.rs|7A017D2DA165D3256AF11AE83142A931A54C84E446ED503E36C7367F883507EE
backend/tests/support/settings_generic.rs|A21C5D6558CD1B49A0E8D2F3A1C7FC3D73CF5A3FB2FD289E986945610620573C
backend/tests/support/settings_mailbox.rs|B7C2320B3C24945E7E5B63E5389559D2857BB1E5C14EFEBEB98713CA9BF3FA66
backend/tests/ws_idle.rs|9F0C907C4666B78FFB0A99D2FE1C822F0AC71EC6D6454F247F244BE65931F5F1
backend/tests/ws_idle/blocked.rs|F55E5E6BC15ECA5B1C31925FF1DB8A0B479294B3EAB4717738C1166683C42D7D
backend/tests/ws_idle/capacity.rs|59AE21E9EDAA9AC9DBD836A894A3D93E893D432E77628138763EAE91336ADBDC
backend/tests/ws_idle/expiry.rs|9EFB9F2F45A17E19C8C73308B9EE9889482AFAA10C8C9848EC19E5467A8FC4D8
backend/tests/ws_idle/fatal_storage.rs|BFEA1E526448B383F3A2DE824CF9DEA34827C2F2873856721C78CB2D2DAE2857
backend/tests/ws_idle/probe.rs|45509FA08AE756CF6B2605E988373785BAD4C4595E80AC1E8C1B76BA8C82C9D2
backend/tests/ws_idle/rotation.rs|DF764A3E2E1E7B1D8F2FBB754FA643E0591D6E0F108C9F1DF487709E6468550D
backend/tests/ws_idle/storage_failure.rs|4FB11F77FADDAA3673593DEBB4CE9B97E95E82BA875FA3C14835AA87C50E5236
backend/tests/ws_security.rs|7024E1CB58E5A3651D9DD0BCA4A8BE666EDE2FF8C7881C4A44F75D5E16062FD0
backend/tests/ws_security/backpressure.rs|2B88758F0E776A1304CD6192EBBEE4E88DCA6E50E921ACF7EE50B6BBC682F81C
backend/tests/ws_security/handshake.rs|2E5A197E1448B01183EB1E2F86132796A9417D74EB2F8D4118297ECEC882DC93
backend/tests/ws_security/hostile.rs|0E3ED28001091F802B5A73CE2406F24FFC78987D1A1731E321B93DEAA821E3CB
backend/tests/ws_security/interruption.rs|F30C258C22453D6210E535A120EF62ACD2DC177BC969BB7DEFFC62BB1A70602E
backend/tests/ws_security/ordering.rs|8BB86641655C09F58F2F3420462B9912441F975ADD3DFCA18CDA35E8ED347837
backend/tests/ws_security/raw.rs|29982D211D43E2A6EB366FABDD767F7DEE7BB2BB7E3D5D76DACE769117C65FFC
backend/tests/ws_security/support.rs|2CD7A9A81B9660CAAF9C104278B4A84742D292747A7AD327BD7E33FBE751A261
backend/tests/ws_security/wire.rs|B2D2180E57C84A46E363332690F77C10FC513F193FFBA37647F78313CD44F89C
biome.json|64B018F28E71034D9E0143C558E8C4D396B5CBAF885E1FEC39F1C6A9489DA556
clippy.toml|AFECC90F9F58A74BD0EAEB3956E6CB8C2B5A9FCF03D296C58EDA5C9165C88160
e2e/chip-preview.spec.ts|C9B94819FEA537DCC8FF0F76EA575E757AE8456759747DDB312B206A3F881A54
e2e/foundation.spec.ts|91DC7D39F2DEADFB3CF0D420056DA9C023D5FF5592935F9FB8F811B59C031A6F
e2e/tsconfig.json|61F39ED65B8D5BF8039FAE1419B6199AD66790795453C52247273BEF8B599212
frontend/.npmrc|3B88D1057ADD6F92EC23DC22DD017E312DED13A042DEB0BA6F08BAD85D936456
frontend/index.html|8B20B8EA56F9A3366FA35A3F3807B0EAB44D919BA620E4B0A4474B4B2CCB1106
frontend/package.json|C309E70E94474208D4B751717F01B28D865A3A8A3D18A268EA7BFF9F5C592DA4
frontend/package-lock.json|C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B
frontend/playwright.config.ts|C888357DEED5E7538794654ED7BA8E44CD18D5250C8DBB5FCF35DC100F381D59
frontend/src/config.ts|B87397B593D5FC52EF110A637A089D5A619D2644AD08C266C7A124CBF70AB269
frontend/src/foundation.test.ts|3A9EF5A71718F0A0177358E19CFC69CE34B1DA757FD8E1CA237C8744BFE8AA73
frontend/src/main.tsx|02F24ECBB7D6F4BF79432E95CFD37F7108477343B06C877AE9993A07414CF1C4
frontend/src/types/generated/.gitattributes|A79691A93B46E49CE460C26EF22AFCC03D6ECA1E63BF2EDBC20E96159510F6C9
frontend/src/types/generated/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/types/generated/client.schema.json|4FED581D535490A6F0496857BCE68A13401EDDF8492822186C19EDB7F89BFD04
frontend/src/types/generated/fixtures.json|75B00C093BCFA162F2CC39B067B9A38E451141CAD28423BF4777A3B4A9B5DE41
frontend/src/types/generated/protocol.ts|38743A8A9974BFCB65CFB00DACBF6E76F0D25F36E4BFD794811F194472CC7D37
frontend/src/types/generated/rest-request.schema.json|E05701DC50362A88EF4F12541C6ADDF12A6D5D2214527DE8A7DA00A75A18C5AD
frontend/src/types/generated/rest-response.schema.json|9457C54E7F47D25003935F7E1D3AC4E9DF84978B472DB2AA4122104563AD6397
frontend/src/types/generated/server.schema.json|5C0D3BF57F2C506C23D681654B66BF1F8CF120242082F4978F8AA1C44A3A7815
frontend/src/types/lobby.test.ts|AA99E8A20E14A07D7F08544F582E5E62281286B7DA8516F63EBBE69647C1B24C
frontend/src/types/lobby.ts|F1FFB45D57C54945EFAC1E22EC85C50D5119E03F5CFCC6383C96872CE090625D
frontend/src/types/lobby-isolation.test.ts|9AC5DF43E069944CA5FF8DBC3B11A0CBE46F78D68E10C492579A25058119CB4C
frontend/src/types/lobby-test-support.ts|106BA62E64F30B51587AF324CCBBFE6D323F242E1CC4E55ED250485490D09FD1
frontend/src/types/lobby-wire.test.ts|1037580BB8CF73BDD45393AB175A9788072EB4260E626F3DDBDEA4859CDC25CD
frontend/src/types/protocol.test.ts|FE4C4651FE0E08B4361334AAC5D1F0403FFDB633C47C72E70818718C40E22687
frontend/src/types/protocol.ts|9E0E82CEA93EC38964B7BCF9AB50E365F99A8F4CBD898A2878B23BF7139B07F6
frontend/src/types/protocol-views.test.ts|F65F168B3B28EB426BD2A92581FAE64206D90D90722A31176B9D309ACDA870E9
frontend/src/utils/change.property.test.ts|B25630F912DD8D7BD312727703DA31F1FCD89A774AE0510D8DD594D4832AAD09
frontend/src/utils/change.ts|4B8EF6BAAC0C6772FE9D60E03A0F5BDD45EB87344EE623E07F9704C543013476
frontend/src/utils/chip-config.test.ts|B31957EC2F90375B89212D8F2B80C674F5500A0F94D67380C2C322DA40A8BD2A
frontend/src/utils/chip-preview.browser.ts|FAEE23218D59F1D9C6BCD0BF73A0F7D986924322AA4C38D2FE40D0581F0977C9
frontend/src/utils/chip-preview.ts|2D2727B8F8A48D9FD8922C0A4EA555BBD610C5B222D5CAC46C2E05A8CBBDD96B
frontend/src/utils/chip-preview.worker.ts|153077C3427E9420FAD70244BEC908BF44BE2143730CE42183ECCA66A87FF3DA
frontend/src/utils/chip-preview-engine.test.ts|3A62264A6FA58F94175F89264D2D96FDB10916AACDC5583E2970F09F349FCAF3
frontend/src/utils/chip-preview-engine.ts|78ADBBA21747AD1F4CBA2A6B5E2192052A44045302965BE5FBEF4C7ACDF743A7
frontend/src/utils/chip-preview-protocol.ts|EB22D7F79170AC22957B2BB571520674EE583627C54C7EE2584E56143F378E9D
frontend/src/utils/chips.test.ts|EE3DD06D0F2B75B01809FF98B388E9AB74B7494CADF389342A39AB27A86ADD06
frontend/src/utils/chips.ts|BFA6AE10B63FFB6B821C7AEAE78AF689742396BFBB93A3B675337EBC39A56D39
frontend/src/utils/fixtures/biome.json|33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1
frontend/src/utils/fixtures/chips.json|3C5495860A9F0FFED04D1F9736D613F12D4DDB1712E8EDC19D66C4988AF804E1
frontend/src/utils/money.ts|069EC18262738655DE48E2738F36037C1524A0CB5CF0F0C35096B42A97DF387A
frontend/src/utils/README.md|CF67748CD7564CF25502D52C8940F1D535DAA238F416651666C06A269FCA40B9
frontend/tsconfig.json|4E07EB05A82993AB5D43B827926A8942BB28BEB169E60AE59E5B8CDF41440ED0
frontend/vite.config.ts|5240308EBEB01504B9A13BF043E020EE88103A35041C31DE34ED03E48BCB37FD
frontend/vitest.config.ts|C4E8F4B94F3F4D42A67AB478EC135E04A5F6CEC947409078301788D3149C826C
rustfmt.toml|45E07033C8CD89ED400EE4E96EC608E338E89822233ABD6E56C85040ECE66520
rust-toolchain.toml|72F7DD8C9FDF9C1FCD8EB8BF9326D4BC66833E4EBF4BC2932636E2B85EFCB7AF
G3 future working-tree new paths absent=0
START UTC=2026-10-28T13:40:37.5569566Z COMMAND=rtk proxy cargo metadata --locked --no-deps --format-version 1 --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-3/backend/Cargo.toml
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
{"packages":[{"name":"openholdem-backend","version":"0.1.0","id":"path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-3/backend#openholdem-backend@0.1.0","license":null,"license_file":null,"description":"OpenHoldem backend foundation","source":null,"dependencies":[{"name":"argon2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","zeroize"],"target":null,"registry":null},{"name":"axum","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.8.9","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["ws"],"target":null,"registry":null},{"name":"futures-util","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.3.34","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["sink","std"],"target":null,"registry":null},{"name":"rand","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.2","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["std","os_rng","unbiased"],"target":null,"registry":null},{"name":"rand_chacha","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"schemars","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.2.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"serde","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.229","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["derive"],"target":null,"registry":null},{"name":"serde_json","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.0.154","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sha2","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.11.0","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"sqlx","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.9.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["runtime-tokio","sqlite-bundled","migrate","macros"],"target":null,"registry":null},{"name":"subtle","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.6.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"thiserror","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.0.21","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["macros","rt-multi-thread","signal","sync","time"],"target":null,"registry":null},{"name":"ts-rs","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=12.0.1","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":["no-serde-warnings"],"target":null,"registry":null},{"name":"url","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=2.5.8","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"uuid","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.23.0","kind":null,"rename":null,"optional":false,"uses_default_features":false,"features":["serde"],"target":null,"registry":null},{"name":"zeroize","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.8.2","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"proptest","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.12.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tokio","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=1.53.2","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["test-util"],"target":null,"registry":null},{"name":"tokio-tungstenite","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.29.0","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null},{"name":"tower","source":"registry+https://github.com/rust-lang/crates.io-index","req":"=0.5.3","kind":"dev","rename":null,"optional":false,"uses_default_features":true,"features":["util"],"target":null,"registry":null}],"targets":[{"kind":["lib"],"crate_types":["lib"],"name":"openholdem_backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\src\\lib.rs","edition":"2024","doc":true,"doctest":true,"test":true},{"kind":["bin"],"crate_types":["bin"],"name":"openholdem-backend","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\src\\main.rs","edition":"2024","doc":true,"doctest":false,"test":true},{"kind":["example"],"crate_types":["bin"],"name":"export_chip_fixtures","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\export_chip_fixtures.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"export_protocol","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\export_protocol.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_admin_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_admin_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_admin_wire_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_admin_wire_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_close_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_close_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_departure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_departure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_http_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_http_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_release_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_release_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_actor_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_settings_actor_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settings_service_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_settings_service_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_settlement_failure_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"room_settlement_failure_native_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\room_settlement_failure_native_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["example"],"crate_types":["bin"],"name":"runtime_consumer","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\examples\\runtime_consumer.rs","edition":"2024","doc":false,"doctest":false,"test":false},{"kind":["test"],"crate_types":["bin"],"name":"action_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\action_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_passwords","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_passwords.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_policy","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_policy.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_rotation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_rotation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"auth_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\auth_security.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"betting_rounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\betting_rounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"cards_rng","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\cards_rng.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_bounds","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_bounds.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_cache","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_cache.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_change","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_change.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_config","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_config.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_inventory","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_inventory.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_math","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_math.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"chip_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\chip_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"completed_results","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\completed_results.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"custom_solver_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\custom_solver_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_constraints","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\database_constraints.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_integrity","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\database_integrity.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"database_schema","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\database_schema.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"domain_types","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\domain_types.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"engine_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\engine_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"foundation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\foundation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_evaluation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\hand_evaluation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"hand_lifecycle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\hand_lifecycle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_api","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_api.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_counts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_counts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_live","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_live.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_parts.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_parts_edges","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_parts_edges.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"lobby_wire","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\lobby_wire.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"participant_snapshot","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\participant_snapshot.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pending_outcome","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\pending_outcome.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"pot_settlement","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\pot_settlement.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"projection_seat_ownership","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\projection_seat_ownership.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_boundaries","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\protocol_boundaries.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"protocol_contract","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\protocol_contract.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_actor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_actor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admin","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_admin.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admin_wire","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_admin_wire.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_admission","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_admission.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_close","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_close.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_departure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_departure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_release","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_release.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_settings.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_service","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_settings_service.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settings_updates","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_settings_updates.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_settlement_failure.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"room_settlement_failure_native","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\room_settlement_failure_native.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_lifetime","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\runtime_lifetime.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_limits","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\runtime_limits.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"runtime_rooms","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\runtime_rooms.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"seat_positions","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\seat_positions.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_cancellation","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\solver_cancellation.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_constructor","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\solver_constructor.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"solver_leases","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\solver_leases.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"state_masking","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\state_masking.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_idle","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\ws_idle.rs","edition":"2024","doc":false,"doctest":false,"test":true},{"kind":["test"],"crate_types":["bin"],"name":"ws_security","src_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\tests\\ws_security.rs","edition":"2024","doc":false,"doctest":false,"test":true}],"features":{},"manifest_path":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend\\Cargo.toml","metadata":null,"publish":[],"authors":[],"categories":[],"keywords":[],"readme":null,"repository":null,"homepage":null,"documentation":null,"edition":"2024","links":null,"default_run":null,"rust_version":"1.99.0"}],"workspace_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-3/backend#openholdem-backend@0.1.0"],"workspace_default_members":["path+file:///C:/Users/leovo/AppData/Local/Temp/opencode/task20d1-landing-20261028-1334-91e4b2/prefix-3/backend#openholdem-backend@0.1.0"],"resolve":null,"target_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","build_directory":"C:\\Users\\leovo\\Desktop\\Programmieren\\HostedPoker\\backend/target","version":1,"workspace_root":"C:\\Users\\leovo\\AppData\\Local\\Temp\\opencode\\task20d1-landing-20261028-1334-91e4b2\\prefix-3\\backend","metadata":null}
END UTC=2026-10-28T13:40:37.6632730Z EXIT=0 SECONDS=0.1063164
G3 metadata proves existing MAIN/backend/target BEFORE build; cwd=C:/Users/leovo/Desktop/Programmieren/HostedPoker; no overrides
START UTC=2026-10-28T13:40:37.7101255Z COMMAND=rtk proxy cargo clippy --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-3/backend/Cargo.toml --all-targets --all-features -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Checking openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-3\backend)
    Finished `dev` profile [unoptimized] target(s) in 13.35s
END UTC=2026-10-28T13:40:51.3004408Z EXIT=0 SECONDS=13.5903153
START UTC=2026-10-28T13:40:51.3055936Z COMMAND=rtk proxy cargo run --locked --manifest-path C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2/prefix-3/backend/Cargo.toml --example room_admin_wire_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\AppData\Local\Temp\opencode\task20d1-landing-20261028-1334-91e4b2\prefix-3\backend)
    Finished `dev` profile [unoptimized] target(s) in 11.37s
     Running `backend/target\debug\examples\room_admin_wire_consumer.exe`
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
END UTC=2026-10-28T13:41:07.3227320Z EXIT=0 SECONDS=16.0171384
Frozen approved product/config/locks/foreign files PASS rows=620
Frozen approved product/config/locks/foreign files PASS rows=620
START UTC=2026-10-28T13:41:21.9706121Z COMMAND=rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_admin_wire --test room_settlement_failure -- --nocapture
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `test` profile [unoptimized] target(s) in 3.79s
     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_before_failure ... ok
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test subscribed_admin_receives_publication_before_control_ack ... ok
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_after_failure ... ok
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.32s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
native control + authenticated WS observations: BeforeFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok
native control + authenticated WS observations: AfterCommit; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok
native control + authenticated WS observations: AfterFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s

END UTC=2026-10-28T13:41:28.8788602Z EXIT=0 SECONDS=6.9082481
START UTC=2026-10-28T13:41:28.8884055Z COMMAND=rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.58s
END UTC=2026-10-28T13:41:29.6750887Z EXIT=0 SECONDS=0.7866832
START UTC=2026-10-28T13:41:29.6760898Z COMMAND=rtk proxy cargo fmt --all --manifest-path backend/Cargo.toml -- --check
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:41:30.6366141Z EXIT=0 SECONDS=0.9605243
START UTC=2026-10-28T13:41:30.6376147Z COMMAND=rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `dev` profile [unoptimized] target(s) in 27.59s
END UTC=2026-10-28T13:41:58.3815851Z EXIT=0 SECONDS=27.7439704
START UTC=2026-10-28T13:41:58.3825863Z COMMAND=rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_wire_consumer
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
    Finished `dev` profile [unoptimized] target(s) in 0.41s
     Running `backend/target\debug\examples\room_admin_wire_consumer.exe`
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
END UTC=2026-10-28T13:42:02.9913652Z EXIT=0 SECONDS=4.6087789
START UTC=2026-10-28T13:42:02.9966697Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --error-unmatch -- backend/tests/room_admin_wire.rs backend/tests/admin_wire/mod.rs backend/tests/admin_wire/observe.rs backend/tests/admin_wire/scenario.rs backend/tests/admin_wire/lifecycle.rs backend/tests/admin_wire/retry.rs backend/tests/admin_wire/security.rs backend/examples/room_admin_wire_consumer.rs
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
END UTC=2026-10-28T13:42:03.0734638Z EXIT=0 SECONDS=0.0767941
START UTC=2026-10-28T13:42:03.0749671Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --name-only f20557e235a37dd03648a9d0a4536c8903a28313..HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
backend/examples/room_admin_wire_consumer.rs
backend/src/ws/actor_transport.rs
backend/src/ws/codec.rs
backend/src/ws/transport.rs
backend/tests/admin_wire/lifecycle.rs
backend/tests/admin_wire/mod.rs
backend/tests/admin_wire/observe.rs
backend/tests/admin_wire/retry.rs
backend/tests/admin_wire/scenario.rs
backend/tests/admin_wire/security.rs
backend/tests/room_admin_wire.rs
backend/tests/settlement_failure_wire/scenario.rs
backend/tests/ws_security/hostile.rs
END UTC=2026-10-28T13:42:03.1612217Z EXIT=0 SECONDS=0.0862546
Aggregate product base..HEAD exact set PASS (13 paths)
START UTC=2026-10-28T13:42:03.1679610Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --name-only -- . :!.omo :!.playwright-mcp
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:42:03.2682258Z EXIT=0 SECONDS=0.1002648
START UTC=2026-10-28T13:42:03.2702276Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks ls-files --others --exclude-standard -- . :!.omo :!.playwright-mcp
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:42:03.3527796Z EXIT=0 SECONDS=0.082552
START UTC=2026-10-28T13:42:03.3537809Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks diff --cached --name-only
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
END UTC=2026-10-28T13:42:03.4469469Z EXIT=0 SECONDS=0.093166
Frozen approved product/config/locks/foreign files PASS rows=620
Operation/index-lock markers absent
Relevant Cargo/rustc/rustfmt/Clippy/backend-target executable processes=0
START UTC=2026-10-28T13:42:04.4124619Z COMMAND=rtk proxy C:\Users\leovo\AppData\Local\Programs\Git\cmd\git.exe --no-optional-locks log --reverse --format=%H %s f20557e235a37dd03648a9d0a4536c8903a28313..HEAD
[rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
4d57bf77346331ed60e72d3e912859b268e52a8d feat(ws): enable authenticated pause and resume controls
ffc0d5aa9e3eb945ffc36ec8e7e4295c8fe80dc1 test(ws): verify authenticated pause and resume flows
d08a4fb6b5babc3defc17752b2ae163932edd69b test(ws): add authenticated administration consumer
END UTC=2026-10-28T13:42:04.4910254Z EXIT=0 SECONDS=0.0785635
# Decoded Historical Raw Receipts (Original Files Preserved)
## Source: task20d1-red.log
```text
rtk : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In Zeile:1 Zeichen:1
+ rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --al ...
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
warning: missing documentation for the crate
  --> tests\room_admin_wire.rs:1:1
   |
 1 | / mod admin_wire;
 2 | | #[path = "support/database.rs"]
 3 | | mod database;
 4 | | #[path = "support/http_server.rs"]
...  |
17 | |     admin_wire::exercise(admin_wire::Scenario::Between).await
18 | | }
   | |_^
   |
   = note: requested on the command line with `-W missing-docs`

warning: `openholdem-backend` (test "room_admin_wire") generated 1 warning
    Finished `test` profile [unoptimized] target(s) in 4.02s
     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 1 test
Error: "admin wire scenario/cleanup/shutdown: (Err(\"expected CommandResult, not codec Error or implicit
subscription\"), Ok(()), Ok(()))"
test authenticated_pause_blocks_start_until_separate_wire_resume ... FAILED

failures:

failures:
    authenticated_pause_blocks_start_until_separate_wire_resume

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s

error: test failed, to rerun pass `--test room_admin_wire`

```
## Source: task20d1-gate-backend.log
```text
START UTC=2026-10-28T13:19:07.9956834Z COMMAND=rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --all-features
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `test` profile [unoptimized] target(s) in 0.55s
     Running unittests src\lib.rs (backend/target\debug\deps\openholdem_backend-0232781430f3e131.exe)

running 93 tests
test auth::store::tests::integrity_and_unknown_metadata_errors_remain_fatal ... ok
test auth::store::tests::operational_metadata_errors_preserve_classification_when_sqlite_uses_extended_codes ... ok
test engine::cards::tests::card_constructors_reject_every_invalid_byte ... ok
test engine::chips::cache::tests::budget_failure_never_invokes_builder ... ok
test engine::chips::cache::tests::cached_key_skips_builder_when_residency_is_full ... ok
test engine::chips::cache::tests::cloned_lease_outlives_pool_and_keeps_identical_backing ... ok
test engine::chips::cache::tests::live_evicted_lease_reuses_exact_table_address ... ok
test engine::chips::cache::tests::residency_is_reserved_before_builder_and_released_on_build_failure ... ok
test engine::nlhe::evaluator::tests::wheel_ranks_below_six_high_when_aces_are_low ... ok
test engine::chips::cache::tests::last_building_slot_counts_toward_the_136_resident_budget ... ok
test auth::passwords::tests::cancelled_hash_requesters_retain_active_and_job_permits ... ok
test engine::nlhe::deal::tests::two_rounds_and_three_street_burns_match_consuming_deck ... ok
test ws::actor_tests::close_tests::close_intent_preserves_turn_deadline_and_timeout_progress ... ok
test ws::actor_departure::auth_tests::departure_publication_continues_when_recipient_expires_during_authorization ... ok
test ws::actor_tests::close_auth_tests::expired_requester_cannot_drain_terminal_but_healthy_subscriber_can ... ok
test ws::actor_tests::close_auth_tests::expired_admin_and_nonadmin_requests_leave_intent_absent ... ok
test auth::service::tests::seat_grant_wins_fence_before_principal_rotation ... ok
test ws::actor_tests::close_tests::exhausted_close_revision_is_mutation_free ... ok
test ws::actor_tests::close_tests::commit_revision_overflow_is_fatal_without_terminal_or_awards ... ok
test ws::actor_tests::close_drain_tests::accepted_inbox_is_drained_and_provisional_seats_released_before_terminal ... ok
test auth::store::tests::ambiguous_acknowledgement_requires_exact_durable_candidate ... ok
test ws::actor_tests::close_tests::failure_after_closing_mark_stops_requester_and_never_preserves_marker ... ok
test auth::service::tests::cancellation_after_commit_keeps_fence_until_revocation ... ok
test ws::actor_tests::close_tests::only_completed_close_survives_actor_drop ... ok
test ws::actor_tests::close_tests::pending_intent_rejects_controls_and_preserves_wrong_receipt_outcome ... ok
test ws::actor_tests::close_tests::pending_intent_finalizes_only_after_its_exact_owned_receipt ... ok
test ws::actor_tests::departure_tests::admission_counter_advances_only_on_new_success_and_preserves_settings_replacement ... ok
test auth::service::tests::dropping_runtime_drains_committed_logout_before_revoking_authority ... ok
test ws::actor_tests::departure_tests::post_release_projection_failure_is_actor_fatal_and_has_no_accepted_receipt ... ok
test ws::actor_tests::departure_tests::revision_overflow_stops_departure_without_engine_release_or_accepted_receipt ... ok
test ws::actor_tests::exhausted_revision_or_generation_refuses_mutation ... ok
test ws::actor_tests::departure_tests::selector_uses_live_authentication_then_order_then_seat_index ... ok
test ws::actor_tests::repeated_and_old_storage_receipts_cannot_commit_another_hand ... ok
test ws::actor_tests::old_hand_turn_and_generation_notifications_are_no_ops ... ok
test ws::actor_tests::settings_tests::incompatible_stable_index_rejects_reduced_capacity ... ok
test ws::actor_tests::settings_tests::poisoned_publication_rejects_candidate_before_swapping_the_old_engine ... ok
test ws::actor_tests::settings_tests::lifetime_first_hand_marker_rejects_even_with_one_member_and_fresh_waiting_engine ... ok
test ws::actor_tests::settings_tests::revision_exhaustion_rejects_without_changing_grant_or_configuration ... ok
test ws::actor_tests::settlement_edges_tests::closed_retry_receiver_is_a_command_error_with_serviceable_failed_reads ... ok
test ws::actor_tests::settlement_edges_tests::exhausted_retry_revision_rejects_before_enqueue_or_mutation ... ok
test ws::actor_tests::settlement_edges_tests::cancelled_public_resume_reply_retains_exactly_one_accepted_retry ... ok
test ws::actor_tests::settlement_edges_tests::expired_admin_is_denied_before_failed_retry_and_live_admin_can_retry ... ok
test ws::actor_tests::settlement_edges_tests::full_retry_queue_keeps_failure_and_close_eligible_until_drained ... ok
test ws::actor_tests::settlement_retry_tests::close_after_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::close_before_failure_survives_repeated_retry_until_exact_success ... ok
test ws::actor_tests::settlement_retry_tests::pause_during_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::pause_before_failure_requires_a_second_postcommit_resume ... ok
test ws::actor_tests::settlement_retry_tests::repeated_failure_retries_the_independently_saved_first_request ... ok
test ws::actor_tests::settlement_tests::explicit_failure_is_visible_without_awards ... ok
test ws::delivery::close_tests::closing_blocks_reader_until_atomic_terminal_and_retirement ... ok
test ws::limits::tests::creation_windows_enforce_principal_and_shared_ip_limits_and_expire ... ok
test ws::limits::tests::in_flight_passwords_reserve_failure_budget_and_cancelled_attempts_release_it ... ok
test ws::delivery::close_tests::revoked_session_cannot_drain_intentional_terminal ... ok
test ws::delivery::close_tests::poisoned_owner_marker_never_authorizes_queued_ack ... ok
test ws::lobby::tests::held_observation_encodes_original_settings_when_publication_has_advanced ... ok
test ws::delivery::close_tests::terminal_overflow_or_poison_closes_only_the_affected_delivery ... ok
test ws::delivery::close_tests::unknown_bound_delivery_drains_authorized_ack_only_on_intentional_marker ... ok
test ws::actor_tests::settlement_edges_tests::nonadmin_and_foreign_session_cannot_consume_failed_retry_eligibility ... ok
test ws::delivery::rebind_tests::queued_old_ack_and_terminal_preserve_fifo_when_new_room_binds_before_first_pop ... ok
test ws::delivery::tests::poisoned_pending_state_closes_delivery_when_publishing ... ok
test ws::delivery::tests::slow_delivery_closes_when_critical_queue_overflows ... ok
test ws::outbound::tests::acknowledgements_completion_and_next_start_remain_fifo_when_ordinary_replaced ... ok
test ws::outbound::tests::close_rejects_producers_but_drains_when_pending ... ok
test ws::outbound::tests::coalescing_succeeds_when_queue_at_capacity ... ok
test ws::outbound::tests::completion_stays_before_replacing_ordinary_when_interleaved ... ok
test ws::outbound::tests::critical_overflow_leaves_full_queue_unchanged_when_33rd_arrives ... ok
test ws::outbound::tests::explicit_snapshots_and_lobby_updates_remain_fifo_when_repeated ... ok
test ws::outbound::tests::foreign_room_and_incarnation_remain_separate_when_coalescing ... ok
test ws::delivery::tests::healthy_binding_survives_when_pending_queue_is_contended ... ok
test ws::outbound::tests::ordinary_overflow_does_not_evict_critical_when_full ... ok
test ws::delivery::tests::healthy_delivery_survives_when_producer_contends_with_writer ... ok
test ws::outbound::tests::size::drained_queue_can_be_reused_when_previously_full ... ok
test ws::outbound::tests::size::below_byte_limit_is_accepted_when_one_byte_below_limit ... ok
test ws::outbound::tests::size::exact_byte_limit_is_accepted_when_serialized ... ok
test ws::outbound::tests::size::oversize_is_rejected_without_changing_queue_when_one_byte_above_limit ... ok
test ws::outbound::tests::size::oversize_replacement_keeps_pending_ordinary_when_newer ... ok
test ws::outbound::tests::size::oversized_stale_update_is_rejected_when_newer_snapshot_pending ... ok
test ws::outbound::tests::stale_and_equal_ordinary_keep_newer_when_pending ... ok
test ws::outbound::tests::multiple_ordinary_updates_collapse_when_same_identity ... ok
test ws::outbound::tests::size::utf8_and_json_escapes_count_as_bytes_when_checking_limit ... ok
test ws::socket_budget::tests::global_capacity_is_released_when_reservations_drop ... ok
test ws::socket_budget::tests::principal_rate_is_shared_and_refills_at_one_hundred_per_minute ... ok
test ws::lobby_live::tests::in_flight_commands_share_the_pending_bound_and_failure_fits_the_queue ... ok
test ws::lobby_live::tests::lobby_fanout_preserves_critical_fifo_and_isolates_a_full_subscriber_queue ... ok
test ws::delivery::close_tests::stopped_or_missing_membership_never_drains_ack ... ok
test ws::limits::tests::password_burst_minute_and_bounded_bookkeeping_are_independent ... ok
test ws::lobby_live::tests::poison::completion_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::take_closes_accepted_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::failure_closes_inflight_and_retained_deliveries_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::poison::registration_closes_existing_delivery_when_broker_is_poisoned ... ok
test ws::lobby_live::tests::subscribers_are_bounded_pruned_and_share_one_lazy_producer ... ok
test ws::runtime::failure_tests::factory_rejection_retires_publication_and_releases_creator_lease ... ok
test ws::runtime::settings_tests::jobs_budget_and_owner_drop_during_preflight_cannot_mutate_or_pin_startup ... ok

test result: ok. 93 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.00s

     Running unittests src\main.rs (backend/target\debug\deps\openholdem_backend-3af084cefb911d48.exe)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\action_bounds.rs (backend/target\debug\deps\action_bounds-758401f93a21db29.exe)

running 2 tests
test reversed_bounds_are_rejected ... ok
test inclusive_bounds_match_exact_integer_order ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\auth_api.rs (backend/target\debug\deps\auth_api-26666342e98958b0.exe)

running 9 tests
test unknown_operation_returns_typed_json_error ... ok
test security::duplicate_headers_foreign_origin_content_type_and_csrf_are_denied ... ok
test interruption::repeated_dropped_http_replies_finish_rotation_and_recover_bootstrap ... ok
test security::malformed_mismatched_and_oversized_bodies_never_rotate ... ok
test security::transport_peer_not_forwarding_headers_owns_source_budget ... ok
test malformed_utf8_operation_returns_typed_json_error ... ok
test security::seat_fence_revocation_and_stale_proofs_survive_http_adaptation ... ok
test register_login_guest_and_own_stats_flow ... ok
test bad_credentials_foreign_stats_and_guest_persistence_are_denied ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.77s

     Running tests\auth_limits.rs (backend/target\debug\deps\auth_limits-851d8653e8b6e30f.exe)

running 5 tests
test source_minute_budget_applies_even_with_refilled_burst ... ok
test source_burst_is_bounded_and_refills ... ok
test session_failures_are_limited_across_source_addresses ... ok
test ephemeral_capacity_is_reclaimed_only_after_expiry ... ok
test account_failures_are_limited_across_fresh_bootstrap_sessions ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.82s

     Running tests\auth_passwords.rs (backend/target\debug\deps\auth_passwords-8838983b6bb296d8.exe)

running 2 tests
test hostile_phc_costs_are_refused_before_hash_work ... ok
test salts_and_bounded_phc_parameters_protect_passwords ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.69s

     Running tests\auth_policy.rs (backend/target\debug\deps\auth_policy-cfc6f875a0416287.exe)

running 2 tests
test credentials_and_headers_never_print_secrets ... ok
test cookies_follow_explicit_deployment_mode ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\auth_rotation.rs (backend/target\debug\deps\auth_rotation-ac5aeb6f392f7b1b.exe)

running 1 test
test registered_rotation_survives_reopen_without_restoring_old_authority ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.80s

     Running tests\auth_security.rs (backend/target\debug\deps\auth_security-c67c76b577b73df4.exe)

running 7 tests
test storage_failure_closes_all_live_authority ... ok
test seated_source_cannot_be_replaced_or_logged_out ... ok
test recovery::fresh_device_login_recovers_registered_identity_and_shares_held_seat ... ok
test absolute_expiry_survives_frequent_refreshes ... ok
test registered_guest_and_bootstrap_sessions_rotate_and_expire ... ok
test spoofed_ids_csrf_origins_and_old_tokens_are_rejected ... ok
test recovery::seated_source_cannot_switch_to_another_registered_account ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.49s

     Running tests\betting_rounds.rs (backend/target\debug\deps\betting_rounds-2a3393fd81bbfc79.exe)

running 13 tests
test boundaries::heads_up_has_small_blind_first_preflop_and_big_blind_first_postflop ... ok
test boundaries::an_unacted_player_can_raise_a_short_opening_by_a_full_increment ... ok
test edges::short_opening_all_in_cannot_be_completed_or_reopen_a_checker ... ok
test boundaries::idle_and_unbet_actions_reject_without_mutation ... ok
test edges::big_blind_keeps_option_and_streets_reset_only_street_commitments ... ok
test edges::targets_are_total_street_values_and_full_raise_changes_increment ... ok
test cumulative_short_all_ins_reopen_per_player_and_preserve_minimum ... ok
test edges::short_blinds_keep_nominal_call_when_contested_but_not_a_dry_excess ... ok
test edges::folded_and_all_in_players_are_skipped_and_fold_win_never_runs_out ... ok
test edges::outstanding_short_call_precedes_runout_and_dry_side_pot_is_rejected ... ok
test illegal_actions_leave_state_and_chips_unchanged ... ok
test inventory::physical_payments_reject_atomically_and_exchange_exact_value ... ok
test properties::generated_actions_conserve_value_reject_atomically_and_terminate ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

     Running tests\cards_rng.rs (backend/target\debug\deps\cards_rng-bd15296aa05b954f.exe)

running 7 tests
test burn_consumes_one_card_and_rejects_an_empty_deck ... ok
test entropy_failure_refuses_hand_without_mutation ... ok
test different_entropy_changes_the_dealt_order ... ok
test seeded_test_decks_have_unique_cards_and_correct_burns ... ok
test successful_reshuffle_replaces_consumed_deck_with_a_fresh_fixture ... ok
test street_deals_reject_exhaustion_without_consuming_cards ... ok
test every_seed_preserves_all_physical_cards ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\chip_bounds.rs (backend/target\debug\deps\chip_bounds-825665dad5275bf8.exe)

running 3 tests
test denominations_reject_malformed_sets_before_allocating ... ok
test automatic_candidates_follow_target_cutoff ... ok
test circulating_cap_rejects_resource_exhaustion_without_shrinking_money ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\chip_cache.rs (backend/target\debug\deps\chip_cache-5130dd2a4e251bd1.exe)

running 3 tests
test cache_reuses_sorted_keys_and_evicts_before_ninth_table ... ok
test cache_churn_never_exceeds_eight_tables ... ok
test full_capacity_cache_remains_bounded_at_million_unit_cap ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.79s

     Running tests\chip_change.rs (backend/target\debug\deps\chip_change-c27aa1afd0ed6408.exe)

running 6 tests
test custom_counterexample_and_deterministic_tie_are_exact ... ok
test automatic_greedy_matches_brute_force ... ok
test custom_change_matches_independent_brute_force ... ok
test unit_only_solver_returns_all_million_chips ... ok
test every_small_denomination_set_matches_count_vector_oracle ... ok
test solver_handles_maximum_cap_and_rejects_larger_queries ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.53s

     Running tests\chip_config.rs (backend/target\debug\deps\chip_config-19a3eb1abfbf8e64.exe)

running 6 tests
test automatic_admission_reserves_small_chips_before_greedy_remainder ... ok
test custom_admission_preserves_paired_counts_and_forces_fixed_buy_in ... ok
test invalid_ordered_settings_and_buy_in_caps_are_rejected ... ok
test arbitrary_resource_caps_above_the_limit_are_rejected ... ok
test admission_rejects_crossing_the_configured_room_cap ... ok
test automatic_inventory_conserves_every_selected_buy_in ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\chip_inventory.rs (backend/target\debug\deps\chip_inventory-58c7797dc1f7c59c.exe)

running 3 tests
test rejected_payments_preserve_the_original_inventory ... ok
test bank_exchange_and_refund_preserve_exact_value ... ok
test manual_payment_and_numeric_debit_have_identical_remaining_value ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s

     Running tests\chip_math.rs (backend/target\debug\deps\chip_math-0edd122a6ff34960.exe)

running 2 tests
test malformed_templates_overflow_and_resource_exhaustion_are_rejected ... ok
test custom_change_is_optimal_and_manual_change_conserves_value ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\chip_service.rs (backend/target\debug\deps\chip_service-89fafa3c9bf1fd1c.exe)

running 1 test
test blocking_solver_keeps_runtime_responsive_and_retains_permit_on_cancellation ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.79s

     Running tests\completed_results.rs (backend/target\debug\deps\completed_results-a7e8eaf6fbd7d388.exe)

running 15 tests
test edges::completion_timestamp_rejects_negative_and_preserves_maximum ... ok
test edges::guest_only_completion_stores_only_an_anonymous_marker ... ok
test mismatched_hash_is_refused_before_admission ... ok
test coordinator::late_commit_ack_survives_request_task_cancellation ... ok
test edges::foreign_key_failure_cannot_leave_earlier_results_or_marker ... ok
test coordinator::exhausted_ambiguous_ack_retries_pause_with_same_input_for_resume ... ok
test identical_concurrent_submissions_apply_once ... ok
test coordinator::real_sqlite_busy_retries_after_external_writer_releases_lock ... ok
test coordinator::cancelled_reply_and_owner_drop_drain_bounded_accepted_work ... ok
test rollback_conflicting_hash_and_partial_participants_are_rejected ... ok
test atomic_results_and_ambiguous_commit_retry_apply_once ... ok
test edges::maximum_and_above_javascript_integer_amounts_survive_reopen ... ok
test edges::aggregate_limits_rollback_earlier_participants_without_float_promotion ... ok
test changed_metadata_or_result_and_missing_aggregate_are_permanent_conflicts ... ok
test every_precommit_stage_rolls_back_all_writes ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s

     Running tests\custom_solver_actor.rs (backend/target\debug\deps\custom_solver_actor-f9c28828c104afa8.exe)

running 1 test
test custom_actor_keeps_live_solver_through_churn_and_commits_exact_counts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.60s

     Running tests\database_constraints.rs (backend/target\debug\deps\database_constraints-e32fddc4b4263f9e.exe)

running 4 tests
test identity_constraints_reject_invalid_and_duplicate_registered_users ... ok
test aggregate_constraints_reject_guests_inconsistent_counts_and_numeric_overflow ... ok
test completion_constraints_reject_guests_partial_results_and_invalid_hashes ... ok
test sessions_reject_raw_tokens_guests_and_invalid_expiry ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests\database_integrity.rs (backend/target\debug\deps\database_integrity-544adc519e7d694e.exe)

running 4 tests
test initialization_rejects_missing_required_index ... ok
test initialization_rejects_unexpected_result_triggers ... ok
test initialization_rejects_existing_foreign_key_violations ... ok
test initialization_rejects_existing_check_violations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests\database_schema.rs (backend/target\debug\deps\database_schema-ba9b5d8bb6f3d38f.exe)

running 7 tests
test persistence_conversions_preserve_integer_boundaries_without_truncation ... ok
test unsafe_sqlite_versions_are_rejected ... ok
test incompatible_existing_schema_prevents_initialization ... ok
test changed_migration_checksum_prevents_initialization ... ok
test persistent_integer_boundaries_survive_reopening ... ok
test migrations_and_durable_pragmas_are_idempotent ... ok
test invalid_schema_and_duplicate_result_are_rejected ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests\domain_types.rs (backend/target\debug\deps\domain_types-1b3fb17751a08449.exe)

running 12 tests
test exact_money_round_trip ... ok
test count_limits_reject_out_of_range_and_non_integer_json ... ok
test numeric_json_is_rejected_at_every_exact_quantity_boundary ... ok
test overflow_underflow_and_malformed_amounts_are_rejected ... ok
test signed_net_boundaries_are_exact ... ok
test zero_and_maximum_arithmetic_boundaries_are_exact ... ok
test invalid_signed_decimals_are_rejected ... ok
test typed_uuid_json_round_trips_and_rejects_invalid_values ... ok
test revisions_and_counters_preserve_the_full_u64_range ... ok
test decimal_round_trip_preserves_value_when_amount_is_valid ... ok
test checked_arithmetic_matches_wide_oracle_when_operands_are_valid ... ok
test signed_delta_matches_wide_oracle_when_stacks_are_valid ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\engine_contract.rs (backend/target\debug\deps\engine_contract-7149f48497f3e86a.exe)

running 22 tests
test adapter_contract::invalid_adapter_action_preserves_engine_state ... ok
test adapter_contract::typed_adapter_projects_each_recipient_before_encoding ... ok
test adapter_contract::serialized_projection_contains_only_recipient_private_value ... ok
test adapter_contract::fake_transport_rejects_client_supplied_identity_and_awards ... ok
test altered_participant_snapshot_cannot_resolve_active_hand ... ok
test award_contract::prepared_awards_are_visible_only_after_exact_commit ... ok
test award_contract::projection_rejects_undealt_recipients ... ok
test idle_and_committed_states_reject_resolution ... ok
test double_and_stale_commits_cannot_finalize_another_hand ... ok
test double_commit_preserves_committed_awards ... ok
test invalid_actions_leave_playing_state_unchanged ... ok
test non_poker_engine_uses_same_contract ... ok
test outcome_cannot_be_committed_before_resolution ... ok
test pending_outcome_blocks_actions_and_new_hand ... ok
test rejection_contract::active_hand_cannot_be_replaced ... ok
test rejection_contract::changed_hand_user_or_starting_stack_cannot_resolve ... ok
test rejection_contract::idle_commit_preserves_idle_state ... ok
test rejection_contract::pending_resolution_cannot_replace_frozen_outcome ... ok
test rejection_contract::unknown_actor_cannot_resolve_a_hand ... ok
test reused_last_hand_id_is_rejected ... ok
test stale_commit_preserves_the_next_playing_hand ... ok
test wrong_hand_or_hash_preserves_pending_outcome ... ok

test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\foundation.rs (backend/target\debug\deps\foundation-5933b51104ebd90c.exe)

running 2 tests
test configuration_defaults_are_valid ... ok
test ephemeral_listen_port_is_rejected ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\hand_evaluation.rs (backend/target\debug\deps\hand_evaluation-5c24cf289ab6c0de.exe)

running 3 tests
test duplicate_invalid_cards_and_kicker_traps_are_detected ... ok
test release_evaluator_benchmark ... ok
test exhaustive_histogram_and_seven_card_oracle_agree ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.57s

     Running tests\hand_lifecycle.rs (backend/target\debug\deps\hand_lifecycle-0afec77a065d5960.exe)

running 14 tests
test hand_lifecycle::failures::duplicate_principals_accounts_and_out_of_range_rosters_are_atomic ... ok
test heads_up_transition_advances_prior_big_blind_even_when_button_survives ... ok
test hand_lifecycle::inventory::missing_or_underbounded_solvers_reject_before_any_blind_is_published ... ok
test hand_lifecycle::failures::invalid_settings_never_replace_the_ready_table ... ok
test hand_lifecycle::failures::eligibility_skips_waiting_sitout_zero_and_vacancies_without_compaction ... ok
test insufficient_ready_players_and_mid_hand_participant_changes_are_rejected ... ok
test hand_lifecycle::failures::registered_facts_are_owned_and_accounting_order_is_not_seat_order ... ok
test hand_lifecycle::failures::partial_entropy_failure_preserves_roster_blinds_and_first_button ... ok
test heads_up_and_multiway_blind_order_are_correct ... ok
test reserved_player_is_dealt_only_in_next_valid_hand_with_prior_positions ... ok
test transition_to_heads_up_advances_even_when_prior_big_blind_left ... ok
test short_blinds_are_all_in_without_voluntary_action ... ok
test hand_lifecycle::inventory::blind_posting_conserves_arbitrary_positive_stacks ... ok
test hand_lifecycle::inventory::custom_blind_exchange_conserves_exact_numeric_and_inventory_value ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

     Running tests\lobby_api.rs (backend/target\debug\deps\lobby_api-c489794458355cff.exe)

running 17 tests
test discovery_rejects_queries_and_duplicate_sensitive_headers ... ok
test mutation_policy::invalid_buyin_and_unknown_selectors_never_grant_membership ... ok
test actor::independent_rooms_follow_current_actor_occupancy_and_real_phases ... ok
test mutation_security::merged_common_uri_and_join_methods_have_typed_noncacheable_fallbacks ... ok
test mutation_policy::checked_settings_reject_invalid_values_without_publishing_rooms ... ok
test mutation_security::anonymous_bootstrap_revoked_and_expired_principals_cannot_create ... ok
test discovery_denies_missing_bootstrap_and_revoked_sessions ... ok
test discovery_returns_all_128_rooms_and_creation_rejects_the_129th ... ok
test discovery_fails_instead_of_copying_metadata_when_actor_inbox_is_full ... ok
test mutation_security::mutations_enforce_constant_time_csrf_origin_and_unambiguous_headers ... ok
test mutation_security::mutations_reject_malformed_variant_path_and_bounded_body_inputs ... ok
test mutations::custom_and_numeric_creation_preserve_exact_checked_settings ... ok
test creation_discovery_and_live_counts_follow_actor_state ... ok
test mutation_policy::code_and_id_share_password_failure_budget ... ok
test protected_rooms_publish_exact_settings_but_no_credentials_or_game_payload ... ok
test unseated_registered_and_guest_principals_discover_an_empty_lobby ... ok
test code_join_does_not_bypass_password_or_capacity ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.24s

     Running tests\lobby_counts.rs (backend/target\debug\deps\lobby_counts-7a6efbd643e096ac.exe)

running 1 test
test lobby_metadata_accepts_only_bounded_integer_counts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\lobby_live.rs (backend/target\debug\deps\lobby_live-922ced9b60a14b50.exe)

running 10 tests
test security::subscription_before_valid_csrf_hello_closes_without_lobby_data ... ok
test fifo::one_socket_keeps_room_start_before_its_ack_while_receiving_live_lobby_updates ... ok
test phases::real_actor_streets_and_retirement_publish_only_changed_public_content ... ok
test security::server_push_preserves_registered_durable_idle_and_expired_source_does_not_starve_guest ... ok
test maximum_unicode_and_escaped_rooms_are_reconstructed_from_every_bounded_socket_part ... ok
test recovery::initialized_observer_recovers_after_temporary_capture_failure_without_resubscribing ... ok
test recovery::rejected_resubscription_preserves_the_previously_initialized_observer ... ok
test recovery::failed_initial_subscription_is_rejected_and_requires_a_fresh_successful_subscribe ... ok
test unseated_subscriptions_receive_http_creation_admission_and_fresh_acknowledged_snapshots ... ok
test backpressure::slow_multipart_observer_does_not_block_a_healthy_socket_or_room_admission ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.16s

     Running tests\lobby_parts.rs (backend/target\debug\deps\lobby_parts-728e261002e5968c.exe)

running 4 tests
test source_mutation_cannot_change_a_prepared_revision ... ok
test failed_lobby_set_leaves_queue_unchanged ... ok
test exact_queue_capacity_admits_whole_set_or_changes_nothing ... ok
test complete_large_lobby_fits_bounded_delivery ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

     Running tests\lobby_parts_edges.rs (backend/target\debug\deps\lobby_parts_edges-acce6008a518e960.exe)

running 5 tests
test invalid_source_sets_fail_closed ... ok
test malformed_part_scalars_and_unknown_fields_are_rejected ... ok
test exact_serialized_part_boundary_is_enforced ... ok
test critical_fifo_survives_batches_and_closed_admission ... ok
test all_supported_shapes_round_trip_without_losing_rooms ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.22s

     Running tests\lobby_wire.rs (backend/target\debug\deps\lobby_wire-43a39c39b372f473.exe)

running 1 test
test rust_queue_exports_complete_large_revisions ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.44s

     Running tests\participant_snapshot.rs (backend/target\debug\deps\participant_snapshot-f0525cfef4de87a7.exe)

running 3 tests
test empty_snapshot_is_rejected ... ok
test duplicate_principals_and_users_are_rejected ... ok
test snapshot_keeps_authorized_facts_after_membership_changes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\pending_outcome.rs (backend/target\debug\deps\pending_outcome-b50ed699dbb9d7c5.exe)

running 7 tests
test credits_exceeding_end_stack_are_rejected ... ok
test chip_gain_without_award_is_rejected_before_hashing ... ok
test canonical_payload_changes_with_frozen_identity_and_start_stack ... ok
test canonical_payload_is_order_independent_and_hashes_exact_bytes ... ok
test unbalanced_outcome_is_rejected ... ok
test missing_duplicate_and_foreign_results_are_rejected ... ok
test refund_does_not_count_as_win_and_showdown_win_requires_award ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\pot_settlement.rs (backend/target\debug\deps\pot_settlement-6c9654a9831c9f0f.exe)

running 8 tests
test folded_winners_and_duplicate_or_unconfirmed_awards_are_rejected ... ok
test edges::commit_preserves_reservations_next_hand_flags_and_frozen_zero_net_departures ... ok
test side_pots_refunds_and_odd_chips_conserve_every_unit ... ok
test edges::stale_and_foreign_receipts_preserve_playing_pending_and_committed_phases ... ok
test edges::board_tie_excludes_folded_money_from_eligibility_but_not_pots ... ok
test inventory::blind_only_terminal_preparation_failure_preserves_idle_roster ... ok
test inventory::terminal_payment_and_runout_roll_back_when_any_inventory_cannot_be_prepared ... ok
test properties::generated_all_ins_and_folds_conserve_exact_awards_and_frozen_participants ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

     Running tests\projection_seat_ownership.rs
(backend/target\debug\deps\projection_seat_ownership-fa7daa1b44662048.exe)

running 5 tests
test current_availability_is_projected_when_completed_hand_is_committed ... ok
test hand_balances_remain_authoritative_when_betting_is_live ... ok
test hand_balances_remain_authoritative_when_awards_are_pending ... ok
test current_seat_owns_new_grant_when_same_principal_rejoins_elsewhere ... ok
test current_seat_owns_rebuy_when_completed_hand_is_committed ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\protocol_boundaries.rs (backend/target\debug\deps\protocol_boundaries-ae629990f45b85dc.exe)

running 9 tests
test exact_scalar_boundaries_round_trip_when_canonical ... ok
test numeric_counts_reject_out_of_range_values ... ok
test identities_and_card_faces_reject_noncanonical_input ... ok
test scalar_overflow_and_noncanonical_text_are_rejected ... ok
test player_action_rejects_missing_revision ... ok
test every_action_accepts_only_its_explicit_fields ... ok
test player_action_round_trips_zero_and_maximum_revision ... ok
test player_action_rejects_numeric_and_noncanonical_revision ... ok
test private_state_fields_are_rejected_inside_server_snapshots ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\protocol_contract.rs (backend/target\debug\deps\protocol_contract-c1542431bd20ba14.exe)

running 5 tests
test malformed_versions_are_invalid_messages_when_not_unsigned_integers ... ok
test rest_version_and_principal_injection_are_rejected ... ok
test guest_stats_error_round_trips_without_saved_history ... ok
test invalid_version_identity_fields_and_numeric_money_are_rejected ... ok
test generated_contract_matches_serialized_fixtures ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\room_actor.rs (backend/target\debug\deps\room_actor-1e74f3e469ef3850.exe)

running 12 tests
test mailbox::bounded_mailbox_retains_accepted_work_after_reply_cancellation ... ok
test boundaries::stale_context_illegal_actions_and_non_admin_start_preserve_state ... ok
test mailbox::actor_admission_preserves_frozen_hand_and_releases_leases_on_abort ... ok
test boundaries::all_in_player_is_never_timed_out_while_other_players_check ... ok
test settlement::pending_settlement_services_reads_without_awards_until_exact_receipt ... ok
test stale_timer_races_and_forged_system_commands_do_not_mutate ... ok
test boundaries::idle_mailbox_deadline_folds_without_a_client_action ... ok
test mailbox::cancelled_queued_join_keeps_one_grant_until_actor_is_dropped ... ok
test mailbox::dropped_unrun_actor_releases_queued_requests_and_members ... ok
test monotonic_turns_and_generic_engine_are_serialized ... ok
test settlement::wrong_or_dropped_receipts_leave_pending_outcome_unpublished ... ok
test boundaries::deadline_action_wins_before_but_never_at_or_after_boundary ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.77s

     Running tests\room_admin.rs (backend/target\debug\deps\room_admin-6c2e910509b7cb88.exe)

running 9 tests
test expired_admin_controls_leave_state_unchanged ... ok
test non_admin_and_foreign_controls_leave_state_unchanged ... ok
test edges::resume_during_live_hand_keeps_queued_pause_and_turn ... ok
test pause_between_hands_blocks_start_until_resume ... ok
test live_pause_preserves_exact_turn_view_and_timeout ... ok
test requested_pause_becomes_effective_only_after_exact_commit ... ok
test resume_during_pending_settlement_rejects_without_mutation ... ok
test edges::wrong_receipt_never_activates_requested_pause_or_allows_resume ... ok
test edges::generic_game_pause_commits_before_becoming_effective ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.48s

     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
test subscribed_admin_receives_publication_before_control_ack ... ok
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
test wire_retry_preserves_close_requested_after_failure ... ok
test wire_retry_preserves_close_requested_before_failure ... ok
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests\room_admission.rs (backend/target\debug\deps\room_admission-53a6c05669e60746.exe)

running 8 tests
test edges::malformed_codes_buy_ins_and_unauthenticated_grants_are_denied ... ok
test races::concurrent_same_room_rejoins_grant_once_at_exact_circulation_cap ... ok
test races::concurrent_full_room_and_global_seat_claims_never_leak_grants ... ok
test edges::principal_creation_and_password_failure_budgets_are_enforced ... ok
test edges::numeric_buy_in_and_password_id_rejoin_keep_original_inventory ... ok
test races::simultaneous_wrong_passwords_cannot_overrun_principal_failure_budget ... ok
test public_and_password_code_admission_assigns_exact_stacks ... ok
test wrong_password_full_room_duplicate_seat_and_room_limit_are_denied ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.26s

     Running tests\room_cancellation.rs (backend/target\debug\deps\room_cancellation-8f57ca43e0755ae7.exe)

running 1 test
test repeated_cancelled_hash_and_solver_preparation_never_publish_membership ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests\room_close.rs (backend/target\debug\deps\room_close-feb7e7e658ef7417.exe)

running 5 tests
test settling_wire_close_waits_for_exact_completion_before_terminal ... ok
test active_wire_close_waits_for_exact_completion_before_terminal ... ok
test deferred_close_publishes_context_for_other_principals_legal_wire_action ... ok
test nonsubscribed_close_preserves_ack_without_implicit_subscription ... ok
test subscribed_close_preserves_terminal_and_releases_membership ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.43s

     Running tests\room_departure.rs (backend/target\debug\deps\room_departure-041c12446b143aae.exe)

running 7 tests
test oldest_held_succession_uses_pre_and_post_attach_admission_not_uuid ... ok
test edges::expired_departure_rejects_without_releasing_the_seat ... ok
test edges::playing_and_pending_departure_preserve_turn_and_frozen_outcome ... ok
test nonadmin_self_departure_preserves_the_incumbent ... ok
test native_departure_updates_real_authenticated_remaining_websockets ... ok
test departure_transfers_authority_and_releases_the_global_fence ... ok
test edges::foreign_repeated_and_final_member_departure_reject_without_mutation ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.09s

     Running tests\room_release.rs (backend/target\debug\deps\room_release-c91fecb8c0d04f4f.exe)

running 9 tests
test engine_release_allows_empty_roster_without_actor_orphan_policy ... ok
test non_poker_release_obeys_same_between_hand_contract ... ok
test unknown_player_release_is_typed_and_atomic ... ok
test prehand_release_returns_exact_balance_and_preserves_other_seats ... ok
test blind_only_all_in_pending_release_rejects_without_current_actor ... ok
test committed_release_retains_result_and_heads_up_big_blind_progression ... ok
test playing_release_rejects_dealt_and_undealt_seats ... ok
test pending_release_preserves_outcome_participants_hash_and_views ... ok
test custom::custom_release_keeps_owned_solver_and_exact_committed_inventory ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.18s

     Running tests\room_settings.rs (backend/target\debug\deps\room_settings-abe62a00b1df242c.exe)

running 1 test
test malformed_settings_and_passwords_are_rejected ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\room_settings_service.rs (backend/target\debug\deps\room_settings_service-eae71d3a07be9cc0.exe)

running 5 tests
test automatic_update_reassigns_grant_without_charging_creation_quota ... ok
test authority::foreign_non_admin_other_seat_and_stopped_requests_preserve_configuration ... ok
test modes::mode_transitions_replace_exact_grants_and_later_admission_policy ... ok
test lease::replaced_custom_lease_survives_eviction_and_rejections_then_plays_exactly ... ok
test worker::busy_worker_preflight_and_cancelled_preparation_leave_the_room_unchanged ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.81s

     Running tests\room_settings_updates.rs (backend/target\debug\deps\room_settings_updates-424ffeffe8a17f07.exe)

running 8 tests
test edges::advisory_preflight_does_not_reserve_a_sole_seat_or_admin_authority ... ok
test mailbox::cancelled_replies_keep_two_complete_replacements_in_mailbox_order ... ok
test generic::generic_factory_rejections_preserve_the_engine_then_fresh_replacement_can_act ... ok
test replacement_reassigns_the_sole_admin_grant_when_preflight_succeeds ... ok
test edges::foreign_room_and_live_pending_and_committed_hands_reject_without_mutation ... ok
test mailbox::unsent_full_closed_and_queued_actor_drop_release_candidate_resources ... ok
test edges::expired_session_rejects_prepared_candidate_without_changing_publication ... ok
test edges::paused_first_hand_failure_still_allows_replacement_without_resuming ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests\room_settlement_failure_native.rs
(backend/target\debug\deps\room_settlement_failure_native-cda6a3dc487b7465.exe)

running 5 tests
test prior_committed_result_survives_second_hand_failure_and_retry ... ok
test unauthorized_retry_and_pending_controls_cannot_bypass_failure ... ok
test explicit_failure_retries_identical_outcome_until_exact_success ... ok
test pause_requested_during_failure_survives_storage_resume ... ok
test pause_requested_before_failure_survives_storage_resume ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.42s

     Running tests\runtime_lifetime.rs (backend/target\debug\deps\runtime_lifetime-c9546844f7c3553f.exe)

running 3 tests
test cancelled_creation_and_invalid_source_leave_no_grants ... ok
test full_runtime_refuses_room_129_without_affecting_live_actors ... ok
test runtime_drop_stops_actors_retires_codes_and_releases_seats ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s

     Running tests\runtime_limits.rs (backend/target\debug\deps\runtime_limits-588f24af03f5016f.exe)

running 1 test
test exhausted_creation_budget_rejects_custom_room_before_busy_solver ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s

     Running tests\runtime_rooms.rs (backend/target\debug\deps\runtime_rooms-ac684e1e24eaa907.exe)

running 3 tests
test automatic_custom_and_numeric_creation_run_real_actors ... ok
test pending_outcome_remains_unawarded_until_durable_integration ... ok
test password_and_code_admission_use_same_live_registry ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.85s

     Running tests\seat_positions.rs (backend/target\debug\deps\seat_positions-cb1c8f0c92ab1b35.exe)

running 3 tests
test malformed_seats_and_position_sets_are_rejected ... ok
test every_first_hand_subset_uses_lowest_active_button ... ok
test every_seat_subset_and_prior_anchor_obeys_moving_button_policy ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

     Running tests\solver_cancellation.rs (backend/target\debug\deps\solver_cancellation-2db8892650256b6b.exe)

running 1 test
test both_apis_keep_worker_admission_when_queued_requester_is_cancelled ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s

     Running tests\solver_constructor.rs (backend/target\debug\deps\solver_constructor-33b64050cbbbd28e.exe)

running 3 tests
test numeric_custom_constructor_keeps_lease_without_requiring_inventory ... ok
test constructor_drops_provisional_lease_when_grant_is_rejected ... ok
test constructor_rejects_missing_mismatched_or_underbounded_custom_lease ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s

     Running tests\solver_leases.rs (backend/target\debug\deps\solver_leases-62927054fe51036d.exe)

running 6 tests
test evicted_canonical_key_reuses_resident_when_all_slots_are_owned ... ok
test exhausted_budget_rejects_before_build_and_recovers_after_drop ... ok
test evicted_live_key_reuses_resident_when_reacquired ... ok
test all_136_residents_are_accounted_and_the_next_build_is_busy ... ok
test active_profiles_are_not_limited_to_cache_capacity ... ok
test repeated_churn_prunes_dead_keys ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\state_masking.rs (backend/target\debug\deps\state_masking-3347e88061fb38c6.exe)

running 9 tests
test edges::sanitized_errors_serialize_no_diagnostic_values ... ok
test edges::illegal_current_actor_target_does_not_change_any_recipient_capture ... ok
test edges::pending_and_failure_payloads_withhold_prepared_all_in_awards ... ok
test edges::last_committed_result_survives_new_hand_and_failed_receipts ... ok
test opponents_folded_cards_deck_and_errors_never_leak ... ok
test own_cards_and_legitimate_showdown_are_projected ... ok
test fold_win_keeps_winner_private_for_every_recipient ... ok
test legal_bounds_are_only_projected_to_the_current_actor ... ok
test edges::every_table_size_masks_each_street_and_all_in_runout ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s

     Running tests\ws_idle.rs (backend/target\debug\deps\ws_idle-c892b9eade6cca89.exe)

running 20 tests
test expiry::malformed_commands_and_wrong_pong_do_not_renew ... ok
test expiry::matching_heartbeat_pong_renews_without_protected_command ... ok
test blocked::repeated_socket_close_releases_renewal_and_connection_budget ... ok
test expiry::inactivity_expires_original_registered_lease ... ok
test expiry::guest_activity_never_extends_original_twenty_four_hour_expiry ... ok
test blocked::accepted_touch_finishes_safely_after_socket_requester_cancels ... ok
test blocked::sqlite_blocked_touch_does_not_block_authorized_socket_snapshots ... ok
test fatal_storage::metadata_integrity_failure_still_revokes_all_authority ... ok
test expiry::continuous_registered_activity_stops_at_original_seven_day_absolute ... ok
test capacity::limited_renewal_keeps_only_known_lease_without_blocking_commands ... ok
test storage_failure::readonly_metadata_write_denies_new_authentication_without_poisoning_known_authority ... ok
test rotation::logout_after_pending_refresh_never_revives_old_token ... ok
test registered_commands_renew_original_lease_past_upgrade_idle_deadline ... ok
test rotation::logout_before_pending_refresh_never_revives_old_token ... ok
test rotation::rotation_after_pending_refresh_never_revives_old_token ... ok
test rotation::rotation_before_pending_refresh_never_revives_old_token ... ok
test fatal_storage::credential_transaction_busy_remains_fatal_not_maintenance ... ok
test storage_failure::continuing_busy_failure_expires_at_original_deadline_without_resurrection ... ok
test blocked::public_http_and_private_registered_socket_clock_proof ... ok
test storage_failure::actual_busy_timeout_preserves_known_leases_and_recovers ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.12s

     Running tests\ws_security.rs (backend/target\debug\deps\ws_security-3385c0f7c20a3819.exe)

running 12 tests
test hostile::heartbeat_pings_at_fifteen_and_closes_dead_socket_at_thirty ... ok
test handshake::no_identity_or_projection_before_csrf_hello ... ok
test authenticated_hello_receives_only_authorized_projection ... ok
test hostile::malformed_identity_foreign_room_and_future_controls_are_typed_rejections ... ok
test hostile::unmasked_frame_is_rejected_on_actual_socket ... ok
test hostile::handshake_rejects_forged_protocol_query_and_duplicate_headers ... ok
test hostile::shared_principal_burst_budget_closes_flood_without_blocking_other_player ... ok
test interruption::repeated_client_closes_release_reservations_without_affecting_other_principal ... ok
test ordering::logout_closes_live_socket_and_reconnect_reauthorizes ... ok
test backpressure::slow_socket_overflow_does_not_disconnect_healthy_publication ... ok
test bad_origin_expiry_oversize_and_backpressure_are_enforced ... ok
test hostile::hello_deadline_releases_socket_reservations ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.27s

   Doc-tests openholdem_backend

running 8 tests
test src\ws\commands.rs - ws::commands (line 3) - compile fail ... ok
test src\ws\settlement_port.rs - ws::settlement_port::SettlementRequest (line 9) - compile fail ... ok
test src\engine\ids.rs - engine::ids::HandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::PlayerId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::CommandId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::UserId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::RoomId (line 19) - compile fail ... ok
test src\engine\ids.rs - engine::ids::TurnId (line 19) - compile fail ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s

END UTC=2026-10-28T13:21:42.3161130Z EXIT=0 SECONDS=154.3204296

```
## Source: task20d1-gate-frontend-test.log
```text
START UTC=2026-10-28T13:21:54.8333907Z COMMAND=rtk proxy npm.cmd --prefix frontend run test
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 test
> vitest run


 RUN  v5.0.3 C:/Users/leovo/Desktop/Programmieren/HostedPoker/frontend

 Ô£ô src/foundation.test.ts (6 tests) 6ms
 Ô£ô src/utils/chip-config.test.ts (10 tests) 9ms
 Ô£ô src/utils/change.property.test.ts (2 tests) 48ms
 Ô£ô src/utils/chip-preview-engine.test.ts (17 tests) 30ms
 Ô£ô src/types/protocol.test.ts (53 tests) 75ms
 Ô£ô src/types/protocol-views.test.ts (26 tests) 43ms
 Ô£ô src/types/lobby.test.ts (31 tests) 75ms
 Ô£ô src/types/lobby-isolation.test.ts (7 tests) 157ms
    Blocking waiting for file lock on package cache
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `test` profile [unoptimized] target(s) in 1.23s
     Running tests\lobby_wire.rs (backend/target\debug\deps\lobby_wire-099107fb1b9c36e1.exe)
    Blocking waiting for file lock on package cache
    Blocking waiting for file lock on build directory
   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `dev` profile [unoptimized] target(s) in 2.18s
     Running `backend/target\debug\examples\export_chip_fixtures.exe --check`
 Ô£ô src/types/lobby-wire.test.ts (1 test) 3154ms
   Ô£ô reconstructs exact Rust 128-room queue frames without intermediate publication 3152ms
 Ô£ô src/utils/chips.test.ts (86 tests) 4898ms
   Ô£ô Rust parity and optimal change (46)
     Ô£ô matches on-disk oracle bytes when regenerated from actual Rust APIs 2917ms
   Ô£ô unsafe input and resource limits (40)
     Ô£ô bounds retained DP backing storage when maximum-cap tables churn 836ms

 Test Files  10 passed (10)
      Tests  239 passed (239)
   Start at  14:21:55
   Duration  6.26s (tests 54%, import 38%, transform 7%, worker 1%)

END UTC=2026-10-28T13:22:02.0895676Z EXIT=0 SECONDS=7.2561769

```
## Source: task20d1-gate-frontend-lint.log
```text
START UTC=2026-10-28T13:22:14.9978747Z COMMAND=rtk proxy npm.cmd --prefix frontend run lint
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 lint
> biome check . ../e2e ../biome.json

Checked 42 files in 40ms. No fixes applied.
END UTC=2026-10-28T13:22:15.5800370Z EXIT=0 SECONDS=0.5821623

```
## Source: task20d1-gate-frontend-typecheck.log
```text
START UTC=2026-10-28T13:22:34.4801190Z COMMAND=rtk proxy npm.cmd --prefix frontend run typecheck
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 typecheck
> tsc --noEmit && tsc --noEmit -p ../e2e/tsconfig.json

END UTC=2026-10-28T13:22:36.5207373Z EXIT=0 SECONDS=2.0406183

```
## Source: task20d1-gate-frontend-build.log
```text
START UTC=2026-10-28T13:22:53.4404768Z COMMAND=rtk proxy npm.cmd --prefix frontend run build
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError


> openholdem-frontend@0.1.0 build
> tsc --noEmit && vite build

[36mvite v8.3.4 [32mbuilding client environment for production...[36m[39m
transforming...
Ô£ô 110 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                  0.35 kB Ôöé gzip:  0.25 kB
dist/assets/index-h1tSWRZ9.js  283.19 kB Ôöé gzip: 87.20 kB

[32mÔ£ô built in 142ms[39m
END UTC=2026-10-28T13:22:55.2648926Z EXIT=0 SECONDS=1.8244158

```
## Source: task20d1-gate-clippy.log
```text
START UTC=2026-10-28T13:23:27.6049349Z COMMAND=rtk proxy cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets --all-features -- -D warnings
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.58s
END UTC=2026-10-28T13:23:28.4969476Z EXIT=0 SECONDS=0.8920127

```
## Source: task20d1-gate-fmt.log
```text
START UTC=2026-10-28T13:23:40.7453674Z COMMAND=rtk proxy cargo fmt --all --manifest-path backend/Cargo.toml -- --check
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

END UTC=2026-10-28T13:23:41.8022501Z EXIT=0 SECONDS=1.0568827

```
## Source: task20d1-gate-build.log
```text
START UTC=2026-10-28T13:23:50.3908766Z COMMAND=rtk proxy cargo build --locked --manifest-path backend/Cargo.toml --all-targets --all-features
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

   Compiling openholdem-backend v0.1.0 (C:\Users\leovo\Desktop\Programmieren\HostedPoker\backend)
    Finished `dev` profile [unoptimized] target(s) in 1.31s
END UTC=2026-10-28T13:23:51.9263863Z EXIT=0 SECONDS=1.5355097

```
## Source: task20d1-gate-consumer.log
```text
START UTC=2026-10-28T13:24:16.3084992Z COMMAND=rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_admin_wire_consumer
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.42s
     Running `backend/target\debug\examples\room_admin_wire_consumer.exe`
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
END UTC=2026-10-28T13:24:21.0978599Z EXIT=0 SECONDS=4.7893607

```
## Source: task20d1-gate-wire-consumer.log
```text
START UTC=2026-10-28T13:24:38.6218634Z COMMAND=rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_consumer
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.41s
     Running `backend/target\debug\examples\room_settlement_failure_consumer.exe`
native control + authenticated WS observations: AfterCommit; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: BeforeFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
native control + authenticated WS observations: AfterFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
END UTC=2026-10-28T13:24:40.7681165Z EXIT=0 SECONDS=2.1462531

```
## Source: task20d1-gate-native-consumer.log
```text
START UTC=2026-10-28T13:25:59.4199923Z COMMAND=rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_settlement_failure_native_consumer
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.40s
     Running `backend/target\debug\examples\room_settlement_failure_native_consumer.exe`
fixture-only native: explicit fail, identical retries, exact success once; no DB durability; cleanup complete
fixture-only native: pause before failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: pause during failure survives storage Resume; no DB durability; cleanup complete
fixture-only native: prior result retained until second exact success; no DB durability; cleanup complete
fixture-only native: forbidden retry and pending controls mutation-free; no DB durability; cleanup complete
END UTC=2026-10-28T13:26:04.2469247Z EXIT=0 SECONDS=4.8269324

```
## Source: task20d1-gate-close-consumer.log
```text
START UTC=2026-10-28T13:26:11.0410841Z COMMAND=rtk proxy cargo run --locked --manifest-path backend/Cargo.toml --example room_close_consumer
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `dev` profile [unoptimized] target(s) in 0.40s
     Running `backend/target\debug\examples\room_close_consumer.exe`
authenticated Close: subscribed=true; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated Close: subscribed=false; ACK then RoomClosed; fence released; same socket lobby/new room; old room unavailable; native close/logout; sockets/server/runtime/auth/database cleaned
authenticated deferred Close: pending=false; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
authenticated deferred Close: pending=true; acceptance without terminal; exact fixture receipt only; HandCompleted before RoomClosed at same committed revision; all owned resources cleaned; no DB durability claim
A close ACK accepted at N+1; B waiting for unsolicited ordinary intent context
two-principal progress teardown: sockets/server/actor/runtime/auth/database cleaned
authenticated two-principal deferred Close: A ACK before intent update; B legal wire Fold accepted from delivered N+1 context; exact fixture receipt only; both HandCompleted before RoomClosed at same committed revision; membership gone before terminal; all owned resources cleaned; no DB durability claim
END UTC=2026-10-28T13:26:14.8042138Z EXIT=0 SECONDS=3.7631297

```
## Source: task20d1-gate-focused.log
```text
START UTC=2026-10-28T13:26:24.5256454Z COMMAND=rtk proxy cargo test --locked --manifest-path backend/Cargo.toml --test room_admin_wire --test room_settlement_failure -- --nocapture
rtk.exe : [rtk] /!\ No hook installed ÔÇö run `rtk init -g` for automatic token savings
In C:\Users\leovo\Desktop\Programmieren\HostedPoker\.omo\notepads\openholdem-platform\task20d1-gate-run.ps1:24
Zeichen:1
+ & rtk proxy @argsForGate 2>&1 | Tee-Object -FilePath $log -Append
+ ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : NotSpecified: ([rtk] /!\ No ho...c token savings:String) [], RemoteException
    + FullyQualifiedErrorId : NativeCommandError

    Finished `test` profile [unoptimized] target(s) in 0.41s
     Running tests\room_admin_wire.rs (backend/target\debug\deps\room_admin_wire-866c3e60921a3672.exe)

running 9 tests
authenticated wire Pause/Resume Subscribed: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test subscribed_admin_receives_publication_before_control_ack ... ok
authenticated wire Pause/Resume Revoked: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test revoked_membership_cannot_administer_via_wire_or_native_handles ... ok
authenticated wire Pause/Resume RetryCloseBefore: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_before_failure ... ok
authenticated wire Pause/Resume Between: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test authenticated_pause_blocks_start_until_separate_wire_resume ... ok
authenticated wire Pause/Resume Authority: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test nonadmin_and_foreign_wire_controls_preserve_authoritative_state ... ok
authenticated wire Pause/Resume Expiry: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test expired_authenticated_wire_controls_preserve_actor_and_queue ... ok
authenticated wire Pause/Resume RetryCloseAfter: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test wire_retry_preserves_close_requested_after_failure ... ok
authenticated wire Pause/Resume RetryPause: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test failed_wire_resume_retries_identical_outcome_without_unpausing ... ok
authenticated wire Pause/Resume Live: verified; owned sockets/actor/HTTP/auth/database cleaned; trusted fixture receipts only, no DB durability claim
test live_wire_pause_retains_exact_turn_deadline_until_matching_commit ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s

     Running tests\room_settlement_failure.rs (backend/target\debug\deps\room_settlement_failure-746909e4c416571e.exe)

running 3 tests
native control + authenticated WS observations: AfterFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test failed_retry_remains_eligible_when_wire_close_follows_failure ... ok
native control + authenticated WS observations: AfterCommit; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test failed_second_hand_preserves_prior_result_when_native_retry_is_observed_on_wire ... ok
native control + authenticated WS observations: BeforeFailure; explicit failure, identical native retry, exact fixture receipt only; observed completion and terminal ordering; owned resources cleaned; no DB durability claim
test close_intent_survives_when_failure_and_identical_retry_follow_wire_close ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s

END UTC=2026-10-28T13:26:27.0784580Z EXIT=0 SECONDS=2.5528126

```
## Source: task20d1-correction-after.log
```text
OWNED_OLD_SHA256=89B31CBA52173A60F284CF1AD244E0CE7239777DEDD81606E84954E51B51DB74 OWNED_CURRENT_SHA256=96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D
AUDIT_PHASE=after UTC=2026-10-28T13:12:42.3170886Z NONOWNED_FROZEN_UNCHANGED=391 OWNED_PURELOC=122
RELEVANT_LIVE_PROCESS_COUNT=0

```
Frozen approved product/config/locks/foreign files PASS rows=620

## Evidence Assembly Audit

Actual assembly UTC: 2026-10-28T13:46:10.2721546Z. Independently recounted decoded raw historical backend467+docs8; frontend239; consumers9+3+5+5=22; repeatedwire9+C3wire3=12. Original RED1 executed/1failed. No fabricated UTC/exit substitution. Presentation-only trailing whitespace normalized; originals preserved by SHA256 below.

| Historical raw source | Original SHA256 |
| --- | --- |
| task20d1-red.log | C5CB2333B66B1801E0B0791CE541B99DAAB38D4BB385103204375189F3C983BF |
| task20d1-gate-backend.log | CF8A252FEE2F3F076DDA8DD36FC81E10BA7AC8AABFC86E3CD4719A0E8C2B0EEC |
| task20d1-gate-frontend-test.log | E54D4834832AA3EB9647A0AD9FE558C9F8DFB1245BD712746493C6CAA7A54A28 |
| task20d1-gate-frontend-lint.log | 00FADBDD5D1AF1AB6EBBF7FD32686EECB5434AED3E38F2B720B968600784973A |
| task20d1-gate-frontend-typecheck.log | 91FB3DD84227A419B806B1258F91DF4E3244241284634F203A6D57705E27FEAE |
| task20d1-gate-frontend-build.log | 0B401A72D918613A554C6F3A14D08A75809F9ABB9456A63519195E455D7DE651 |
| task20d1-gate-clippy.log | AB76560A84ECD97B20164CB2245611868CDFE2743AEF12CD1439B49A74AAD682 |
| task20d1-gate-fmt.log | BAA602AA08C2D8686C00495D8A888C13B4E9B96102631847A26E9A321DB32B59 |
| task20d1-gate-build.log | EC65D17F02975B239F17C8BB645FE49EC5E10A768029B605DBF517F151FD257E |
| task20d1-gate-consumer.log | 6A71D4795BF84B2D1E3A442B699C51525E08F278A087156B8A33D2AD2BEDFC8D |
| task20d1-gate-wire-consumer.log | F7C58CCE1CF45C679FD3C794C4A7F15FC63F3EC5FFF5F95CAC26EB5B540C055A |
| task20d1-gate-native-consumer.log | A3FD5C0EB92AA0A3A5D311537FA8B86601F296250C490BE8C96FF2FF44FFF320 |
| task20d1-gate-close-consumer.log | 3E977BB951F70B9F6B12FB302A5A372060FDC759B7E2360F787EABC3F42877F0 |
| task20d1-gate-focused.log | 8E0C701BB1FEBA52644E576FA923BD77D2197D67AF185519B26E08EBFE37369E |
| task20d1-correction-after.log | D2030A0E39AF7D0F02BE6C4FEE109009CDACAD72433FF678A9A63DBDD594C8EA |

## Final Approved Product SHA256

| Path | SHA256 |
| --- | --- |
| backend/src/ws/actor_transport.rs | C9481CC358371670350FF6E1AE0EBDD7A1793022815AACCF26BAFEFC308088B4 |
| backend/src/ws/codec.rs | B00BF6815F0FB02D1341AD24518A5878E6F84F6A6B89B2C356DC7F77E7EBF4CA |
| backend/src/ws/transport.rs | B1D00861001AF21C98869D3FB0782E5048024FA57A81D9BFFA0CA253888CB9D3 |
| backend/tests/settlement_failure_wire/scenario.rs | 7D57250DF94AB3F07F8C703495024B741C60BFB554B2DD40D151A6A82B83682A |
| backend/tests/ws_security/hostile.rs | 0E3ED28001091F802B5A73CE2406F24FFC78987D1A1731E321B93DEAA821E3CB |
| backend/tests/room_admin_wire.rs | AC2B13C3F574FFE8973FF09B125712E0B826F03896DB04CEFA338B8F20035ED9 |
| backend/tests/admin_wire/mod.rs | 96DEE21441043A8027494910AE8A426ADED35FA4ADBCA10B5DE315C28F1CCD1D |
| backend/tests/admin_wire/observe.rs | 0E25B1038CA00C7D6C1F9E1DC438B87FF63F303A31E6A93BB955E127C9AE0E72 |
| backend/tests/admin_wire/scenario.rs | 3D4A8DC4130DC632CEBE29CB426F16FBD1F478F684190302D0903786DE341425 |
| backend/tests/admin_wire/lifecycle.rs | D0EFC77525FB6EACFBC956ABE6F84835CA550B6BA89C4AF1658FDE13A099ECF8 |
| backend/tests/admin_wire/retry.rs | 29740F28276D42EE97C2887F8054E89677C783418C7C19B258C0CB94DC8CFABE |
| backend/tests/admin_wire/security.rs | A3835A654DCAF1D20A6B796F08A6B7A73FC709FE0E52E3215D7AA97C5AC86638 |
| backend/examples/room_admin_wire_consumer.rs | 323359038A9D4D5049C2FE532599C57E23DA6CCDE070E10AFB105943380665CC |
