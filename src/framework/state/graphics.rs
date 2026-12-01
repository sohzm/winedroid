use std::collections::{HashMap, HashSet};

use crate::dex_interpreter::DexValue;

use super::ObjectMap;

pub(crate) struct GraphicsState {
    pub(crate) matrix_values: ObjectMap<AndroidMatrixState>,
    pub(crate) path_ops: ObjectMap<Vec<PathOp>>,
    pub(crate) bitmap_encoded_images: HashMap<String, Vec<u8>>,
    pub(crate) bitmap_canvas_owners: crate::fxhash::FxHashMap<String, String>,
    pub(crate) canvas_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(crate) active_canvas_key: Option<String>,
    pub(crate) render_node_draw_ops: ObjectMap<Vec<CanvasDrawOp>>,
    pub(crate) render_node_generations: ObjectMap<u64>,
    pub(crate) view_render_nodes: HashMap<String, DexValue>,
    pub(crate) view_render_node_dirty: HashSet<String>,
    pub(crate) view_render_node_generations: HashMap<String, u64>,
    pub(crate) root_render_nodes: HashMap<String, DexValue>,
    pub(crate) root_render_node_generations: HashMap<String, u64>,
    pub(crate) runtime_canvas_frames: Vec<RuntimeCanvasFrame>,
}

impl GraphicsState {
    pub(crate) fn new() -> Self {
        Self {
            matrix_values: ObjectMap::default(),
            path_ops: ObjectMap::default(),
            bitmap_encoded_images: HashMap::new(),
            bitmap_canvas_owners: crate::fxhash::FxHashMap::default(),
            canvas_draw_ops: ObjectMap::default(),
            active_canvas_key: None,
            render_node_draw_ops: ObjectMap::default(),
            render_node_generations: ObjectMap::default(),
            view_render_nodes: HashMap::new(),
            view_render_node_dirty: HashSet::new(),
            view_render_node_generations: HashMap::new(),
            root_render_nodes: HashMap::new(),
            root_render_node_generations: HashMap::new(),
            runtime_canvas_frames: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AndroidMatrixState {
    pub(crate) values: [f32; 9],
}

impl AndroidMatrixState {
    pub(crate) fn identity() -> Self {
        Self {
            values: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeCanvasFrame {
    pub(crate) root_view_key: String,
    pub(crate) class_descriptor: String,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) canvas_key: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CanvasDrawOp {
    Save,
    Restore,
    Translate {
        dx: f32,
        dy: f32,
    },
    Scale {
        sx: f32,
        sy: f32,
    },
    Rotate {
        degrees: f32,
    },
    ConcatMatrix {
        matrix: DexValue,
    },
    ClipRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        op: DexValue,
    },
    ClipPath {
        ops: Vec<PathOp>,
        op: DexValue,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        paint: DexValue,
    },
    Rect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        paint: DexValue,
    },
    Circle {
        cx: f32,
        cy: f32,
        radius: f32,
        paint: DexValue,
    },
    RoundRect {
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        rx: f32,
        ry: f32,
        paint: DexValue,
    },
    TextLayout {
        text: String,
        paint: DexValue,
        layout: DexValue,
    },
    Path {
        ops: Vec<PathOp>,
        paint: DexValue,
    },
    Bitmap {
        bitmap: DexValue,
        source: DexValue,
        destination: DexValue,
        paint: DexValue,
    },
    RenderNode {
        render_node: DexValue,
    },
}

pub(crate) use crate::ui::{
    ActivityRuntimeCanvasPathBooleanOp as PathBooleanOp, ActivityRuntimeCanvasPathOp as PathOp,
};
