// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-21
// ---
import { useEffect, useRef, useState } from "react";
import type { DrawingTool } from "@/components/markets/DrawingToolbar";

type Point = { x: number; y: number };

type Shape =
  | { kind: "trendline"; start: Point; end: Point }
  | { kind: "ray"; y: number; fromX: number }
  | { kind: "freehand"; points: Point[] }
  | { kind: "fib"; start: Point; end: Point };

const fibLevels = [0, 0.236, 0.382, 0.5, 0.618, 0.786, 1];

type DrawingCanvasProps = {
  tool: DrawingTool;
};

export function DrawingCanvas({ tool }: DrawingCanvasProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const wrapperRef = useRef<HTMLDivElement>(null);
  const [shapes, setShapes] = useState<Shape[]>([]);
  const shapesRef = useRef<Shape[]>([]);
  const draftRef = useRef<Point | null>(null);
  const freehandPointsRef = useRef<Point[]>([]);
  const drawingRef = useRef(false);

  useEffect(() => {
    shapesRef.current = shapes;
  }, [shapes]);

  const render = (liveEnd: Point | null) => {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.lineWidth = 1.5;

    const drawLine = (a: Point, b: Point, color: string, dashed = false) => {
      ctx.strokeStyle = color;
      ctx.setLineDash(dashed ? [6, 5] : []);
      ctx.beginPath();
      ctx.moveTo(a.x, a.y);
      ctx.lineTo(b.x, b.y);
      ctx.stroke();
    };

    for (const shape of shapesRef.current) {
      if (shape.kind === "trendline") {
        drawLine(shape.start, shape.end, "#34d399");
      } else if (shape.kind === "ray") {
        drawLine({ x: shape.fromX, y: shape.y }, { x: canvas.width, y: shape.y }, "#34d399", true);
      } else if (shape.kind === "freehand") {
        ctx.strokeStyle = "#34d399";
        ctx.setLineDash([]);
        ctx.beginPath();
        shape.points.forEach((point, index) => {
          if (index === 0) ctx.moveTo(point.x, point.y);
          else ctx.lineTo(point.x, point.y);
        });
        ctx.stroke();
      } else if (shape.kind === "fib") {
        const top = Math.min(shape.start.y, shape.end.y);
        const bottom = Math.max(shape.start.y, shape.end.y);
        const height = bottom - top;
        for (const level of fibLevels) {
          const y = bottom - height * level;
          drawLine({ x: shape.start.x, y }, { x: shape.end.x, y }, "#a1a1aa", true);
          ctx.fillStyle = "#a1a1aa";
          ctx.font = "10px monospace";
          ctx.fillText(level.toFixed(3), shape.end.x + 4, y + 3);
        }
      }
    }

    if (draftRef.current && liveEnd) {
      if (tool === "trendline") drawLine(draftRef.current, liveEnd, "#65656d", true);
      if (tool === "fib") {
        const top = Math.min(draftRef.current.y, liveEnd.y);
        const bottom = Math.max(draftRef.current.y, liveEnd.y);
        drawLine({ x: draftRef.current.x, y: top }, { x: liveEnd.x, y: top }, "#65656d", true);
        drawLine({ x: draftRef.current.x, y: bottom }, { x: liveEnd.x, y: bottom }, "#65656d", true);
      }
    }
    if (drawingRef.current && tool === "freehand") {
      ctx.strokeStyle = "#65656d";
      ctx.setLineDash([]);
      ctx.beginPath();
      freehandPointsRef.current.forEach((point, index) => {
        if (index === 0) ctx.moveTo(point.x, point.y);
        else ctx.lineTo(point.x, point.y);
      });
      ctx.stroke();
    }
  };

  useEffect(() => {
    render(null);
  }, [shapes]);

  useEffect(() => {
    const canvas = canvasRef.current;
    const wrapper = wrapperRef.current;
    if (!canvas || !wrapper) return;

    const resize = () => {
      canvas.width = wrapper.clientWidth;
      canvas.height = wrapper.clientHeight;
      render(null);
    };
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(wrapper);
    return () => observer.disconnect();
  }, []);

  const pointFromEvent = (event: React.MouseEvent<HTMLCanvasElement>): Point => {
    const rect = canvasRef.current!.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };

  const handlePointerDown = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const point = pointFromEvent(event);
    if (tool === "cursor") return;
    if (tool === "eraser") {
      setShapes([]);
      return;
    }
    if (tool === "ray") {
      setShapes((current) => [...current, { kind: "ray", y: point.y, fromX: point.x }]);
      return;
    }
    if (tool === "freehand") {
      drawingRef.current = true;
      freehandPointsRef.current = [point];
      return;
    }
    draftRef.current = point;
  };

  const handlePointerMove = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const point = pointFromEvent(event);
    if (drawingRef.current && tool === "freehand") {
      freehandPointsRef.current = [...freehandPointsRef.current, point];
      render(null);
      return;
    }
    if (draftRef.current) {
      render(point);
    }
  };

  const handlePointerUp = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const point = pointFromEvent(event);
    if (drawingRef.current && tool === "freehand") {
      drawingRef.current = false;
      setShapes((current) => [...current, { kind: "freehand", points: freehandPointsRef.current }]);
      freehandPointsRef.current = [];
      return;
    }
    if (draftRef.current && tool === "trendline") {
      setShapes((current) => [...current, { kind: "trendline", start: draftRef.current!, end: point }]);
      draftRef.current = null;
    }
    if (draftRef.current && tool === "fib") {
      setShapes((current) => [...current, { kind: "fib", start: draftRef.current!, end: point }]);
      draftRef.current = null;
    }
  };

  return (
    <div ref={wrapperRef} className="pointer-events-none absolute inset-0">
      <canvas
        ref={canvasRef}
        className={tool === "cursor" ? "pointer-events-none" : "pointer-events-auto"}
        style={{ cursor: tool === "cursor" ? "default" : "crosshair" }}
        onMouseDown={handlePointerDown}
        onMouseMove={handlePointerMove}
        onMouseUp={handlePointerUp}
      />
    </div>
  );
}
