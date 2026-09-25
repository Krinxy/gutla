// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { NavLink } from "react-router-dom";
import { cn } from "@/lib/utils";
import type { LucideIcon } from "lucide-react";

type NavItemProps = {
  to: string;
  icon: LucideIcon;
  label: string;
};

export function NavItem({ to, icon: Icon, label }: NavItemProps) {
  return (
    <NavLink
      to={to}
      className={({ isActive }) =>
        cn(
          "flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-[13px] font-medium text-ink-soft",
          isActive && "bg-surface-2 text-ink [&>svg]:stroke-accent",
        )
      }
    >
      <Icon size={16} strokeWidth={2} />
      {label}
    </NavLink>
  );
}
