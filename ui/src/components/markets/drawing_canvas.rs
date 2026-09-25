// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-26
// ---
use std::cell::RefCell;
use std::rc::Rc;

use leptos::html::{Canvas, Div};
use leptos::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::components::markets::drawing_toolbar::DrawingTool;

#[derive(Clone)]
enum Shape {
    Trendline { start: (f64, f64), end: (f64, f64) },
    Ray { y: f64, from_x: f64 },
    Freehand { points: Vec<(f64, f64)> },
    Fib { start: (f64, f64), end: (f64, f64) },
}

const FIB_LEVELS: [f64; 7] = [0.0, 0.236, 0.382, 0.5, 0.618, 0.786, 1.0];

struct CanvasRenderer;

impl CanvasRenderer {
    fn draw_line(context: &CanvasRenderingContext2d, a: (f64, f64), b: (f64, f64), color: &str, dashed: bool) {
        context.set_stroke_style_str(color);
        let dash = js_sys::Array::new();
        if dashed {
            dash.push(&JsValue::from_f64(6.0));
            dash.push(&JsValue::from_f64(5.0));
        }
        let _ = context.set_line_dash(&dash);
        context.begin_path();
        context.move_to(a.0, a.1);
        context.line_to(b.0, b.1);
        context.stroke();
    }

    fn draw_path(context: &CanvasRenderingContext2d, points: &[(f64, f64)], color: &str) {
        context.set_stroke_style_str(color);
        let _ = context.set_line_dash(&js_sys::Array::new());
        context.begin_path();
        for (index, point) in points.iter().enumerate() {
            if index == 0 {
                context.move_to(point.0, point.1);
            } else {
                context.line_to(point.0, point.1);
            }
        }
        context.stroke();
    }

    fn draw(
        canvas: &HtmlCanvasElement,
        shapes: &[Shape],
        draft: Option<(f64, f64)>,
        live_end: Option<(f64, f64)>,
        freehand_active: bool,
        freehand_points: &[(f64, f64)],
        tool: DrawingTool,
    ) {
        let Ok(Some(context_object)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(context) = context_object.dyn_into::<CanvasRenderingContext2d>() else {
            return;
        };
        let width = canvas.width() as f64;
        let height = canvas.height() as f64;
        context.clear_rect(0.0, 0.0, width, height);
        context.set_line_width(1.5);

        for shape in shapes {
            match shape {
                Shape::Trendline { start, end } => Self::draw_line(&context, *start, *end, "#6c8cff", false),
                Shape::Ray { y, from_x } => Self::draw_line(&context, (*from_x, *y), (width, *y), "#6c8cff", true),
                Shape::Freehand { points } => Self::draw_path(&context, points, "#6c8cff"),
                Shape::Fib { start, end } => {
                    let top = start.1.min(end.1);
                    let bottom = start.1.max(end.1);
                    let height_span = bottom - top;
                    for level in FIB_LEVELS {
                        let y = bottom - height_span * level;
                        Self::draw_line(&context, (start.0, y), (end.0, y), "#ababb4", true);
                        context.set_fill_style_str("#ababb4");
                        context.set_font("10px monospace");
                        let _ = context.fill_text(&format!("{level:.3}"), end.0 + 4.0, y + 3.0);
                    }
                }
            }
        }

        if let (Some(start), Some(end)) = (draft, live_end) {
            if tool == DrawingTool::Trendline {
                Self::draw_line(&context, start, end, "#8b8b93", true);
            }
            if tool == DrawingTool::Fib {
                let top = start.1.min(end.1);
                let bottom = start.1.max(end.1);
                Self::draw_line(&context, (start.0, top), (end.0, top), "#8b8b93", true);
                Self::draw_line(&context, (start.0, bottom), (end.0, bottom), "#8b8b93", true);
            }
        }

        if freehand_active && tool == DrawingTool::Freehand {
            Self::draw_path(&context, freehand_points, "#8b8b93");
        }
    }
}

fn point_from_event(canvas: &HtmlCanvasElement, event: &ev::MouseEvent) -> (f64, f64) {
    let rect = canvas.get_bounding_client_rect();
    (event.client_x() as f64 - rect.left(), event.client_y() as f64 - rect.top())
}

#[component]
pub fn DrawingCanvas(tool: RwSignal<DrawingTool>) -> impl IntoView {
    let wrapper_ref = create_node_ref::<Div>();
    let canvas_ref = create_node_ref::<Canvas>();
    let shapes = create_rw_signal(Vec::<Shape>::new());
    let draft: Rc<RefCell<Option<(f64, f64)>>> = Rc::new(RefCell::new(None));
    let freehand_points: Rc<RefCell<Vec<(f64, f64)>>> = Rc::new(RefCell::new(Vec::new()));
    let drawing: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));

    create_effect(move |_| {
        let current_shapes = shapes.get();
        if let Some(canvas) = canvas_ref.get_untracked() {
            CanvasRenderer::draw(&canvas, &current_shapes, None, None, false, &[], tool.get_untracked());
        }
    });

    create_effect({
        let draft = draft.clone();
        let freehand_points = freehand_points.clone();
        let drawing = drawing.clone();
        move |_| {
            let Some(wrapper) = wrapper_ref.get() else {
                return;
            };
            let Some(canvas) = canvas_ref.get() else {
                return;
            };

            let resize = {
                let canvas = canvas.clone();
                let wrapper = wrapper.clone();
                let shapes = shapes;
                let draft = draft.clone();
                let freehand_points = freehand_points.clone();
                let drawing = drawing.clone();
                move || {
                    canvas.set_width(wrapper.client_width().max(0) as u32);
                    canvas.set_height(wrapper.client_height().max(0) as u32);
                    CanvasRenderer::draw(
                        &canvas,
                        &shapes.get_untracked(),
                        *draft.borrow(),
                        None,
                        *drawing.borrow(),
                        &freehand_points.borrow(),
                        tool.get_untracked(),
                    );
                }
            };
            resize();

            let closure = Closure::<dyn FnMut()>::new(resize);
            if let Ok(observer) = web_sys::ResizeObserver::new(closure.as_ref().unchecked_ref()) {
                observer.observe(&wrapper);
            }
            closure.forget();
        }
    });

    let handle_pointer_down = {
        let draft = draft.clone();
        let freehand_points = freehand_points.clone();
        let drawing = drawing.clone();
        move |event: ev::MouseEvent| {
            let Some(canvas) = canvas_ref.get_untracked() else {
                return;
            };
            let point = point_from_event(&canvas, &event);
            match tool.get_untracked() {
                DrawingTool::Cursor => {}
                DrawingTool::Eraser => shapes.set(Vec::new()),
                DrawingTool::Ray => shapes.update(|current| current.push(Shape::Ray { y: point.1, from_x: point.0 })),
                DrawingTool::Freehand => {
                    *drawing.borrow_mut() = true;
                    *freehand_points.borrow_mut() = vec![point];
                }
                DrawingTool::Trendline | DrawingTool::Fib => {
                    *draft.borrow_mut() = Some(point);
                }
            }
        }
    };

    let handle_pointer_move = {
        let draft = draft.clone();
        let freehand_points = freehand_points.clone();
        let drawing = drawing.clone();
        move |event: ev::MouseEvent| {
            let Some(canvas) = canvas_ref.get_untracked() else {
                return;
            };
            let point = point_from_event(&canvas, &event);
            let current_tool = tool.get_untracked();
            if *drawing.borrow() && current_tool == DrawingTool::Freehand {
                freehand_points.borrow_mut().push(point);
                CanvasRenderer::draw(&canvas, &shapes.get_untracked(), None, None, true, &freehand_points.borrow(), current_tool);
                return;
            }
            if let Some(start) = *draft.borrow() {
                CanvasRenderer::draw(&canvas, &shapes.get_untracked(), Some(start), Some(point), false, &[], current_tool);
            }
        }
    };

    let handle_pointer_up = {
        let draft = draft.clone();
        let freehand_points = freehand_points.clone();
        let drawing = drawing.clone();
        move |event: ev::MouseEvent| {
            let Some(canvas) = canvas_ref.get_untracked() else {
                return;
            };
            let point = point_from_event(&canvas, &event);
            let current_tool = tool.get_untracked();
            if *drawing.borrow() && current_tool == DrawingTool::Freehand {
                *drawing.borrow_mut() = false;
                let points = std::mem::take(&mut *freehand_points.borrow_mut());
                shapes.update(|current| current.push(Shape::Freehand { points }));
                return;
            }
            if let Some(start) = *draft.borrow() {
                if current_tool == DrawingTool::Trendline {
                    shapes.update(|current| current.push(Shape::Trendline { start, end: point }));
                    *draft.borrow_mut() = None;
                } else if current_tool == DrawingTool::Fib {
                    shapes.update(|current| current.push(Shape::Fib { start, end: point }));
                    *draft.borrow_mut() = None;
                }
            }
        }
    };

    view! {
        <div node_ref=wrapper_ref class="pointer-events-none absolute inset-0">
            <canvas
                node_ref=canvas_ref
                class=move || if tool.get() == DrawingTool::Cursor { "pointer-events-none" } else { "pointer-events-auto" }
                style=move || if tool.get() == DrawingTool::Cursor { "cursor: default" } else { "cursor: crosshair" }
                on:mousedown=handle_pointer_down
                on:mousemove=handle_pointer_move
                on:mouseup=handle_pointer_up
            ></canvas>
        </div>
    }
}
