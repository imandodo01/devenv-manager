import SummaryCard from "../components/SummaryCard";
import StatusBadge from "../components/StatusBadge";

const summaries = [
  {
    title: "Environment inventory",
    description: "Read-only local inventory of supported runtimes and development tools.",
    marker: "EN",
    status: "Available",
  },
  {
    title: "Runtime switching",
    description: "Preview Process scope and controlled current-user PATH updates with rollback.",
    marker: "RT",
    status: "Available",
  },
  {
    title: "Project requirements",
    description: "Inspect approved root metadata from one manually selected project folder.",
    marker: "RQ",
    status: "Available",
  },
];

function OverviewPage() {
  return (
    <div className="space-y-6" data-testid="overview-page">
      <section className="relative overflow-hidden rounded-2xl border border-slate-800 bg-linear-to-br from-slate-900 via-slate-900 to-slate-950 p-6 shadow-xl shadow-black/10 sm:p-8">
        <div aria-hidden="true" className="pointer-events-none absolute -right-16 -top-24 size-72 rounded-full border border-sky-400/10" />
        <div aria-hidden="true" className="pointer-events-none absolute -right-4 -top-12 size-48 rounded-full border border-sky-400/10" />
        <div className="relative max-w-2xl">
          <div className="mb-5 inline-flex items-center gap-2 rounded-full border border-sky-400/20 bg-sky-400/10 px-3 py-1.5 text-[10px] font-semibold uppercase tracking-[0.16em] text-sky-300">
            <span className="size-1.5 rounded-full bg-sky-300" />
            v1 capability workspace
          </div>
          <h2 className="text-2xl font-semibold leading-tight tracking-tight text-white sm:text-3xl">
            Understand and manage your local developer environment.
          </h2>
          <p className="mt-4 max-w-xl text-sm leading-7 text-slate-400">
            Inspect installed tools, select a runtime for a DEM-launched process, manage the current user's runtime PATH,
            and compare project metadata with local capabilities. Inspection is read-only; environment changes require
            preview and explicit confirmation.
          </p>
        </div>
      </section>

      <section aria-labelledby="workspace-summary-heading">
        <div className="mb-4 flex items-center justify-between gap-4">
          <div>
            <h2 id="workspace-summary-heading" className="text-sm font-semibold text-slate-200">v1 capabilities</h2>
            <p className="mt-1 text-xs text-slate-500">Capability availability, not a live inventory report.</p>
          </div>
          <StatusBadge tone="info">v1 scope</StatusBadge>
        </div>
        <div className="grid gap-3 xl:grid-cols-3">
          {summaries.map((item) => (
            <SummaryCard key={item.title} marker={item.marker} title={item.title} status={item.status} description={item.description} />
          ))}
        </div>
      </section>

      <section className="rounded-xl border border-slate-800 bg-slate-900/40 p-5 sm:p-6">
        <h2 className="text-sm font-semibold text-slate-200">v1 boundaries</h2>
        <ul className="mt-3 grid gap-2 text-xs leading-5 text-slate-400 sm:grid-cols-2">
          <li>• No Machine PATH changes or elevation.</li>
          <li>• No runtime installation, updates, or automatic switching.</li>
          <li>• No repository catalog, disk-wide discovery, or Worklist.</li>
          <li>• No project scripts, package managers, network, or dependency resolution.</li>
          <li>• Project folder selection is temporary and not registered.</li>
          <li>• Existing processes retain their inherited environment.</li>
        </ul>
      </section>
    </div>
  );
}

export default OverviewPage;
