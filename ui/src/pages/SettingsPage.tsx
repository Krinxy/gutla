// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useState } from "react";
import { Check } from "lucide-react";
import { getUserSettings, type UserSettings } from "@/data/settings";

export function SettingsPage() {
  const [settings, setSettings] = useState<UserSettings | null>(null);

  useEffect(() => {
    let cancelled = false;
    getUserSettings().then((data) => {
      if (!cancelled) setSettings(data);
    });
    return () => {
      cancelled = true;
    };
  }, []);

  if (!settings) {
    return <div className="h-full p-4" />;
  }

  return (
    <div className="flex h-full gap-6 p-4">
      <div className="flex w-[230px] shrink-0 flex-col items-start gap-3">
        <div className="h-[60px] w-[60px] rounded-full bg-surface" />
        <div>
          <h2 className="text-base font-bold">{settings.displayName}</h2>
          <div className="mt-0.5 text-xs text-ink-faint">{settings.role}</div>
        </div>
      </div>

      <div className="flex max-w-[640px] min-w-0 grow flex-col gap-4">
        <h1 className="text-[19px] font-bold">Settings</h1>

        <div>
          <h2 className="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-faint">General</h2>
          <div className="rounded-xl border border-border bg-surface px-4">
            <div className="flex items-center justify-between border-b border-border py-3.5">
              <span className="text-[13px] font-medium">Notifications</span>
              <span
                className={`flex h-[22px] w-[38px] items-center rounded-full p-[3px] ${settings.notificationsEnabled ? "bg-accent justify-end" : "bg-surface-2 justify-start"}`}
              >
                <span className="h-[16px] w-[16px] rounded-full bg-accent-ink" />
              </span>
            </div>
            <div className="flex items-center justify-between border-b border-border py-3.5">
              <span className="text-[13px] font-medium">Broker</span>
              <span className="rounded-full bg-surface-2 px-2.5 py-1 text-[11px] font-bold text-ink-soft">
                {settings.broker}
              </span>
            </div>
            <div className="flex items-center justify-between py-3.5">
              <span className="text-[13px] font-medium">Theme</span>
              <span className="rounded-full bg-surface-2 px-2.5 py-1 text-[11px] font-bold text-ink-soft capitalize">
                {settings.theme}
              </span>
            </div>
          </div>
        </div>

        <div>
          <h2 className="mb-2 text-[11px] font-bold uppercase tracking-wide text-ink-faint">
            Runtime &middot; config/config.yaml
          </h2>
          <div className="rounded-xl border border-border bg-surface px-4">
            <div className="flex items-center justify-between border-b border-border py-3.5">
              <span className="text-[13px] font-medium">Environment</span>
              <div className="flex gap-1.5 rounded-lg bg-surface-2 p-[3px]">
                <span
                  className={`rounded-md px-2.5 py-1 font-mono text-[11px] font-bold ${settings.environment === "dev" ? "bg-bg" : "text-ink-faint"}`}
                >
                  dev
                </span>
                <span
                  className={`rounded-md px-2.5 py-1 font-mono text-[11px] font-bold ${settings.environment === "prod" ? "bg-bg" : "text-ink-faint"}`}
                >
                  prod
                </span>
              </div>
            </div>
            <div className="flex items-center justify-between border-b border-border py-3.5">
              <span className="text-[13px] font-medium">Mode</span>
              <div className="flex gap-1.5 rounded-lg bg-surface-2 p-[3px]">
                <span
                  className={`rounded-md px-2.5 py-1 font-mono text-[11px] font-bold ${settings.mode === "mock" ? "bg-bg" : "text-ink-faint"}`}
                >
                  mock
                </span>
                <span
                  className={`rounded-md px-2.5 py-1 font-mono text-[11px] font-bold ${settings.mode === "live" ? "bg-bg" : "text-ink-faint"}`}
                >
                  live
                </span>
              </div>
            </div>
            <div className="flex items-center justify-between py-3.5">
              <span className="text-[13px] font-medium">LLM hierarchy</span>
              <span className="font-mono text-xs text-ink-soft">{settings.llmHierarchy}</span>
            </div>
          </div>
        </div>

        <button
          type="button"
          className="flex items-center gap-2 self-start rounded-lg bg-accent px-5 py-2.5 text-[13px] font-bold text-accent-ink"
        >
          <Check size={16} strokeWidth={2.5} />
          Save changes
        </button>
      </div>
    </div>
  );
}
