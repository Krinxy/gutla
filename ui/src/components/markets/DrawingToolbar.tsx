// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { MousePointer2, TrendingUp, Minus, Pencil, Triangle, Eraser } from "lucide-react";
import { cn } from "@/lib/utils";

export type DrawingTool = "cursor" | "trendline" | "ray" | "freehand" | "fib" | "eraser";

type ToolDefinition = {
  tool: DrawingTool;
  label: string;
  icon: typeof MousePointer2;
};

const tools: ToolDefinition[] = [
  { tool: "cursor", label: "Cursor", icon: MousePointer2 },
  { tool: "trendline", label: "Trendline", icon: TrendingUp },
  { tool: "ray", label: "Horizontal ray", icon: Minus },
  { tool: "freehand", label: "Freehand", icon: Pencil },
  { tool: "fib", label: "Fibonacci", icon: Triangle },
];

type DrawingToolbarProps = {
  tool: DrawingTool;
  onToolChange: (tool: DrawingTool) => void;
};

export function DrawingToolbar({ tool, onToolChange }: DrawingToolbarProps) {
  return (
    <div className="flex flex-col gap-1 border-r border-border pr-2 mr-2">
      {tools.map(({ tool: candidate, label, icon: Icon }) => (
        <button
          key={candidate}
          type="button"
          aria-label={label}
          onClick={() => onToolChange(candidate)}
          className={cn(
            "flex h-8 w-8 items-center justify-center rounded-lg text-ink-soft",
            tool === candidate && "bg-accent text-accent-ink",
          )}
        >
          <Icon size={15} strokeWidth={2} />
        </button>
      ))}
      <div className="grow" />
      <button
        type="button"
        aria-label="Erase drawings"
        onClick={() => onToolChange("eraser")}
        className="flex h-8 w-8 items-center justify-center rounded-lg text-down"
      >
        <Eraser size={15} strokeWidth={2} />
      </button>
    </div>
  );
}
