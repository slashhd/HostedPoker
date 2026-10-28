# Task 20 C3 Run 3 Frontend Static Gate

Status: INPROGRESS

- actualUTC initial clock: 2026-10-27T23:53:06.2777653Z.
- Deadline: 2026-10-28T02:08:52Z.
- Workspace: C:/Users/leovo/Desktop/Programmieren/HostedPoker (MAIN only).
- Read current frontend/package.json, plan Task 20 lines 433-463, learnings.md and issues.md before validation commands. No project AGENTS.md found.
- Exact scripts: lint = `biome check . ../e2e ../biome.json`; typecheck = `tsc --noEmit && tsc --noEmit -p ../e2e/tsconfig.json`; build = `tsc --noEmit && vite build`.
- Commands will use RTK proxy and PowerShell 5.1 with npm.cmd. RTK's no-hook warning is informational; no hook/configuration changes authorized.
- Scope: unchanged-client lint/typecheck/build only. No tests, parity/Rust/Cargo, install, server, browser, Git/index operations or product/config/lock changes.
- Byte-hash baseline and each gate receipt will be appended below. Build dist is expected ignored output, not source.
- No owned server/process assets. No visual QA, frontend 239-test rerun, DB durability, full C3 gate or independent C3 approval claimed.

## Baseline Byte Hashes

- Captured actualUTC 2026-10-27T23:53:42.9639927Z through `rtk proxy powershell -NoProfile -Command { ... }`, exit 0.
- Coverage: all 42 frontend files and 3 e2e files plus biome.json, .node-version, .nvmrc, .gitignore and .gitattributes; 50 files total. Includes all current frontend source, fixtures, generated types, configuration and package lock. Excludes node_modules, dist, test-results and playwright-report. No Git/index operation used to enumerate files; current physical files, including any untracked files, are covered, not a claim of tracked-status cleanliness.
- SHA256 aggregate: `E36A0F9EE1A3D5FB754C55189433EAE54DAF0723FDB785916E9A90EB78731C6A`.
- Algorithm: recursively enumerate regular files in frontend and e2e with the four excluded directory names, add the five root files above, Sort-Object FullName; each row is uppercase SHA256, byte length, relative forward-slash path separated by spaces. Aggregate is SHA256 of UTF-8 rows joined with LF and no terminal LF.
- Key byte hashes: package.json `C309E70E94474208D4B751717F01B28D865A3A8A3D18A268EA7BFF9F5C592DA4`; package-lock.json `C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B`; tsconfig.json `4E07EB05A82993AB5D43B827926A8942BB28BEB169E60AE59E5B8CDF41440ED0`; root biome.json `64B018F28E71034D9E0143C558E8C4D396B5CBAF885E1FEC39F1C6A9489DA556`.
- Preliminary hashing probe using `rtk proxy node -e ...` failed before reading/hashing files: first error `Expected ',', got ':'`, followed by `SyntaxError: missing ) after argument list`, Node v24.21.0. Native argument quoting stripped JavaScript quotes. Replaced only the read-only probe with PowerShell hashing; no gate failure or source mutation occurred. Successful hash probe printed 50 hash rows; PowerShell CLIXML module-preparation progress was informational.

## Lint Phase

- Exact repository command: `npm.cmd --prefix frontend run lint`, executed inside RTK proxy PowerShell 5.1, MAIN working directory.
- startUTC: 2026-10-27T23:53:51.5778006Z; endUTC: 2026-10-27T23:53:52.5861740Z; elapsed: 1000 ms.
- Exit code: 0. Captured merged native output records: 5 (including blank records; excludes wrapper metadata and RTK informational warning).

```text
> openholdem-frontend@0.1.0 lint
> biome check . ../e2e ../biome.json
Checked 42 files in 55ms. No fixes applied.
```

- Lint PASS; no source fixes. Typecheck and build remain pending.
- Receipt Markdown LSP diagnostic attempted: no server configured for .md. No installation or configuration change; no clean-LSP claim.

## Typecheck Phase

- Exact repository command: `npm.cmd --prefix frontend run typecheck`, executed inside RTK proxy PowerShell 5.1, MAIN working directory.
- startUTC: 2026-10-27T23:54:19.3498879Z; endUTC: 2026-10-27T23:54:21.5442238Z; elapsed: 2187 ms.
- Exit code: 0. Captured merged native output records: 4 (including blank records; excludes wrapper metadata and RTK informational warning).

```text
> openholdem-frontend@0.1.0 typecheck
> tsc --noEmit && tsc --noEmit -p ../e2e/tsconfig.json
```

- Typecheck PASS for both frontend and e2e compiler invocations; no diagnostics. Build and final hash comparison remain pending.

## Build Phase

- Exact repository command: `npm.cmd --prefix frontend run build`, executed inside RTK proxy PowerShell 5.1, MAIN working directory.
- startUTC: 2026-10-27T23:54:33.9613353Z; endUTC: 2026-10-27T23:54:36.5804606Z; elapsed: 2611 ms.
- Exit code: 0. Captured merged native output records: 13 (including blank records; excludes wrapper metadata and RTK informational warning).
- Native output below omits only ANSI color escapes:

```text
> openholdem-frontend@0.1.0 build
> tsc --noEmit && vite build
vite v8.3.4 building client environment for production...
transforming...
110 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                  0.35 kB | gzip:  0.25 kB
dist/assets/index-h1tSWRZ9.js    283.19 kB | gzip: 87.20 kB
built in 529ms
```

- Build PASS. Display above normalizes success glyphs/table separators to ASCII; counts and sizes are unchanged. Final hash comparison remains pending.

## Final Preservation And Verdict

- Status: COMPLETE / PASS, superseding initial INPROGRESS and intermediate pending statements above.
- Final hash actualUTC: 2026-10-27T23:54:57.4452887Z, before deadline 2026-10-28T02:08:52Z. Hash command exit 0, 50 files, printed `baselineMatch=True`.
- Baseline aggregate = final aggregate = `E36A0F9EE1A3D5FB754C55189433EAE54DAF0723FDB785916E9A90EB78731C6A`. No frontend/e2e/source/config/lock byte or path-set change in the covered files.
- Read .gitignore confirms `frontend/dist/` is ignored (line 3). Build outputs are not source edits and were not staged. No Git/index/staging/commit/push operation was performed.
- No dependencies installed, no product changes, no fixture regeneration, no Rust/Cargo/parity/test command. No owned persistent process, server, browser, port or process-cleanup asset; only synchronous gate commands. Existing unrelated files/processes preserved. Sole deliberate artifact edit is this receipt; no plan/Boulder/ledger/shared-notepad changes.
- Adversarial checks: dirty-worktree risk bounded by physical byte hashes (not a global clean-worktree assertion); stale-artifact risk bounded by fresh actual commands/time/exit output; misleading-output risk bounded by exact inspected scripts, native output counts and propagated exits; long-command risk bounded by 120000 ms tool timeouts and observed completion in 1000/2187/2611 ms. Other runtime/browser/DB adversarial cases N/A to unchanged-code static-only scope.
- No static gate blocker. Preliminary hash-probe quoting error was recovered without source edits. RTK no-hook warning remained informational. Markdown has no configured LSP; compiler scripts, not an LSP result, establish frontend typecheck evidence. TypeScript LSP installation remains declined; none attempted.
- Frontend 239 tests, backend fixture repair, actual full current-C3 gates and independent C3 approval remain separate, not satisfied by this receipt. No browser/visual/UI feature/DB durability claim.

## Shared Baseline And Final Manifest

Both fresh probes printed the identical following 50 `SHA256 bytes path` rows:

```text
D60F352D0DB1404C70AFB4BB8B2CA3FD1C610572AA40720E8A0B7BAA7885418C 19 .gitattributes
0F9C016490CF73671AE56BFFDB01FEA63C63C6B1C5505A882C392DB9244B3DA2 188 .gitignore
73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F 8 .node-version
73FB1B615E2043A933BE1C0895CDE4358036ACC28D785692509B822AA53C761F 8 .nvmrc
64B018F28E71034D9E0143C558E8C4D396B5CBAF885E1FEC39F1C6A9489DA556 634 biome.json
C9B94819FEA537DCC8FF0F76EA575E757AE8456759747DDB312B206A3F881A54 2608 e2e/chip-preview.spec.ts
91DC7D39F2DEADFB3CF0D420056DA9C023D5FF5592935F9FB8F811B59C031A6F 604 e2e/foundation.spec.ts
61F39ED65B8D5BF8039FAE1419B6199AD66790795453C52247273BEF8B599212 256 e2e/tsconfig.json
3B88D1057ADD6F92EC23DC22DD017E312DED13A042DEB0BA6F08BAD85D936456 35 frontend/.npmrc
8B20B8EA56F9A3366FA35A3F3807B0EAB44D919BA620E4B0A4474B4B2CCB1106 335 frontend/index.html
C309E70E94474208D4B751717F01B28D865A3A8A3D18A268EA7BFF9F5C592DA4 871 frontend/package.json
C151ADD00706CAAE46AA8EB30975D62E1B45E6D3C8F22F74C00DBAE47E60796B 60904 frontend/package-lock.json
C888357DEED5E7538794654ED7BA8E44CD18D5250C8DBB5FCF35DC100F381D59 1257 frontend/playwright.config.ts
B87397B593D5FC52EF110A637A089D5A619D2644AD08C266C7A124CBF70AB269 332 frontend/src/config.ts
3A9EF5A71718F0A0177358E19CFC69CE34B1DA757FD8E1CA237C8744BFE8AA73 708 frontend/src/foundation.test.ts
02F24ECBB7D6F4BF79432E95CFD37F7108477343B06C877AE9993A07414CF1C4 444 frontend/src/main.tsx
A79691A93B46E49CE460C26EF22AFCC03D6ECA1E63BF2EDBC20E96159510F6C9 14 frontend/src/types/generated/.gitattributes
33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1 59 frontend/src/types/generated/biome.json
4FED581D535490A6F0496857BCE68A13401EDDF8492822186C19EDB7F89BFD04 27614 frontend/src/types/generated/client.schema.json
75B00C093BCFA162F2CC39B067B9A38E451141CAD28423BF4777A3B4A9B5DE41 17892 frontend/src/types/generated/fixtures.json
38743A8A9974BFCB65CFB00DACBF6E76F0D25F36E4BFD794811F194472CC7D37 19779 frontend/src/types/generated/protocol.ts
E05701DC50362A88EF4F12541C6ADDF12A6D5D2214527DE8A7DA00A75A18C5AD 13186 frontend/src/types/generated/rest-request.schema.json
9457C54E7F47D25003935F7E1D3AC4E9DF84978B472DB2AA4122104563AD6397 30434 frontend/src/types/generated/rest-response.schema.json
5C0D3BF57F2C506C23D681654B66BF1F8CF120242082F4978F8AA1C44A3A7815 55595 frontend/src/types/generated/server.schema.json
AA99E8A20E14A07D7F08544F582E5E62281286B7DA8516F63EBBE69647C1B24C 7044 frontend/src/types/lobby.test.ts
F1FFB45D57C54945EFAC1E22EC85C50D5119E03F5CFCC6383C96872CE090625D 3627 frontend/src/types/lobby.ts
9AC5DF43E069944CA5FF8DBC3B11A0CBE46F78D68E10C492579A25058119CB4C 3783 frontend/src/types/lobby-isolation.test.ts
106BA62E64F30B51587AF324CCBBFE6D323F242E1CC4E55ED250485490D09FD1 901 frontend/src/types/lobby-test-support.ts
1037580BB8CF73BDD45393AB175A9788072EB4260E626F3DDBDEA4859CDC25CD 2694 frontend/src/types/lobby-wire.test.ts
FE4C4651FE0E08B4361334AAC5D1F0403FFDB633C47C72E70818718C40E22687 5690 frontend/src/types/protocol.test.ts
9E0E82CEA93EC38964B7BCF9AB50E365F99A8F4CBD898A2878B23BF7139B07F6 2177 frontend/src/types/protocol.ts
F65F168B3B28EB426BD2A92581FAE64206D90D90722A31176B9D309ACDA870E9 3731 frontend/src/types/protocol-views.test.ts
B25630F912DD8D7BD312727703DA31F1FCD89A774AE0510D8DD594D4832AAD09 2376 frontend/src/utils/change.property.test.ts
4B8EF6BAAC0C6772FE9D60E03A0F5BDD45EB87344EE623E07F9704C543013476 4342 frontend/src/utils/change.ts
B31957EC2F90375B89212D8F2B80C674F5500A0F94D67380C2C322DA40A8BD2A 1619 frontend/src/utils/chip-config.test.ts
FAEE23218D59F1D9C6BCD0BF73A0F7D986924322AA4C38D2FE40D0581F0977C9 4726 frontend/src/utils/chip-preview.browser.ts
2D2727B8F8A48D9FD8922C0A4EA555BBD610C5B222D5CAC46C2E05A8CBBDD96B 3844 frontend/src/utils/chip-preview.ts
153077C3427E9420FAD70244BEC908BF44BE2143730CE42183ECCA66A87FF3DA 226 frontend/src/utils/chip-preview.worker.ts
3A62264A6FA58F94175F89264D2D96FDB10916AACDC5583E2970F09F349FCAF3 2920 frontend/src/utils/chip-preview-engine.test.ts
78ADBBA21747AD1F4CBA2A6B5E2192052A44045302965BE5FBEF4C7ACDF743A7 2609 frontend/src/utils/chip-preview-engine.ts
EB22D7F79170AC22957B2BB571520674EE583627C54C7EE2584E56143F378E9D 4835 frontend/src/utils/chip-preview-protocol.ts
EE3DD06D0F2B75B01809FF98B388E9AB74B7494CADF389342A39AB27A86ADD06 8046 frontend/src/utils/chips.test.ts
BFA6AE10B63FFB6B821C7AEAE78AF689742396BFBB93A3B675337EBC39A56D39 6008 frontend/src/utils/chips.ts
33B58648E1438CE0A2F2E4995C737D7AED33E92476F3814D6395BDAC019E62E1 59 frontend/src/utils/fixtures/biome.json
3C5495860A9F0FFED04D1F9736D613F12D4DDB1712E8EDC19D66C4988AF804E1 11477 frontend/src/utils/fixtures/chips.json
069EC18262738655DE48E2738F36037C1524A0CB5CF0F0C35096B42A97DF387A 2362 frontend/src/utils/money.ts
CF67748CD7564CF25502D52C8940F1D535DAA238F416651666C06A269FCA40B9 3276 frontend/src/utils/README.md
4E07EB05A82993AB5D43B827926A8942BB28BEB169E60AE59E5B8CDF41440ED0 660 frontend/tsconfig.json
5240308EBEB01504B9A13BF043E020EE88103A35041C31DE34ED03E48BCB37FD 136 frontend/vite.config.ts
C4E8F4B94F3F4D42A67AB478EC135E04A5F6CEC947409078301788D3149C826C 722 frontend/vitest.config.ts
```

## Gate Reproduction Wrapper

Run from MAIN in PowerShell 5.1, substituting only the observed script name `lint`, `typecheck` or `build`:

```powershell
rtk proxy powershell -NoProfile -Command { $ProgressPreference='SilentlyContinue'; $start=[DateTime]::UtcNow; $timer=[Diagnostics.Stopwatch]::StartNew(); $output=@(& npm.cmd --prefix frontend run lint 2>&1); $code=$LASTEXITCODE; $timer.Stop(); $output; 'GATE=lint'; 'startUTC='+$start.ToString('o'); 'endUTC='+[DateTime]::UtcNow.ToString('o'); 'elapsedMs='+$timer.ElapsedMilliseconds; 'outputRecords='+$output.Count; 'exitCode='+$code; exit $code }
```
