import { useEffect, useState } from "react";
import { generateConfiguration, listMonitors, type Monitor } from "../../services/monitor_service";

export function MonitorList() {
  const [monitors,setMonitors]=useState<Monitor[]>([]); const [mode,setMode]=useState<"extend"|"mirror">("extend");
  const [source,setSource]=useState(""); const [path,setPath]=useState("display-manager.lua"); const [busy,setBusy]=useState(false);
  const [error,setError]=useState(""); const [notice,setNotice]=useState(""); const [loading,setLoading]=useState(true);
  useEffect(()=>{ listMonitors().then(items=>{setMonitors(items.filter(m=>m.connected));setSource(items.find(m=>m.connected)?.id??"");}).catch(e=>setError(String(e))).finally(()=>setLoading(false)); },[]);
  const generate=async()=>{setBusy(true);setError("");setNotice("");try{const saved=await generateConfiguration(mode,source,path);setNotice(`Configuração gerada em ${saved}`);}catch(e){setError(String(e));}finally{setBusy(false);}};
  if(loading)return <p className="status">Detectando monitores…</p>;
  if(error&&monitors.length===0)return <p className="error">Falha ao detectar monitores: {error}</p>;
  return <>
    <section className="layout-panel"><div><span className="eyebrow">MODO SELECIONADO</span><h2>Configuração de telas</h2></div><div className="layout-options"><button className={`layout-choice ${mode==="extend"?"selected":""}`} onClick={()=>setMode("extend")}>▥ Estender</button><button disabled={monitors.length<2} className={`layout-choice ${mode==="mirror"?"selected":""}`} onClick={()=>setMode("mirror")}>▣ Espelhar</button></div></section>
    {mode==="mirror"&&<label className="field">Monitor de origem<select value={source} onChange={e=>setSource(e.target.value)}>{monitors.map(m=><option key={m.id} value={m.id}>{m.id}</option>)}</select></label>}
    <section className="monitor-list">{monitors.map(m=><article className="monitor-card" key={m.id}><header><h2>{m.id}</h2><span>CONECTADO</span></header><p>{m.resolution??"Resolução indisponível"}{m.refreshRate?` · ${m.refreshRate.toFixed(2)} Hz`:""}</p></article>)}</section>
    <label className="field">Salvar arquivo Lua em<input value={path} onChange={e=>setPath(e.target.value)} placeholder="/caminho/para/monitores.lua"/></label>
    {error&&<p className="error">{error}</p>}{notice&&<p className="success">✓ {notice}</p>}
    <footer className="footer"><span className="key-hints">A configuração será gerada, sem aplicar no Hyprland.</span><button className="confirm-button" disabled={busy||!monitors.length} onClick={()=>void generate()}>{busy?"Gerando…":"Gerar configuração →"}</button></footer>
  </>;
}
