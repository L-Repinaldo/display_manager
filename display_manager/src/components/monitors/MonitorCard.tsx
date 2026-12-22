
import type { Monitor } from "../../types/monitor";

interface MonitorCardProps {
  monitor: Monitor;
}

export function MonitorCard({ monitor }: MonitorCardProps) {
  return (
    <article className="monitor-card">
      <header>
        <h2>{monitor.name ?? monitor.id}</h2>
        <span>{monitor.enabled ? "Ativo" : "Desativado"}</span>
      </header>

      <p>ID: {monitor.id}</p>

      <p>
        Resolução:{" "}
        {monitor.resolution
          ? `${monitor.resolution.width} × ${monitor.resolution.height}`
          : "Indisponível"}
      </p>

      <p>
        Taxa de atualização:{" "}
        {monitor.refreshRate
          ? `${monitor.refreshRate.toFixed(2)} Hz`
          : "Indisponível"}
      </p>

      <p>
        Escala: {monitor.scale ?? "Indisponível"}
      </p>

      <p>
        Resoluções disponíveis: {monitor.availableResolutions.length}
      </p>
    </article>
  );
}
