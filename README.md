<h1 align="center">Tabby ML - Self-Hosted AI Coding Assistant on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a65c2?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Tabby ML, self-hosted code completion, repo context, in-editor chat</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tabby ML on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://lakegroup1987.github.io/tabby-ml/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend engineer at a small logistics software shop, running Tabby ML for about fourteen months. Most of the work is long-lived .NET services on Windows, plus a React admin panel, so the same repositories get touched week after week.

## Opening question

> Q: What does Tabby ML actually do for you on a normal working day?

The completion is the daily driver. I keep Tabby's editor plugin pointed at our own server on the LAN, so suggestions come back without a chat window or a click. During a refactor it finishes method bodies and repetitive null checks while I stay in the file. Chat is for the "where is this configured" questions.

## On the workflow

> Q: How do you start a project in Tabby ML?
​
I register the repository in the Tabby web UI under the Repositories panel and let the indexer do its pass before I touch any code. The first time, I skipped indexing and the completions were generic. Once the repo context was built, suggestions started pulling in our own helper classes and naming conventions.

> Q: What does the middle of a session look like?

Mostly editor plugin and the Chat panel side by side. When a suggestion is wrong, I open chat and ask about the surrounding files. The repository context toggle is what makes that useful, since it pulls in the real call sites instead of guessing. I keep the server log open on a second monitor to see context hits.
​
> Q: How do you wrap up and hand off work?

I commit as usual in Git, then use the Chat panel to draft the PR description from the diff. I also export the chat transcript for the ticket so the next person sees which files got discussed. No special export step in Tabby, I just copy it out of the panel.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Code completion | worth tuning first |
| Repository context | non-negotiable |
| Model size | smaller than you think |
| Chat panel | good for reading code |
| Server hardware | a spare desktop is fine |

## Closing question

> Q: What would you tell someone starting with Tabby ML today?

Register your repository in the Repositories panel on day one and let the index finish before judging anything. Without repository context the completions feel like a generic autocomplete. With it, they reflect your own codebase. That single step decides whether you keep it installed.

## Notes

Tabby ML is an open source project distributed under its own license terms. Model weights and third party components carry their own licenses. Product names and trademarks belong to their respective owners. This page is an independent write-up and is not affiliated with the Tabby ML maintainers.

<!-- m:95efc932cd -->

