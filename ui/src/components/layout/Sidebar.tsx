// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { Home, LayoutDashboard, LineChart, Wallet, Newspaper, Radar, Share2, Activity, Settings } from "lucide-react";
import { NavItem } from "@/components/layout/NavItem";

export function Sidebar() {
  return (
    <nav className="flex w-[220px] shrink-0 flex-col border-r border-border bg-surface p-2.5">
      <div className="flex items-center gap-2.5 px-2 pb-4 pt-1.5">
        <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-accent">
          <span className="text-sm font-extrabold text-accent-ink">g</span>
        </div>
        <div>
          <div className="text-[13px] font-bold">gutla</div>
          <div className="text-[10px] text-ink-faint">Trading bot</div>
        </div>
      </div>

      <div className="px-2.5 pb-1.5 pt-3.5 text-[11px] font-bold uppercase tracking-wide text-ink-faint">General</div>
      <NavItem to="/" icon={Home} label="Home" />
      <NavItem to="/dashboard" icon={LayoutDashboard} label="Dashboard" />
      <NavItem to="/markets" icon={LineChart} label="Markets" />
      <NavItem to="/portfolio" icon={Wallet} label="Portfolio" />
      <NavItem to="/newsfeed" icon={Newspaper} label="Newsfeed" />
      <NavItem to="/info-hub" icon={Radar} label="Info Hub" />
      <NavItem to="/algorithms" icon={Share2} label="Algorithms" />
      <NavItem to="/mlops" icon={Activity} label="MLOps" />

      <div className="px-2.5 pb-1.5 pt-3.5 text-[11px] font-bold uppercase tracking-wide text-ink-faint">Account</div>
      <NavItem to="/settings" icon={Settings} label="Settings" />

      <div className="grow" />
    </nav>
  );
}
