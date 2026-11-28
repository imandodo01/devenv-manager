import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RequirementFinding = {
  ecosystem: string;
  sourceFile: string;
  field: string;
  rawValue: string | null;
  interpretation: string;
  status: "satisfied" | "missing" | "incompatible" | "unknown";
  reason: string | null;
};

type RequirementsSnapshot = {
  selectedFolder: string;
  inspectedAt: number;
  state: "empty" | "inspected";
  findings: RequirementFinding[];
  warnings: string[];
};

const statusLabel: Record<RequirementFinding["status"], string> = {
  satisfied: "Satisfied",
  missing: "Missing",
  incompatible: "Incompatible",
  unknown: "Unknown",
};

function RequirementsPage() {
  const [folder, setFolder] = useState("");
  const [snapshot, setSnapshot] = useState<RequirementsSnapshot | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  async function chooseFolder() {
    setError("");
    try {
      const selected = await invoke<string | null>("pick_project_folder");
      if (selected) {
        setFolder(selected);
        setSnapshot(null);
      }
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  async function inspect() {
    if (!folder) return;
    setBusy(true); setError("");
    try {
      const result = await invoke<RequirementsSnapshot>("inspect_project_requirements", { folderPath: folder });
      setSnapshot(result);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setBusy(false); }
  }

  return (
    <section className="space-y-6" data-testid="requirements-page">
      <div>
        <p className="text-xs font-semibold uppercase tracking-[0.16em] text-sky-300">Read-only project inspection</p>
        <h2 className="mt-2 text-2xl font-semibold tracking-tight text-slate-100">Project requirements</h2>
        <p className="mt-2 max-w-3xl text-sm leading-6 text-slate-400">
          Select one project folder. DEM reads only approved metadata files at its root. It does not execute scripts,
          resolve dependencies, access the network, recurse into folders, or modify project files.
        </p>
      </div>

      <div className="flex flex-col gap-3 rounded-xl border border-slate-800 bg-slate-900/60 p-5 sm:flex-row">
        <div className="min-w-0 flex-1">
          <p className="text-xs font-medium text-slate-400">Selected folder</p>
          <p className="mt-2 break-all font-mono text-xs text-slate-200">{folder || "No folder selected"}</p>
        </div>
        <button type="button" onClick={() => void chooseFolder()} disabled={busy}
          className="rounded-lg border border-slate-700 px-4 py-2.5 text-xs font-semibold text-slate-200 disabled:opacity-40">
          Choose folder
        </button>
        <button type="button" onClick={() => void inspect()} disabled={!folder || busy}
          className="rounded-lg bg-sky-500 px-4 py-2.5 text-xs font-semibold text-slate-950 disabled:opacity-40">
          {busy ? "Inspecting…" : "Inspect requirements"}
        </button>
      </div>

      {error && <p role="alert" className="rounded-lg border border-rose-400/30 bg-rose-400/5 p-4 text-sm text-rose-200">{error}</p>}
      {snapshot && <>
        <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500">
          <span>{snapshot.state === "empty" ? "Empty · no recognized metadata" : `${snapshot.findings.length} metadata findings`}</span>
          <span>Inspected {new Date(snapshot.inspectedAt * 1000).toLocaleString()}</span>
        </div>
        {snapshot.warnings.map((warning) => <p key={warning} className="rounded-lg border border-amber-400/20 bg-amber-400/5 p-3 text-xs text-amber-200">{warning}</p>)}
        <div className="space-y-3">
          {snapshot.findings.map((item, index) => <article key={`${item.sourceFile}-${item.field}-${index}`} className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
            <div className="flex flex-wrap items-start justify-between gap-2">
              <div>
                <h3 className="text-sm font-semibold text-slate-100">{item.ecosystem} · {item.field}</h3>
                <p className="mt-1 text-xs text-slate-500">{item.sourceFile}</p>
              </div>
              <span className="rounded-full border border-slate-700 px-2.5 py-1 text-[10px] font-semibold uppercase tracking-wide text-amber-200">{statusLabel[item.status]}</span>
            </div>
            <p className="mt-3 break-all font-mono text-xs text-sky-200">{item.rawValue ?? "No raw value"}</p>
            <p className="mt-2 text-xs leading-5 text-slate-300">{item.interpretation}</p>
            {item.reason && <p className="mt-1 text-xs leading-5 text-slate-500">{item.reason}</p>}
          </article>)}
        </div>
      </>}
      <p className="text-xs leading-5 text-slate-600">
        Parser limits: 1 MiB per file, 4 MiB total, 32 findings, UTF-8 only. Unsupported or unresolved metadata remains
        Unknown rather than being guessed. Folder history is not saved.
      </p>
    </section>
  );
}

export default RequirementsPage;
