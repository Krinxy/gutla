// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
export type AppMode = "mock" | "live";

export const appMode: AppMode = (import.meta.env.VITE_MODE as AppMode) ?? "mock";

export const apiBaseUrl: string = import.meta.env.VITE_API_BASE_URL ?? "http://localhost:8091/python/api/v1";
