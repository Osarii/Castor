#!/bin/zsh
# Corre las 4 fases visuales una tras otra con gpt-6.1-sol en esfuerzo bajo.
# Uso (desde la raíz del worktree): zsh orchestor/docs/roadmap/prompts-gravity-rust/correr-visual.sh
export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin"
D=orchestor/docs/roadmap/prompts-gravity-rust
for n in 1 2 3 4; do
  echo "=== FASE $n $(date) ===" >> $D/logs/visual.txt
  caffeinate -dimsu codex exec -m gpt-6.1-sol -c model_reasoning_effort=low -s danger-full-access \
    "$(cat $D/visual/fase-$n.md)" < /dev/null >> $D/logs/visual.txt 2>&1
  tail -3 $D/informes/visual-fase$n.md 2>/dev/null | grep -q "TERMINADA" || { echo "Fase $n no terminó; me detengo." >> $D/logs/visual.txt; break; }
done
