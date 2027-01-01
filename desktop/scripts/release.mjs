#!/usr/bin/env node
// Tags a Typer release and pushes the tag. CI then builds installers for
// macOS, Windows and Linux and attaches them to the release.
//
//   node desktop/scripts/release.mjs            next alpha, e.g. v2.0.0-alpha.1
//   node desktop/scripts/release.mjs beta       next beta, e.g. v2.0.0-beta.1
//   node desktop/scripts/release.mjs stable     the version in tauri.conf.json, e.g. v2.0.0

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const PRE_RELEASE_NOTES = `Pre-release build of Typer for macOS, Windows, and Linux.

The Windows installer isn't code-signed yet: if SmartScreen appears, click More info -> Run anyway.`;

const STABLE_NOTES = `Typer v2.0.0 for macOS, Windows, and Linux.

- 100% Rust Tauri backend + Leptos WASM UI.
- 16 local Speech-to-Text models (NVIDIA Parakeet, OpenAI Whisper, Telegram TinyASR) + 9 offline Text-to-Speech voices.
- Interactive Arena AI-style STT & TTS comparison graph.
- Native single-modifier hotkeys on both macOS and Windows.

Note: If Windows SmartScreen appears on the unsigned installer, click More info -> Run anyway.`;

const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();
const fail = (message) => {
  console.error(`release: ${message}`);
  process.exit(1);
};

const args = process.argv.slice(2);
const dryRun = args.includes("--dry");
const channel = args.find((a) => !a.startsWith("--")) ?? "alpha";
if (!["alpha", "beta", "rc", "stable"].includes(channel)) {
  fail(`unknown channel "${channel}" (use alpha, beta, rc or stable)`);
}
const stable = channel === "stable";

const { version } = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url)));
const base = `v${version}-${channel}.`;

if (!dryRun) {
  try {
    execFileSync("gh", ["auth", "status"], { stdio: "ignore" });
  } catch {
    fail("install the GitHub CLI and run `gh auth login` first");
  }
  if (git("status", "--porcelain")) fail("commit or stash your changes first");
  git("fetch", "--tags", "--quiet");
  const branch = git("rev-parse", "--abbrev-ref", "HEAD");
  const upstream = git("rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}");
  if (git("rev-list", "--count", `${upstream}..HEAD`) !== "0") fail(`push ${branch} before tagging a release`);
}

const numbers = git("tag", "--list", `${base}*`)
  .split("\n")
  .map((tag) => Number(tag.slice(base.length)))
  .filter(Number.isInteger);
const tag = stable ? `v${version}` : `${base}${Math.max(0, ...numbers) + 1}`;

if (dryRun) {
  console.log(`Next release: ${tag}`);
  process.exit(0);
}

git("tag", "-a", tag, "-m", `Typer ${tag}`);
git("push", "origin", tag);

execFileSync(
  "gh",
  [
    "release",
    "create",
    tag,
    "--verify-tag",
    ...(stable ? [] : ["--prerelease"]),
    "--title",
    `Typer ${tag}`,
    "--notes",
    stable ? STABLE_NOTES : PRE_RELEASE_NOTES,
  ],
  { stdio: "inherit" },
);
console.log(`Pushed ${tag}. CI is building the installers:`);
console.log(`https://github.com/yoursexybhavya/typer/actions/workflows/desktop.yml`);
