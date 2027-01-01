# Kvartik

<a href="https://kvartik.com/en/"><img src="crates/app/site/media/demo-en.webp" width="240" align="right"
alt="An invoice in Kvartik on a phone, with example data: the client, 900 $, the buttons to mark it paid and to get the PDF"></a>

**Kvartik** is a web app for sole proprietors in Armenia (ԱՁ, ИП) on turnover tax or micro-entrepreneurship.
It writes invoices and acts, keeps the books and counts the tax of each quarter.

- Site: <https://kvartik.com> · app: <https://kvartik.com/app/>
- In Armenian, Russian and English, on a computer and on a phone, nothing to install
- For IT freelancers with foreign clients, relocated entrepreneurs, local services, and accountants with many clients

## What it does

- **Invoices and acts** in three languages: PDF, sending, recurring invoices, an XML file for the ՊԵԿ system
- **Books** of income and expenses in AMD, USD and EUR at the Central Bank rate, with photos of receipts; XLSX and CSV
- **Turnover tax** by quarter, micro-entrepreneurship, yearly payments, deadlines and a calendar file
- **The return:** numbers by the fields of form 286 and a file for it; closing a quarter step by step, a mark that it is paid
- **Several entrepreneurs** in one app, with a summary of deadlines, income and backups
- **Search** by client, number or sum from any screen (Ctrl K, on a Mac Cmd K)
- **AI assistant** with the person's own key

## Where your data lives

- Only on your device and in a backup file under your password. The site has no database of the app's data.
- The one exception is a question to the AI assistant: it goes straight to the AI provider you connected.
- A browser can erase data by itself, so the app reminds about a backup every week. In Chrome and Edge on a computer it can
  put copies into a folder of OneDrive, Google Drive or Dropbox by itself.
- Two devices exchange changes by QR codes or text, both ways in one session, without a server.
- Without the network everything works except a new version, fresh Central Bank rates and the AI assistant.

## Price

- The first 3 documents of each entrepreneur are free, a trial key is free for 30 days
- «Standard» for one entrepreneur, «Pro» for accountants: <https://kvartik.com/en/buy/>
- When a key ends, your data stays open: only new documents and later quarters wait for a new key

## Status

Early development, versions 0.0.x. What changed: [CHANGELOG.md](CHANGELOG.md). What is next: [TASKS.md](TASKS.md).

- The calculation follows the text of the law and the written answer of ՊԵԿ to 24 questions (№ ԿՊ//3-3/16168-2026,
  2026-12-01). No accountant has checked it on real books yet; the app shows the rule behind each number and advises to check.
- **Not in the first version:** companies (ՍՊԸ), VAT payers, payroll, sending anything to ՊԵԿ by itself, a sync server.

## Plan

A version number means that everything of its line works; until then builds carry the numbers in between.

| Version | What | Ready when | State |
|---|---|---|---|
| 0.1 Core | profile, clients, invoices and acts in PDF, books, storage, backup, offline | the author sent a real invoice from the app | in work: all parts are ready |
| 0.2 Taxes | rules, tax of a quarter, yearly payments, deadlines, the return, licence | two accountants checked five real books | closed 2026-12-01: ՊԵԿ's written answer instead of accountants, the owner's decision |
| 0.3 Beta | first start, automatic copies, export, legal texts, first users | card payment opens: the beta ends with the launch (the owner's decision, 2027-01-01) | all parts are ready, waits for that day |
| 1.0 Launch | landing, free calculator, payment, channels | 100 paying customers or 2.4 million ֏ of yearly income | in work, see below |
| 1.1 Pro | several entrepreneurs, a summary | — | closed 2026-11-17 |
| 1.2 New legal forms | legal forms of Armenia beyond the sole proprietor | — | ahead |

What of 1.0 is ready:

- the landing in three languages with shots and a reel, the calculator, pages on turnover tax and for accountants
- guides: deadlines, health insurance, filing, paying, the settlement document
- buying a key by bank transfer; by card — built, opens after the bank has checked the site

## Build from source

- [Rust](https://rustup.rs) **1.100 or newer** (stable, edition 2024); an older one: `rustup update`
- [Trunk](https://github.com/trunk-rs/trunk) **0.22.2** or newer of 0.22
- in `PATH`, taken from their GitHub releases and compared with the sha256 next to the archive:
  [`wasm-bindgen` **0.2.130**](https://github.com/wasm-bindgen/wasm-bindgen/releases/tag/0.2.130) and `wasm-opt` of
  [binaryen **version_133**](https://github.com/WebAssembly/binaryen/releases/tag/version_133). Another version stops the build
  and says so.

```
rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.22.2
git clone https://github.com/cholakhyanerik/kvartik
cd kvartik/crates/app
trunk serve                   # then open http://127.0.0.1:8080/app/
```

- `trunk build --release` in `crates/app` writes the site into `crates/app/dist/`: the app in `app/`, the landing in the root.
- Offline work, installation and new versions are seen only in a release build, better on another port:
  `trunk serve --release --port 8081`.
- The site is deployed to Cloudflare Pages by CI only, after green checks.

## Code

| Crate | What it is |
|---|---|
| `crates/core` | everything that is checked without a browser: tax, deadlines, money, documents, data format |
| `crates/app` | the window: Leptos (CSR) in WebAssembly |
| `crates/ai` | the AI assistant, a frame on its own address `ai.kvartik.com` |
| `crates/calc` | the calculator of the landing, on the same tax code |
| `crates/sw` | the build step: site, landing, wasm parts, service worker |
| `crates/keygen` | issues licence keys on the author's machine; not part of the site |

- Rules of the work, one text for every coding agent: [CLAUDE.md](CLAUDE.md) = [AGENTS.md](AGENTS.md) = [GEMINI.md](GEMINI.md);
  details in [.claude/rules/](.claude/rules/)
- Design «Kvartik Night»: [docs/design/kvartik-night.md](docs/design/kvartik-night.md)
- Licence: the code is open to read, all rights belong to the author: [LICENSE](LICENSE)
