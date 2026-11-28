import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { EnvironmentInventorySnapshot, EnvironmentInstallation, EnvironmentToolId } from "../lib/environment";

type RuntimeTarget = {
  tool: string;
  version: string;
  executablePath: string;
};

type RuntimePreview = {
  scope: string;
  target: RuntimeTarget;
  currentPath: string;
  proposedPath: string;
  addedEntries: string[];
  removedEntries: string[];
  persistence: string;
  note: string;
};

const runtimeTools: EnvironmentToolId[] = ["node", "php", "java", "rustc", "cargo"];

function RuntimePage() {
  const [inventory, setInventory] = useState<EnvironmentInventorySnapshot | null>(null);
  const [selected, setSelected] = useState("");
  const [scope, setScope] = useState<"process" | "user">("process");
  const [preview, setPreview] = useState<RuntimePreview | null>(null);
  const [probe, setProbe] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    invoke<EnvironmentInventorySnapshot>("get_environment_inventory")
      .then(setInventory)
      .catch((cause: unknown) => setError(cause instanceof Error ? cause.message : String(cause)));
  }, []);

  const targets = useMemo(() => {
    if (!inventory) return [];
    return inventory.tools
      .filter((tool) => runtimeTools.includes(tool.tool) && tool.installations.length > 0)
      .flatMap((tool) => tool.installations.map((installation: EnvironmentInstallation) => ({
        tool: tool.tool,
        version: installation.version ?? "Version unavailable",
        executablePath: installation.executablePath,
      })));
  }, [inventory]);

  const target = targets.find((item) => item.executablePath === selected) ?? null;

  async function createPreview() {
    if (!target) return;
    setBusy(true); setError(""); setProbe("");
    try {
      const result = await invoke<RuntimePreview>("preview_runtime_switch", {
        target: { ...target, executablePath: target.executablePath },
        scope,
      });
      setPreview(result);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setBusy(false); }
  }

  async function runProbe() {
    if (!target) return;
    setBusy(true); setError("");
    try {
      const result = await invoke<string>("launch_runtime_probe", { target: { ...target, executablePath: target.executablePath } });
      setProbe(result);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setBusy(false); }
  }

  async function applyUserScope() {
    if (!target || !preview || scope !== "user") return;
    const accepted = window.confirm(
      `Update your Windows User PATH for ${target.tool} ${target.version}? This affects future processes only. Existing terminals and applications keep their current environment.`,
    );
    if (!accepted) return;
    setBusy(true); setError("");
    try {
      const result = await invoke<RuntimePreview>("apply_user_runtime_switch", {
        target: { ...target, executablePath: target.executablePath },
        confirmed: true,
      });
      setPreview(result);
      setProbe("User PATH was written and read back successfully.");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setBusy(false); }
  }

  async function rollback() {
    if (!window.confirm("Restore the previous User PATH value? DEM will stop if it detects an external change.")) return;
    setBusy(true); setError("");
    try {
      await invoke("rollback_user_runtime_switch", { confirmed: true });
      setProbe("Previous User PATH restored and verified.");
      setPreview(null);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setBusy(false); }
  }

  return (
    <section className="space-y-6" data-testid="runtime-page">
      <div>
        <p className="text-xs font-semibold uppercase tracking-[0.16em] text-sky-300">Controlled environment change</p>
        <h2 className="mt-2 text-2xl font-semibold tracking-tight text-slate-100">Runtime switching</h2>
        <p className="mt-2 max-w-3xl text-sm leading-6 text-slate-400">
          Choose an installation already detected by DEM. Preview changes before applying. Machine-wide changes,
          elevation, installation, and automatic switching are not supported.
        </p>
      </div>

      <div className="grid gap-4 rounded-xl border border-slate-800 bg-slate-900/60 p-5 md:grid-cols-2">
        <label className="space-y-2 text-xs font-medium text-slate-300">
          Runtime installation
          <select value={selected} onChange={(event) => { setSelected(event.target.value); setPreview(null); }}
            className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-3 text-sm text-slate-100">
            <option value="">Select detected runtime</option>
            {targets.map((item) => <option key={item.executablePath} value={item.executablePath}>
              {item.tool} · {item.version} · {item.executablePath}
            </option>)}
          </select>
        </label>
        <label className="space-y-2 text-xs font-medium text-slate-300">
          Scope
          <select value={scope} onChange={(event) => { setScope(event.target.value as "process" | "user"); setPreview(null); }}
            className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-3 text-sm text-slate-100">
            <option value="process">Process · DEM-launched probe only</option>
            <option value="user">User · persistent Windows User PATH</option>
          </select>
        </label>
      </div>

      <div className="flex flex-wrap gap-3">
        <button type="button" disabled={!target || busy} onClick={() => void createPreview()}
          className="rounded-lg bg-sky-500 px-4 py-2.5 text-xs font-semibold text-slate-950 disabled:opacity-40">
          {busy ? "Working…" : "Preview change"}
        </button>
        {scope === "process" && preview && <button type="button" disabled={busy} onClick={() => void runProbe()}
          className="rounded-lg border border-slate-700 px-4 py-2.5 text-xs font-semibold text-slate-200 disabled:opacity-40">
          Run selected runtime probe
        </button>}
        {scope === "user" && preview && <button type="button" disabled={busy} onClick={() => void applyUserScope()}
          className="rounded-lg bg-amber-400 px-4 py-2.5 text-xs font-semibold text-slate-950 disabled:opacity-40">
          Confirm and update User PATH
        </button>}
        <button type="button" disabled={busy} onClick={() => void rollback()}
          className="rounded-lg border border-rose-400/40 px-4 py-2.5 text-xs font-semibold text-rose-200 disabled:opacity-40">
          Roll back last User change
        </button>
      </div>

      {error && <p role="alert" className="rounded-lg border border-rose-400/30 bg-rose-400/5 p-4 text-sm text-rose-200">{error}</p>}
      {preview && <div className="space-y-3 rounded-xl border border-slate-800 bg-slate-900/60 p-5">
        <h3 className="text-sm font-semibold text-slate-100">Change preview</h3>
        <p className="text-xs text-slate-400">{preview.persistence}. {preview.note}</p>
        <p className="break-all font-mono text-xs text-slate-300">Executable: {preview.target.executablePath}</p>
        <p className="break-all font-mono text-xs text-slate-400">Current PATH: {preview.currentPath || "(empty)"}</p>
        <p className="break-all font-mono text-xs text-sky-200">Proposed PATH: {preview.proposedPath || "(empty)"}</p>
        <div className="grid gap-3 text-xs md:grid-cols-2">
          <div><p className="mb-1 font-semibold text-emerald-300">Add</p>{preview.addedEntries.length ? preview.addedEntries.join("\n") : "No new entry"}</div>
          <div><p className="mb-1 font-semibold text-amber-300">Remove (DEM-owned only)</p>{preview.removedEntries.length ? preview.removedEntries.join("\n") : "No managed entry removed"}</div>
        </div>
      </div>}
      {probe && <pre className="whitespace-pre-wrap rounded-xl border border-slate-800 bg-slate-950 p-4 text-xs text-slate-300">{probe}</pre>}
      <p className="text-xs leading-5 text-slate-600">
        Process scope does not rewrite the parent terminal environment. User scope applies only to future processes;
        already-running applications retain inherited values. Rollback requires a fresh confirmation and refuses to
        overwrite User PATH if it no longer exactly matches the value DEM wrote.
      </p>
    </section>
  );
}

export default RuntimePage;
