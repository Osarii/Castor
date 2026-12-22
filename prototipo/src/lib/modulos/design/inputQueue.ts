/** Coalesces input without moving it past clicks or editing keys. One frame per batch. */
const encoder = new TextEncoder();
export type BrowserInput = { kind: string; data: Record<string, unknown> };
export class BrowserInputQueue {
  private pending: BrowserInput[] = [];
  private running = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private closed = false;
  constructor(
    private send: (input: BrowserInput) => Promise<void>,
    private error: (error: unknown) => void,
    private activity: (active: boolean) => void = () => {},
    private delay = 45,
  ) {}
  push(kind: string, data: Record<string, unknown>) {
    if (this.closed) return;
    if (kind === "text") {
      const text = String(data.text ?? "");
      if (!text) return;
      const bytes = encoder.encode(text).length;
      if (bytes > 64000) {
        this.error(new Error("El texto pegado supera 64 KB."));
        return;
      }
      if (bytes > 4000) {
        let part = "";
        for (const character of text) {
          if (encoder.encode(part + character).length > 4000) {
            this.push("text", { text: part });
            part = "";
          }
          part += character;
        }
        if (part) this.push("text", { text: part });
        return;
      }
    }
    const last = this.pending.at(-1);
    if (
      kind === "text" &&
      last?.kind === kind &&
      encoder.encode(String(last.data.text) + String(data.text)).length <= 4000
    ) {
      last.data = { text: String(last.data.text) + String(data.text) };
    } else if (kind === "scroll" && last?.kind === kind) {
      last.data = {
        ...data,
        delta: Math.max(
          -2000,
          Math.min(2000, Number(last.data.delta) + Number(data.delta)),
        ),
      };
    } else {
      this.pending.push({ kind, data: { ...data } });
    }
    this.activity(true);
    if (kind !== "text" && kind !== "scroll") this.flush();
    else if (!this.timer)
      this.timer = setTimeout(() => this.flush(), kind === "scroll" ? Math.min(8, this.delay) : this.delay);
  }
  flush() {
    clearTimeout(this.timer);
    this.timer = undefined;
    if (!this.running && !this.closed) void this.drain();
  }
  private async drain() {
    this.running = true;
    try {
      while (!this.closed && this.pending.length) {
        const input = this.pending.shift()!;
        try {
          await this.send(input);
        } catch (error) {
          if (!this.closed) {
            this.pending = [];
            this.error(error);
          }
        }
      }
    } finally {
      this.running = false;
      if (!this.closed && !this.pending.length) this.activity(false);
    }
  }
  dispose() {
    this.closed = true;
    this.pending = [];
    clearTimeout(this.timer);
    this.activity(false);
  }
}
