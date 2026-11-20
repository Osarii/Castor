import { randomUUID } from "node:crypto";
import {
  mkdirSync,
  readFileSync,
  writeFileSync,
  renameSync,
  unlinkSync,
  openSync,
  fsyncSync,
  closeSync,
} from "node:fs";
import { dirname, resolve } from "node:path";

// One server process per file. Synchronous read/modify/rename operations cannot
// interleave within that process, even when several HTTP requests arrive together.
export class ReportStore {
  constructor(file) {
    this.file = resolve(file);
    mkdirSync(dirname(this.file), { recursive: true, mode: 0o700 });
    try {
      readFileSync(this.file);
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
      writeFileSync(this.file, '{"version":1,"reports":[]}\n', {
        flag: "wx",
        mode: 0o600,
      });
    }
    this.read();
  }

  read() {
    const data = JSON.parse(readFileSync(this.file, "utf8"));
    const fields = [
      "id",
      "kind",
      "title",
      "description",
      "steps",
      "expected",
      "version",
      "platform",
      "name",
      "email",
      "status",
      "priority",
      "notes",
      "created_at",
      "updated_at",
    ];
    if (
      data?.version !== 1 ||
      !Array.isArray(data.reports) ||
      data.reports.some(
        (row) => !row || fields.some((field) => typeof row[field] !== "string"),
      ) ||
      new Set(data.reports.map((row) => row.id)).size !== data.reports.length
    ) {
      throw new Error(
        "El archivo de reportes no tiene un formato válido. No se sobrescribirá.",
      );
    }
    return data.reports;
  }

  write(reports) {
    const temporary = `${this.file}.${randomUUID()}.tmp`;
    let fd;
    try {
      fd = openSync(temporary, "wx", 0o600);
      writeFileSync(fd, JSON.stringify({ version: 1, reports }) + "\n");
      fsyncSync(fd);
      closeSync(fd);
      fd = undefined;
      // Same-directory rename exposes either the complete old or new document.
      renameSync(temporary, this.file);
    } finally {
      if (fd !== undefined) closeSync(fd);
      try {
        unlinkSync(temporary);
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
      }
    }
  }

  create(report) {
    const reports = this.read();
    reports.push(report);
    this.write(reports);
  }

  list(page) {
    const reports = this.read().sort(
      (a, b) =>
        b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id),
    );
    return {
      items: reports.slice((page - 1) * 50, page * 50),
      page,
      total: reports.length,
    };
  }

  update(id, changes) {
    const reports = this.read();
    const report = reports.find((row) => row.id === id);
    if (!report) return null;
    Object.assign(report, changes);
    this.write(reports);
    return report;
  }
}
