export interface MonitorConfiguration {
  monitorId: string;
  enabled: boolean;
  width: number | null;
  height: number | null;
  refreshRate: number | null;
  scale: number | null;
  x: number | null;
  y: number | null;
  transform: number;
  mirrorOf: string | null;
}

export interface DisplayConfiguration {
  monitors: MonitorConfiguration[];
  primaryMonitorId: string;
}
