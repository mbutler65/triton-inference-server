<h1 align="center">Triton Inference Server - Multi-Model Inference Serving on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat" alt="Version 2026"></p>

<p align="center"><i>Triton Inference Server, model serving, GPU inference, Windows deployment, inference API</i></p>

<p align="center"><img src="./assets/cover.png" alt="Triton Inference Server on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Open Install Guide</h2>

<p align="center">
  <a href="https://mbutler65.github.io/triton-inference-server/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance ML engineer who has run Triton Inference Server for about three years, mostly standing up model endpoints for small studios and product teams. Work ranges from single-model demos to multi-model pipelines on mixed CPU and GPU hardware.
​
## Opening question

> Q: What does a normal working day with Triton look like for you?

Most mornings start with `curl` against the HTTP endpoint to confirm the models loaded cleanly. Then I check the model repository layout and watch the server log for load warnings. The rest of the day is usually request batching, version switching, and explaining to clients why a model needs specific input shapes.
​
## On the workflow

> Q: How do you start a new project in Triton?

I create the model repository first: one folder per model, a `config.pbtxt` for each, and the version subfolder inside. Running `tritonserver --model-repository=./models --model-control-mode=explicit` lets me load models one at a time and catch config errors early instead of debugging a wall of failures.
​
> Q: What does the middle of a session look like?

It is mostly the inference API and monitoring endpoints. I send test requests through the HTTP or gRPC endpoint, check batch sizes and latency in the metrics output, and tune `max_batch_size` and instance counts in `config.pbtxt`. If a model misbehaves, I reload just that model rather than restarting the whole server.

> Q: How do you wrap up and deliver?

I document the exact launch command and model repository structure, then hand over a script that starts the server with the explicit model control flag. Clients get the endpoint URL and a couple of sample requests. I also note which models use CPU versus GPU so nothing surprises them later.

## Hot takes

| Topic | Hot take |
|---|---|
| Dynamic batching | worth learning early |
| Ensemble models | overrated until you actually need them |
| Model config | best kept explicit |
| Versioning | underused, do it from day one |
| GPU metrics | check them before tuning anything |
​
## Closing question

> Q: What would you tell someone starting with Triton Inference Server today?

Set `--model-control-mode=explicit` from day one. It forces you to load models deliberately and makes config mistakes obvious right away instead of hiding them behind automatic loading. Also keep your model repository tidy; it saves you hours when a client asks why a version is not serving.

## Notes

Triton Inference Server is an open source project maintained by NVIDIA. Windows users should check current documentation for supported execution backends and platform behavior, since capabilities differ across releases.

<!-- m:895c8bf9d8 -->
