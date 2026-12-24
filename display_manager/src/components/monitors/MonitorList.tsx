import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { generateConfiguration, listMonitors, type Monitor } from "../../services/monitor_service";

export function MonitorList() {
  const [monitors, setMonitors] = useState<Monitor[]>([]);
  const [mode, setMode] = useState<"extend" | "mirror">("extend");
  const [source, setSource] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [loading, setLoading] = useState(true);
  const extendRef = useRef<HTMLButtonElement>(null);
  const monitorRefs = useRef<Array<HTMLButtonElement | null>>([]);

  useEffect(() => {
    listMonitors().then(items => {
      const connected = items.filter(m => m.connected);
      setMonitors(connected);
      setSource(connected[0]?.id ?? "");
    }).catch(e => setError(String(e))).finally(() => setLoading(false));
  }, []);

  useEffect(() => { if (!loading) extendRef.current?.focus(); }, [loading]);

  const generate = useCallback(async () => {
    setBusy(true); setError(""); setNotice("");
    try {
      const result = await generateConfiguration(mode, source);
      setNotice(`Arquivo gerado e Hyprland recarregado: ${result}`);
    } catch (cause) {
      setError(String(cause));
    } finally { setBusy(false); }
  }, [mode, source]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target;
      if (target instanceof HTMLElement && (target.isContentEditable || target.matches("input, textarea, select"))) return;
      const key = event.key.toLowerCase();
      if (key === "escape") { event.preventDefault(); void getCurrentWindow().close(); return; }
      if (key === "arrowleft" || key === "arrowright") {
        event.preventDefault();
        setMode(current => monitors.length < 2 ? "extend" : current === "extend" ? "mirror" : "extend");
        return;
      }
      if (["arrowup", "arrowdown", "j", "k"].includes(key)) {
        if (!monitors.length) return;
        event.preventDefault();
        const current = monitorRefs.current.findIndex(node => node === document.activeElement);
        const direction = key === "arrowup" || key === "k" ? -1 : 1;
        const next = current < 0 ? (direction > 0 ? 0 : monitors.length - 1) : (current + direction + monitors.length) % monitors.length;
        monitorRefs.current[next]?.focus();
        return;
      }
      if (key === "enter" || key === " ") { event.preventDefault(); void generate(); }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [generate, monitors.length]);

  if (loading) return <p className="status">Detectando monitores…</p>;
  if (error && monitors.length === 0) return <p className="error" role="alert">Falha ao detectar monitores: {error}</p>;
  return <>
    <section className="layout-panel" aria-label="Modo de exibição">
      <div><span className="eyebrow">MODO SELECIONADO</span><h2>Configuração de telas</h2></div>
      <div className="layout-options">
        <button ref={extendRef} className={`layout-choice ${mode === "extend" ? "selected" : ""}`} aria-pressed={mode === "extend"} onClick={() => setMode("extend")}>▥ Estender</button>
        <button disabled={monitors.length < 2} className={`layout-choice ${mode === "mirror" ? "selected" : ""}`} aria-pressed={mode === "mirror"} onClick={() => setMode("mirror")}>▣ Espelhar</button>
      </div>
    </section>
    {mode === "mirror" && <p className="source-hint">↑/↓ ou J/K seleciona a origem · origem: {source || "nenhuma"}</p>}
    <section className="monitor-list" aria-label="Monitores disponíveis">
      {monitors.map((monitor, index) => <button ref={node => { monitorRefs.current[index] = node; }} className={`monitor-card monitor-select ${source === monitor.id ? "source" : ""}`} aria-pressed={source === monitor.id} key={monitor.id} onClick={() => setSource(monitor.id)}>
        <span className="monitor-mark">▰</span><span><strong>{monitor.id}</strong><small>{monitor.resolution ?? "Resolução indisponível"}{monitor.refreshRate ? ` · ${monitor.refreshRate.toFixed(2)} Hz` : ""}</small></span><span className="monitor-state">{source === monitor.id ? "ORIGEM" : "CONECTADO"}</span>
      </button>)}
    </section>
    {error && <p className="error" role="alert">{error}</p>}{notice && <p className="success" role="status">✓ {notice}</p>}
    <footer className="footer"><span className="key-hints">←/→ modo · Enter gerar · Esc fechar</span><button className="confirm-button" disabled={busy || !monitors.length} onClick={() => void generate()}>{busy ? "Gerando…" : "Gerar configuração →"}</button></footer>
  </>;
}
