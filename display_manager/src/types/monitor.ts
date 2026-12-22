
export interface Resolution {
  width: number;
  height: number;
}

export interface Monitor {
  id: string;
  name: string | null;
  connected: boolean;
  enabled: boolean;
  resolution: Resolution | null;
  availableResolutions: Resolution[];
  refreshRate: number | null;
  scale: number | null;
}
