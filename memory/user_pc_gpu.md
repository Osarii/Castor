---
name: user_pc_gpu
description: "The user's PC (separate from the Intel Mac) has an RTX 4060 8 GB VRAM, i5 11th gen, 16 GB DDR4 — that's where Ollama/embeddings run"
metadata:
  node_type: memory
  type: user
  originSessionId: ba1d44c2-7aa6-4be5-8a75-ccaf07f4b509
  modified: 2026-11-10T06:06:28.977Z
---

The user has two machines:

- **Intel Mac:** where Claude, Codex and the repos live. It uses MacPorts; see [[user_mac_macports]].
- **A PC:** RTX 4060 with 8 GB VRAM, Intel i5 11th gen and 16 GB DDR4 RAM.

Ollama, and with it the GPU embedding generation for Castor's search engine, runs on the PC (`http://192.168.1.145:11434`). The user-level environment variables `OLLAMA_HOST=0.0.0.0:11434` and `OLLAMA_NUM_PARALLEL=4` are set (2026-11-04). With 4 slots, `qwen3:8b` only stays 100% on the GPU with `num_ctx` ≤ 2048, which gives about 2.6× on batch jobs; at the default context it spills to 80% GPU. A reranker (`llama-server`, port 11435) also holds VRAM. Since 2026-11-04 it starts at logon from `Reranker.lnk` in `shell:startup` (which runs `C:\Users\lolol\AppData\Local\Reranker\start-reranker.bat`). The RX 480 didn't fit in the case, so the PC has only the 4060. Settings changes on the PC need the user (or the PC's Codex): a full Ollama restart means ending every `ollama.exe` and `ollama app.exe` in Task Manager, not just Quit from the tray. Estimates for model inference should assume that GPU, not the Mac CPU. The Mac's CPU is only the fallback.

Since 2026-11-09 the PC (Windows) has OpenSSH Server enabled (port 22, `sshd` set to start automatically). Since 2026-11-10 the Mac can log in without a password: `ssh -i ~/.ssh/id_ed25519_pc -o IdentitiesOnly=yes lolol@192.168.1.145 'powershell -NoProfile -Command "..."'` (key `mac-osariii-render` in `administrators_authorized_keys`; the default key is refused). Use it to check renders, Ollama and the GPU (`nvidia-smi`) instead of asking the user. While HyperFrames renders, the GPU shows only about 16%: Chrome captures frames on the CPU and ffmpeg encodes, so low GPU use doesn't mean the render stalled. PowerShell blocks `npx.ps1`, so use `npx.cmd`. Video renders (HyperFrames) run there. The project travels via `video-mcp/entrega/servidor.py` on the Mac (`http://192.168.1.101:8799`: GET the zip, PUT `/subir/<name>.mp4`).
