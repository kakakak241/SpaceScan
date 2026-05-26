import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { formatBytes, formatDuration, formatRate } from "./lib/format";
import type {
  DriveInfo,
  DuplicateGroup,
  DuplicateProgress,
  Recommendation,
  ScanNode,
  ScanProgress,
  ScanResult,
  ScanSummary,
} from "./types";

type TabId = "tree" | "map" | "types" | "top" | "duplicates";
type ThemeMode = "light" | "dark" | "system";

function tierClass(tier: string) {
  return `tier-badge tier-${tier}`;
}

function flattenTree(node: ScanNode, depth = 0): { node: ScanNode; depth: number }[] {
  const rows: { node: ScanNode; depth: number }[] = [{ node, depth }];
  for (const child of node.children) {
    if (child.is_dir) rows.push(...flattenTree(child, depth + 1));
  }
  return rows;
}

function Treemap({
  node,
  onSelect,
  selectedPath,
}: {
  node: ScanNode;
  onSelect: (n: ScanNode) => void;
  selectedPath?: string;
}) {
  type Rect = { x: number; y: number; w: number; h: number; n: ScanNode };
  const layout = useMemo(() => {
    const rects: Rect[] = [];
    const pad = 1;
    function squarify(items: ScanNode[], x: number, y: number, w: number, h: number) {
      if (items.length === 0) return;
      if (items.length === 1) {
        rects.push({ x, y, w, h, n: items[0] });
        return;
      }
      const total = items.reduce((s, i) => s + Math.max(i.size, 1), 0);
      const half = Math.ceil(items.length / 2);
      const left = items.slice(0, half);
      const right = items.slice(half);
      const leftSize = left.reduce((s, i) => s + Math.max(i.size, 1), 0);
      const ratio = leftSize / total;
      if (w > h) {
        const lw = w * ratio;
        squarify(left, x, y, lw - pad, h);
        squarify(right, x + lw, y, w - lw, h);
      } else {
        const lh = h * ratio;
        squarify(left, x, y, w, lh - pad);
        squarify(right, x, y + lh, w, h - lh);
      }
    }
    squarify(node.children.filter((c) => c.size > 0), 0, 0, 100, 100);
    return rects;
  }, [node]);

  const colors = ["#4f7cff", "#35b56a", "#ffb020", "#e15c5c", "#9b59d0", "#2ec4c6", "#ff7f50"];

  return (
    <svg viewBox="0 0 100 100" className="treemap-wrap" role="img" aria-label="Treemap">
      {layout.map((r, i) => (
        <rect
          key={r.n.id}
          x={r.x}
          y={r.y}
          width={r.w}
          height={r.h}
          fill={colors[i % colors.length]}
          stroke={selectedPath === r.n.path ? "#fff" : "rgba(255,255,255,0.25)"}
          strokeWidth={selectedPath === r.n.path ? 0.6 : 0.2}
          onClick={() => onSelect(r.n)}
        >
          <title>{`${r.n.name} — ${formatBytes(r.n.size)}`}</title>
        </rect>
      ))}
    </svg>
  );
}

export default function App() {
  const { t, i18n } = useTranslation();
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [selectedDrive, setSelectedDrive] = useState("C:");
  const [customPath, setCustomPath] = useState("");
  const [useMft, setUseMft] = useState(true);
  const [includeHidden, setIncludeHidden] = useState(false);
  const [proMode, setProMode] = useState(false);
  const [theme, setTheme] = useState<ThemeMode>(
    () => (localStorage.getItem("spacescan.theme") as ThemeMode) || "system",
  );
  const [tab, setTab] = useState<TabId>("tree");
  const [scanning, setScanning] = useState(false);
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [summary, setSummary] = useState<ScanSummary | null>(null);
  const [selected, setSelected] = useState<ScanNode | null>(null);
  const [recommendation, setRecommendation] = useState<Recommendation | null>(null);
  const [search, setSearch] = useState("");
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [duplicateGroups, setDuplicateGroups] = useState<DuplicateGroup[]>([]);
  const [dupProgress, setDupProgress] = useState<DuplicateProgress | null>(null);
  const [minDupMb, setMinDupMb] = useState(1);
  const [error, setError] = useState<string | null>(null);

  const resolvedTheme =
    theme === "system"
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
        ? "dark"
        : "light"
      : theme;

  useEffect(() => {
    document.documentElement.dataset.theme = resolvedTheme;
    localStorage.setItem("spacescan.theme", theme);
  }, [theme, resolvedTheme]);

  useEffect(() => {
    invoke<DriveInfo[]>("list_drives").then(setDrives).catch(console.error);
  }, []);

  useEffect(() => {
    const unsubs = [
      listen<ScanProgress>("scan-progress", (e) => {
        setProgress(e.payload);
        setScanning(true);
      }),
      listen<ScanResult>("scan-complete", async (e) => {
        setScan(e.payload);
        setScanning(false);
        setProgress(null);
        setSelected(e.payload.tree);
        const s = await invoke<ScanSummary>("get_summary");
        setSummary(s);
        const rec = await invoke<Recommendation>("get_recommendation", {
          path: e.payload.tree.path,
          isDir: true,
          advancedMode: proMode,
        });
        setRecommendation(rec);
      }),
      listen<string>("scan-error", (e) => {
        setError(e.payload);
        setScanning(false);
      }),
      listen<DuplicateProgress>("duplicate-progress", (e) => setDupProgress(e.payload)),
      listen("duplicate-complete", async () => {
        const groups = await invoke<DuplicateGroup[]>("get_duplicate_groups");
        setDuplicateGroups(groups);
        setDupProgress(null);
      }),
    ];
    return () => {
      unsubs.forEach((p) => p.then((u) => u()));
    };
  }, [proMode]);

  const scanTarget = customPath.trim() || `${selectedDrive}\\`;

  const startScan = useCallback(async () => {
    setError(null);
    setScanning(true);
    setDuplicateGroups([]);
    await invoke("start_scan", {
      options: {
        root: scanTarget,
        use_mft: useMft,
        include_hidden: includeHidden && proMode,
      },
    });
  }, [scanTarget, useMft, includeHidden, proMode]);

  const cancelScan = () => invoke("cancel_scan");

  const selectNode = async (node: ScanNode) => {
    setSelected(node);
    const rec = await invoke<Recommendation>("get_recommendation", {
      path: node.path,
      isDir: node.is_dir,
      advancedMode: proMode,
    });
    setRecommendation(rec);
  };

  const treeRows = useMemo(() => {
    if (!scan) return [];
    const rows = flattenTree(scan.tree);
    if (!search.trim()) return rows;
    const q = search.toLowerCase();
    return rows.filter((r) => r.node.path.toLowerCase().includes(q));
  }, [scan, search]);

  const deleteSelected = async () => {
    if (!selected) return;
    await invoke("delete_paths", {
      request: {
        paths: [selected.path],
        advanced_override: proMode,
        permanent: false,
      },
    });
    setDeleteOpen(false);
  };

  const changeLang = (lng: string) => {
    i18n.changeLanguage(lng);
    localStorage.setItem("spacescan.lang", lng);
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand">
          <strong>{t("app.title")}</strong>
          <span>{t("app.tagline")}</span>
        </div>
        <div className="toolbar">
          <button className="btn btn-primary" onClick={startScan} disabled={scanning}>
            {customPath ? t("scan.scanPath") : t("scan.scanDrive", { drive: selectedDrive })}
          </button>
          {scanning && (
            <button className="btn btn-danger" onClick={cancelScan}>
              {t("scan.cancel")}
            </button>
          )}
          <button className="pill" onClick={() => setProMode((v) => !v)}>
            {proMode ? t("mode.pro") : t("mode.simple")}
          </button>
          <select className="pill" value={i18n.language} onChange={(e) => changeLang(e.target.value)}>
            <option value="en">English</option>
            <option value="ru">Русский</option>
          </select>
          <select className="pill" value={theme} onChange={(e) => setTheme(e.target.value as ThemeMode)}>
            <option value="system">{t("theme.system")}</option>
            <option value="light">{t("theme.light")}</option>
            <option value="dark">{t("theme.dark")}</option>
          </select>
        </div>
      </header>

      <div className="layout">
        <aside className="panel">
          <div className="panel-header">{t("scan.selectDrive")}</div>
          <div className="panel-body">
            <div className="drive-list">
              {drives.map((d) => (
                <button
                  key={d.letter}
                  className={`drive-card ${selectedDrive === d.letter ? "active" : ""}`}
                  onClick={() => {
                    setSelectedDrive(d.letter);
                    setCustomPath("");
                  }}
                >
                  <strong>
                    {d.letter} {d.label}
                  </strong>
                  <div style={{ color: "var(--muted)", fontSize: "0.85rem" }}>
                    {formatBytes(d.free_bytes)} free / {formatBytes(d.total_bytes)} · {d.filesystem}
                  </div>
                </button>
              ))}
            </div>
            <div style={{ marginTop: 12, display: "flex", flexDirection: "column", gap: 8 }}>
              <button
                className="btn"
                onClick={async () => {
                  const p = await invoke<string | null>("pick_folder");
                  if (p) setCustomPath(p);
                }}
              >
                {t("scan.selectFolder")}
              </button>
              {customPath && (
                <div style={{ fontSize: "0.82rem", wordBreak: "break-all" }}>{customPath}</div>
              )}
              <label style={{ display: "flex", gap: 8, alignItems: "center" }}>
                <input type="checkbox" checked={useMft} onChange={(e) => setUseMft(e.target.checked)} />
                {t("scan.useMft")}
              </label>
              <div style={{ fontSize: "0.78rem", color: "var(--muted)" }}>{t("scan.mftHint")}</div>
              {proMode && (
                <label style={{ display: "flex", gap: 8, alignItems: "center" }}>
                  <input
                    type="checkbox"
                    checked={includeHidden}
                    onChange={(e) => setIncludeHidden(e.target.checked)}
                  />
                  {t("scan.includeHidden")}
                </label>
              )}
            </div>
            {scanning && progress && (
              <div className="progress-box">
                <div>{t("scan.progress")}</div>
                <div className="progress-bar">
                  <span style={{ width: "66%" }} />
                </div>
                <div style={{ wordBreak: "break-all" }}>{progress.current_path}</div>
                <div className="stat-grid" style={{ marginTop: 8 }}>
                  <div className="stat">
                    <label>{t("scan.files")}</label>
                    {progress.files_seen}
                  </div>
                  <div className="stat">
                    <label>{t("scan.speed")}</label>
                    {formatRate(progress.bytes_per_sec)}
                  </div>
                  <div className="stat">
                    <label>{t("scan.data")}</label>
                    {formatBytes(progress.bytes_seen)}
                  </div>
                  <div className="stat">
                    <label>{t("scan.errors")}</label>
                    {progress.errors}
                  </div>
                </div>
              </div>
            )}
            {error && <div style={{ color: "var(--danger)", marginTop: 8 }}>{error}</div>}
          </div>
        </aside>

        <main className="panel">
          <div className="tabs">
            {(["tree", "map", "types", "top", "duplicates"] as TabId[]).map((id) => (
              <button key={id} className={`tab ${tab === id ? "active" : ""}`} onClick={() => setTab(id)}>
                {t(`nav.${id}`)}
              </button>
            ))}
          </div>
          <div className="panel-body">
            {!scan && !scanning && <div className="empty">{t("scan.empty")}</div>}
            {scan && tab === "tree" && (
              <>
                <input
                  className="pill"
                  style={{ width: "100%", marginBottom: 10 }}
                  placeholder="Search…"
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                />
                {treeRows.map(({ node, depth }) => (
                  <div
                    key={node.id}
                    className={`tree-row ${selected?.path === node.path ? "selected" : ""}`}
                    style={{ paddingLeft: 8 + depth * 14 }}
                    onClick={() => selectNode(node)}
                  >
                    <span>{node.is_dir ? "📁" : "📄"}</span>
                    <span>{node.name}</span>
                    <span className="tree-size">{formatBytes(node.size)}</span>
                  </div>
                ))}
              </>
            )}
            {scan && tab === "map" && (
              <Treemap node={scan.tree} onSelect={selectNode} selectedPath={selected?.path} />
            )}
            {scan && tab === "types" && summary && (
              <table style={{ width: "100%", borderCollapse: "collapse" }}>
                <thead>
                  <tr>
                    <th align="left">Ext</th>
                    <th align="right">Files</th>
                    <th align="right">Size</th>
                  </tr>
                </thead>
                <tbody>
                  {summary.extensions.map((e) => (
                    <tr key={e.extension}>
                      <td>{e.extension}</td>
                      <td align="right">{e.file_count}</td>
                      <td align="right">{formatBytes(e.total_size)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
            {scan && tab === "top" && summary && (
              <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 16 }}>
                <div>
                  <h4>Folders</h4>
                  {summary.top_folders.slice(0, 20).map((f) => (
                    <div key={f.path} className="tree-row" onClick={() => selectNode({ ...f, id: f.path, is_dir: true, allocated: f.size, file_count: 0, folder_count: 0, children: [] } as ScanNode)}>
                      <span>{f.name}</span>
                      <span className="tree-size">{formatBytes(f.size)}</span>
                    </div>
                  ))}
                </div>
                <div>
                  <h4>Files</h4>
                  {summary.top_files.slice(0, 20).map((f) => (
                    <div key={f.path} className="tree-row" onClick={() => selectNode({ ...f, id: f.path, is_dir: false, allocated: f.size, file_count: 1, folder_count: 0, children: [] } as ScanNode)}>
                      <span>{f.name}</span>
                      <span className="tree-size">{formatBytes(f.size)}</span>
                    </div>
                  ))}
                </div>
              </div>
            )}
            {tab === "duplicates" && (
              <>
                {!scan && <div className="empty">{t("duplicates.empty")}</div>}
                {scan && (
                  <>
                    <div style={{ display: "flex", gap: 8, marginBottom: 12 }}>
                      <input
                        type="number"
                        className="pill"
                        min={1}
                        value={minDupMb}
                        onChange={(e) => setMinDupMb(Number(e.target.value))}
                      />
                      <button
                        className="btn btn-primary"
                        onClick={() => invoke("start_duplicate_scan", { minSizeMb: minDupMb })}
                      >
                        {t("duplicates.start")}
                      </button>
                    </div>
                    {dupProgress && !dupProgress.done && (
                      <div className="progress-box">
                        {t("duplicates.scanning")} {dupProgress.scanned}/{dupProgress.total}
                      </div>
                    )}
                    {duplicateGroups.map((g) => (
                      <div key={g.id} style={{ marginBottom: 12, padding: 10, background: "var(--surface-2)", borderRadius: 10 }}>
                        <strong>{formatBytes(g.size)}</strong> · {t("duplicates.reclaimable")}: {formatBytes(g.reclaimable_bytes)}
                        <ul>
                          {g.files.map((f) => (
                            <li key={f.path}>{f.path}</li>
                          ))}
                        </ul>
                      </div>
                    ))}
                  </>
                )}
              </>
            )}
          </div>
        </main>

        <aside className="panel">
          <div className="panel-header">{t("inspector.title")}</div>
          <div className="panel-body">
            {!selected && <div className="empty">{t("inspector.nothingSelected")}</div>}
            {selected && (
              <>
                <div style={{ wordBreak: "break-all", marginBottom: 10 }}>{selected.path}</div>
                <div className="stat-grid">
                  <div className="stat">
                    <label>{t("inspector.size")}</label>
                    {formatBytes(selected.size)}
                  </div>
                  <div className="stat">
                    <label>{t("inspector.files")}</label>
                    {selected.file_count}
                  </div>
                </div>
                {recommendation && (
                  <div style={{ marginTop: 14 }}>
                    <div className={tierClass(recommendation.tier)}>{t(`tier.${recommendation.tier}`)}</div>
                    <h4 style={{ margin: "10px 0 4px" }}>{t(recommendation.title_key)}</h4>
                    <p style={{ color: "var(--muted)" }}>{t(recommendation.body_key)}</p>
                    <p>
                      <strong>{t("inspector.action")}:</strong> {t(recommendation.action_key)}
                    </p>
                  </div>
                )}
                <div style={{ display: "flex", flexDirection: "column", gap: 8, marginTop: 14 }}>
                  <button className="btn" onClick={() => invoke("reveal_in_explorer", { path: selected.path })}>
                    {t("inspector.openExplorer")}
                  </button>
                  <button className="btn" onClick={() => navigator.clipboard.writeText(selected.path)}>
                    {t("inspector.copyPath")}
                  </button>
                  {proMode && (
                    <button className="btn" onClick={() => invoke("open_terminal_here", { path: selected.path })}>
                      {t("inspector.openTerminal")}
                    </button>
                  )}
                  {recommendation?.can_delete && (
                    <button className="btn btn-danger" onClick={() => setDeleteOpen(true)}>
                      {t("inspector.delete")}
                    </button>
                  )}
                  {proMode && (
                    <>
                      <button
                        className="btn"
                        onClick={async () => {
                          const dest = await invoke<string | null>("pick_save_file", {
                            defaultName: "spacescan-report.json",
                          });
                          if (dest) await invoke("export_report", { format: "json", dest });
                        }}
                      >
                        {t("export.json")}
                      </button>
                      <button
                        className="btn"
                        onClick={async () => {
                          const dest = await invoke<string | null>("pick_save_file", {
                            defaultName: "spacescan-report.csv",
                          });
                          if (dest) await invoke("export_report", { format: "csv", dest });
                        }}
                      >
                        {t("export.csv")}
                      </button>
                    </>
                  )}
                </div>
              </>
            )}
          </div>
          <div className="disclaimer">{t("inspector.disclaimer")}</div>
        </aside>
      </div>

      <div className="footer-note">{t("privacy.local")}</div>

      {deleteOpen && selected && (
        <div className="modal-backdrop" role="dialog" aria-modal="true">
          <div className="modal">
            <h3>{t("delete.title")}</h3>
            <p>{t("delete.message")}</p>
            <ul>
              <li>{selected.path}</li>
            </ul>
            <p style={{ fontSize: "0.85rem", color: "var(--muted)" }}>{t("delete.restoreHint")}</p>
            <div style={{ display: "flex", gap: 8, justifyContent: "flex-end", marginTop: 12 }}>
              <button className="btn" onClick={() => setDeleteOpen(false)}>
                {t("delete.cancel")}
              </button>
              <button className="btn btn-danger" onClick={deleteSelected}>
                {t("delete.confirm")}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
