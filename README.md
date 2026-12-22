<h1 align="center">Arize Phoenix - LLM Trace and Eval Workbench on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>
​
<p align="center"><i>Arize Phoenix - LLM observability, span tracing, offline evals, dataset curation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Arize Phoenix on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🪟 Windows Installer</h2>

<p align="center">
  <a href="https://orlovbeatriz211.github.io/arize-phoenix/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A platform engineer at a mid size AI product company, three years into building retrieval augmented assistants. They have run Arize Phoenix for about eighteen months, mostly to trace failing agent runs and keep evals honest before releases.

## Opening question

> Q: What does a normal day with Arize Phoenix actually look like?

Most mornings start in the trace view. The engineer filters for the last few hundred spans from the staging agent, sorts by latency, and looks for retrieval steps that returned nothing useful. From there it is usually the span detail pane, checking the rendered prompt against what the model actually saw.

## On the workflow

> Q: How do you get a project going in Arize Phoenix?

You point the Phoenix collector at your app and let it ingest OpenTelemetry spans, so there is no bespoke instrumentation to write. The engineer keeps one project per environment, staging and production, because mixing them makes the dataset views useless. Naming spans consistently up front pays off later.

> Q: What happens in the middle of a session when something looks off?

The engineer pivots from the trace table into the span tree and reads the child spans in order: retrieval, rerank, prompt assembly, generation. When a failure pattern repeats, it gets promoted into a curated dataset from the traces panel. That dataset then becomes the fixture for offline evals against the next prompt change.

> Q: How do you wrap up and hand work off?
​
Before a release, the engineer runs the eval suite on the curated dataset, then exports the run results and the dataset version for the reviewers. Screenshots of the trace comparisons go into the PR. The point is that anyone reviewing can see which spans changed and which scores moved.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Span naming | worth learning early |
| Prompt playground | overrated for debugging |
| Dataset curation | the real value |
| Sampling rate | best kept at defaults |
| Eval thresholds | tune them late |

## Closing question

> Q: What would you tell someone starting with Arize Phoenix today?

Pick a span naming convention on day one and never break it. The engineer's rule is that every span carries a short stage name plus the model or tool name, because six months in, search and filtering depend entirely on that consistency, and renaming later means redoing your datasets.

## Notes

Arize Phoenix is an open source project maintained by Arize AI. This page is an independent write up for Windows users and is not affiliated with or endorsed by Arize AI. Product names and trademarks belong to their respective owners.

<!-- m:126ebe2f8e -->
