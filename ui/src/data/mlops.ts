// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type ServiceStatus = "up" | "degraded" | "down" | "not_built";

export type ServiceHealthRow = {
  name: string;
  deployment: string;
  uptimePercent: string | null;
  status: ServiceStatus;
  historyCells: ServiceStatus[];
};

const mockRows: ServiceHealthRow[] = [
  {
    name: "api/python",
    deployment: "always-on",
    uptimePercent: "99.9%",
    status: "up",
    historyCells: Array.from({ length: 28 }, (_, index) => (index === 8 ? "degraded" : "up")),
  },
  {
    name: "api/rust",
    deployment: "planned: on-demand",
    uptimePercent: null,
    status: "not_built",
    historyCells: Array.from({ length: 28 }, () => "not_built"),
  },
  {
    name: "api/go",
    deployment: "planned",
    uptimePercent: null,
    status: "not_built",
    historyCells: Array.from({ length: 28 }, () => "not_built"),
  },
];

export type MlopsSummary = {
  activeStrategy: string;
  llmHierarchy: string;
  mode: string;
};

const mockSummary: MlopsSummary = {
  activeStrategy: "cnn_v2",
  llmHierarchy: "jev › anthropic",
  mode: "mock · dev",
};

export async function getServiceHealthRows(): Promise<ServiceHealthRow[]> {
  if (appMode === "mock") {
    return mockRows;
  }
  try {
    return await apiGet<ServiceHealthRow[]>("/mlops/services");
  } catch {
    return mockRows;
  }
}

export async function getMlopsSummary(): Promise<MlopsSummary> {
  if (appMode === "mock") {
    return mockSummary;
  }
  try {
    return await apiGet<MlopsSummary>("/mlops/summary");
  } catch {
    return mockSummary;
  }
}
