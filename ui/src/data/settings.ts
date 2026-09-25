// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type UserSettings = {
  displayName: string;
  role: string;
  notificationsEnabled: boolean;
  broker: string;
  theme: "dark" | "light";
  environment: "dev" | "prod";
  mode: "mock" | "live";
  llmHierarchy: string;
};

const mockSettings: UserSettings = {
  displayName: "Dominic B.",
  role: "Owner",
  notificationsEnabled: true,
  broker: "Binance",
  theme: "dark",
  environment: "dev",
  mode: "mock",
  llmHierarchy: "jev › anthropic",
};

export async function getUserSettings(): Promise<UserSettings> {
  if (appMode === "mock") {
    return mockSettings;
  }
  try {
    return await apiGet<UserSettings>("/settings");
  } catch {
    return mockSettings;
  }
}
