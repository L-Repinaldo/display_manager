
import { useCallback, useEffect, useState } from "react";

import { getConfiguration, listMonitors } from "../../services/monitor_service";
import type { Monitor } from "../../types/monitor";
import { MonitorCard } from "./MonitorCard";
import { applyConfiguration } from "../../services/monitor_service";
import type { DisplayConfiguration, MonitorConfiguration } from "../../types/configuration";

export function MonitorList() {
  const [monitors, setMonitors] = useState<Monitor[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [layout, setLayout] = useState<"extend" | "mirror">("extend");
  const [drafts, setDrafts] = useState<Record<string, MonitorConfiguration>>({});
  const [applying, setApplying] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);

  const loadMonitors = useCallback(async () => {
      setLoading(true); setError(null);
      try {
        const result = await listMonitors();
        const current = await getConfiguration();
        setMonitors(result);
        setDrafts(Object.fromEntries(current.monitors.map((monitor) => [monitor.monitorId, monitor])));
      } catch (error) {
        setError(String(error));
      } finally {
        setLoading(false);
      }
    }, []);

  useEffect(() => { void loadMonitors(); }, [loadMonitors]);

  if (loading) {
    return <p className="status">Lendo monitores do Hyprland…</p>;
  }

  if (error) {
    return <div className="status-block"><p className="error">Falha ao carregar monitores: {error}</p><button onClick={() => void loadMonitors()}>Tentar novamente</button></div>;
  }

  if (monitors.length === 0) {
    return <p className="status">Nenhum monitor conectado foi encontrado.</p>;
  }

  const updateDraft = (id: string, changes: Partial<MonitorConfiguration>) => setDrafts((current) => ({ ...current, [id]: { ...current[id], ...changes } }));
  const apply = async () => {
    setApplying(true); setError(null); setNotice(null);
    const enabled = monitors.map((m) => drafts[m.id]).filter((m) => m?.enabled);
    const primary = enabled[0]?.monitorId;
    if (!primary) { setError("Ative pelo menos um monitor."); setApplying(false); return; }
    const configs = monitors.map((m) => {
      const c = drafts[m.id];
      if (!c.enabled) return c;
      if (layout === "mirror" && c.monitorId !== primary) return { ...c, mirrorOf: primary };
      return { ...c, mirrorOf: null };
    });
    const configuration: DisplayConfiguration = { monitors: configs, primaryMonitorId: primary };
    try { await applyConfiguration(configuration); setNotice("Configuração aplicada à sessão do Hyprland."); await loadMonitors(); }
    catch (cause) { setError(`Não foi possível aplicar: ${String(cause)}`); }
    finally { setApplying(false); }
  };

  return (
    <><section className="layout-panel"><div><span className="eyebrow">LAYOUT</span><h2>Como usar suas telas</h2></div><div className="layout-options"><button className={layout === "extend" ? "layout-choice selected" : "layout-choice"} onClick={() => setLayout("extend")}>▥ Estender</button><button className={layout === "mirror" ? "layout-choice selected" : "layout-choice"} onClick={() => setLayout("mirror")}>▣ Espelhar</button></div></section>
    <section className="monitor-list">{monitors.map((monitor, index) => {
      const draft = drafts[monitor.id]; if (!draft) return <MonitorCard key={monitor.id} monitor={monitor} />;
      const modeOptions = monitor.availableResolutions.length ? monitor.availableResolutions : monitor.resolution ? [monitor.resolution] : [];
      return <article className="monitor-card" key={monitor.id}><header><h2>{monitor.name ?? monitor.id}</h2><label className="toggle-label"><input type="checkbox" checked={draft.enabled} onChange={(e) => { const enabled = e.target.checked; const preferred = modeOptions[0] ?? monitor.resolution; updateDraft(monitor.id, { enabled, ...(enabled && draft.width === null && preferred ? { width: preferred.width, height: preferred.height, refreshRate: draft.refreshRate ?? 60, scale: draft.scale ?? 1 } : {}) }); }}/> {draft.enabled ? "Ativo" : "Desativado"}</label></header><p className="monitor-id">{monitor.id}{index === 0 ? " · Principal" : ""}</p>
      <div className="settings-grid"><label>Resolução<select disabled={!draft.enabled} value={`${draft.width}x${draft.height}`} onChange={(e) => { const [width,height] = e.target.value.split("x").map(Number); updateDraft(monitor.id,{width,height}); }}>{modeOptions.map((mode) => <option key={`${mode.width}x${mode.height}`} value={`${mode.width}x${mode.height}`}>{mode.width} × {mode.height}</option>)}</select></label><label>Hz<input disabled={!draft.enabled} type="number" min="1" max="1000" step="0.01" value={draft.refreshRate ?? 60} onChange={(e) => updateDraft(monitor.id,{refreshRate:Number(e.target.value)})}/></label><label>Escala<input disabled={!draft.enabled} type="number" min="0.25" max="4" step="0.05" value={draft.scale ?? 1} onChange={(e) => updateDraft(monitor.id,{scale:Number(e.target.value)})}/></label><label>Rotação<select disabled={!draft.enabled} value={draft.transform} onChange={(e) => updateDraft(monitor.id,{transform:Number(e.target.value)})}><option value="0">Normal</option><option value="1">90°</option><option value="2">180°</option><option value="3">270°</option><option value="4">Inverter</option><option value="5">Inverter + 90°</option><option value="6">Inverter + 180°</option><option value="7">Inverter + 270°</option></select></label><label>X<input disabled={!draft.enabled || layout === "mirror"} type="number" value={draft.x ?? 0} onChange={(e) => updateDraft(monitor.id,{x:Number(e.target.value)})}/></label><label>Y<input disabled={!draft.enabled || layout === "mirror"} type="number" value={draft.y ?? 0} onChange={(e) => updateDraft(monitor.id,{y:Number(e.target.value)})}/></label></div>
      </article>;
    })}</section><section className="preview-panel"><div><span className="eyebrow">PRÉ-VISUALIZAÇÃO</span><p>{layout === "extend" ? "Área de trabalho estendida" : "Monitores exibindo o mesmo conteúdo"}</p></div><div className={`preview-screen ${layout}`}>{monitors.filter((m) => drafts[m.id]?.enabled).map((m, i) => <div key={m.id} style={layout === "extend" ? { left: `${i * 45}%` } : { left: `${i * 12}%`, top: `${i * 10}%` }}><b>{m.id}</b><small>{drafts[m.id]?.width} × {drafts[m.id]?.height}{layout === "mirror" && i > 0 ? ` · espelha ${monitors[0]?.id}` : ""}</small></div>)}</div></section>
    {error && <p className="error">{error}</p>}{notice && <p className="success">{notice}</p>}<footer className="footer"><span className="key-hints">As alterações afetam a sessão atual do Hyprland.</span><div><button className="refresh-button" onClick={() => void loadMonitors()}>↻ Atualizar</button><button className="confirm-button" disabled={applying} onClick={() => void apply()}>{applying ? "Aplicando…" : "Aplicar configuração →"}</button></div></footer></>
  );
}
