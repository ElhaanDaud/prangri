//! Integer Flex/Split [`LayoutTree`] capped at `10,000` chrome nodes.

use core::fmt;

use pn_core::Rect;

/// Hard upper bound on nodes inside one [`LayoutTree`].
pub const MAX_LAYOUT_NODES: usize = 10_000;

/// Stable index identifying a node inside [`LayoutTree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayoutNodeId(pub usize);

/// Main layout axis for child distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlexDirection {
    Row,
    Column,
}

/// Sizing constraint along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SizeSpec {
    Fixed(u32),
    Fill(u16),
    MinMax { min: u32, max: u32 },
}

/// Edge padding insets in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Insets {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Insets {
    /// Zero padding on all four edges.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            top: 0,
            right: 0,
            bottom: 0,
            left: 0,
        }
    }

    /// Equal padding on all four edges.
    #[must_use]
    pub const fn all(v: u32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }
}

/// Style properties assigned to one layout node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutStyle {
    pub direction: FlexDirection,
    pub width: SizeSpec,
    pub height: SizeSpec,
    pub padding: Insets,
    pub gap: u32,
    pub hidden: bool,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            direction: FlexDirection::Row,
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(1),
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        }
    }
}

/// Final computed rectangle for one node inside [`LayoutTree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComputedBox {
    pub id: LayoutNodeId,
    pub rect: Rect,
    pub visible: bool,
}

/// Validation errors returned by [`LayoutTree`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Tree reached [`MAX_LAYOUT_NODES`].
    CapacityExceeded { max: usize },
    /// Referenced parent node does not exist.
    InvalidParent(LayoutNodeId),
    /// Cannot compute layout for an empty tree.
    EmptyTree,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { max } => {
                write!(f, "layout tree capacity exceeded ({max} nodes)")
            }
            Self::InvalidParent(id) => write!(f, "invalid layout parent node {}", id.0),
            Self::EmptyTree => f.write_str("cannot compute layout for an empty tree"),
        }
    }
}

impl core::error::Error for LayoutError {}

#[derive(Clone, Debug)]
struct LayoutNode {
    style: LayoutStyle,
    children: Vec<LayoutNodeId>,
}

/// Retained integer Flex/Split layout tree with deterministic remainder distribution.
#[derive(Clone, Debug, Default)]
pub struct LayoutTree {
    nodes: Vec<LayoutNode>,
    root: Option<LayoutNodeId>,
}

impl LayoutTree {
    /// Creates an empty layout tree.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            root: None,
        }
    }

    /// Inserts the root node (or replaces the active root handle if already populated).
    pub fn add_root(&mut self, style: LayoutStyle) -> Result<LayoutNodeId, LayoutError> {
        if self.nodes.len() >= MAX_LAYOUT_NODES {
            return Err(LayoutError::CapacityExceeded {
                max: MAX_LAYOUT_NODES,
            });
        }
        let id = LayoutNodeId(self.nodes.len());
        self.nodes.push(LayoutNode {
            style,
            children: Vec::new(),
        });
        self.root = Some(id);
        Ok(id)
    }

    /// Appends a child node under `parent`.
    pub fn add_child(
        &mut self,
        parent: LayoutNodeId,
        style: LayoutStyle,
    ) -> Result<LayoutNodeId, LayoutError> {
        if self.nodes.len() >= MAX_LAYOUT_NODES {
            return Err(LayoutError::CapacityExceeded {
                max: MAX_LAYOUT_NODES,
            });
        }
        if parent.0 >= self.nodes.len() {
            return Err(LayoutError::InvalidParent(parent));
        }
        let id = LayoutNodeId(self.nodes.len());
        self.nodes.push(LayoutNode {
            style,
            children: Vec::new(),
        });
        self.nodes[parent.0].children.push(id);
        Ok(id)
    }

    /// Updates style properties on an existing node.
    pub fn set_style(&mut self, id: LayoutNodeId, style: LayoutStyle) -> bool {
        if let Some(node) = self.nodes.get_mut(id.0) {
            node.style = style;
            true
        } else {
            false
        }
    }

    /// Returns total node count in the tree.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Reports whether zero nodes exist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Computes non-overlapping integer boxes for every node within `viewport`.
    pub fn compute(&self, viewport: Rect) -> Result<Vec<ComputedBox>, LayoutError> {
        let root = self.root.ok_or(LayoutError::EmptyTree)?;
        let mut out = vec![
            ComputedBox {
                id: LayoutNodeId(0),
                rect: Rect::new(0, 0, 0, 0),
                visible: false,
            };
            self.nodes.len()
        ];
        for (idx, item) in out.iter_mut().enumerate() {
            item.id = LayoutNodeId(idx);
        }
        self.layout_node(root, viewport, true, &mut out);
        Ok(out)
    }

    fn layout_node(
        &self,
        id: LayoutNodeId,
        rect: Rect,
        ancestor_vis: bool,
        out: &mut [ComputedBox],
    ) {
        let Some(node) = self.nodes.get(id.0) else {
            return;
        };
        let visible = ancestor_vis && !node.style.hidden;
        if !visible {
            out[id.0] = ComputedBox {
                id,
                rect: Rect::new(0, 0, 0, 0),
                visible: false,
            };
            for &child in &node.children {
                self.layout_node(child, Rect::new(0, 0, 0, 0), false, out);
            }
            return;
        }

        out[id.0] = ComputedBox {
            id,
            rect,
            visible: true,
        };
        let visible_children: Vec<LayoutNodeId> = node
            .children
            .iter()
            .copied()
            .filter(|c| self.nodes.get(c.0).is_some_and(|n| !n.style.hidden))
            .collect();
        for &child in &node.children {
            if self.nodes.get(child.0).is_some_and(|n| n.style.hidden) {
                self.layout_node(child, Rect::new(0, 0, 0, 0), false, out);
            }
        }
        if visible_children.is_empty() {
            return;
        }

        let pad = node.style.padding;
        let inner_x = rect.x.saturating_add(pad.left as i32);
        let inner_y = rect.y.saturating_add(pad.top as i32);
        let inner_w = rect
            .width
            .saturating_sub(pad.left.saturating_add(pad.right));
        let inner_h = rect
            .height
            .saturating_sub(pad.top.saturating_add(pad.bottom));
        let n = visible_children.len();
        let total_gap = node.style.gap.saturating_mul(n.saturating_sub(1) as u32);
        let is_row = node.style.direction == FlexDirection::Row;
        let main_avail = if is_row { inner_w } else { inner_h }.saturating_sub(total_gap);

        let mut sizes = vec![0u32; n];
        let mut used_fixed = 0u32;
        let mut total_weight = 0u64;
        let mut last_fill_idx: Option<usize> = None;

        for (i, &cid) in visible_children.iter().enumerate() {
            let spec = if is_row {
                self.nodes[cid.0].style.width
            } else {
                self.nodes[cid.0].style.height
            };
            match spec {
                SizeSpec::Fixed(v) => {
                    let take = v.min(main_avail.saturating_sub(used_fixed));
                    sizes[i] = take;
                    used_fixed = used_fixed.saturating_add(take);
                }
                SizeSpec::MinMax { min, max } => {
                    let clamped_min = min.min(max.max(min));
                    let take = clamped_min.min(main_avail.saturating_sub(used_fixed));
                    sizes[i] = take;
                    used_fixed = used_fixed.saturating_add(take);
                }
                SizeSpec::Fill(weight) => {
                    total_weight = total_weight.saturating_add(u64::from(weight.max(1)));
                    last_fill_idx = Some(i);
                }
            }
        }

        let remaining = main_avail.saturating_sub(used_fixed);
        if total_weight > 0 && remaining > 0 {
            let mut distributed = 0u32;
            for (i, &cid) in visible_children.iter().enumerate() {
                let spec = if is_row {
                    self.nodes[cid.0].style.width
                } else {
                    self.nodes[cid.0].style.height
                };
                if let SizeSpec::Fill(weight) = spec {
                    let share = if last_fill_idx == Some(i) {
                        remaining.saturating_sub(distributed)
                    } else {
                        ((u64::from(remaining) * u64::from(weight.max(1))) / total_weight) as u32
                    };
                    sizes[i] = share;
                    distributed = distributed.saturating_add(share);
                }
            }
        }

        let mut cursor = if is_row { inner_x } else { inner_y };
        for (i, &cid) in visible_children.iter().enumerate() {
            let child_rect = if is_row {
                let h = match self.nodes[cid.0].style.height {
                    SizeSpec::Fixed(v) => v.min(inner_h),
                    SizeSpec::MinMax { min, max } => {
                        inner_h.clamp(min.min(max), max.max(min)).min(inner_h)
                    }
                    SizeSpec::Fill(_) => inner_h,
                };
                Rect::new(cursor, inner_y, sizes[i], h)
            } else {
                let w = match self.nodes[cid.0].style.width {
                    SizeSpec::Fixed(v) => v.min(inner_w),
                    SizeSpec::MinMax { min, max } => {
                        inner_w.clamp(min.min(max), max.max(min)).min(inner_w)
                    }
                    SizeSpec::Fill(_) => inner_w,
                };
                Rect::new(inner_x, cursor, w, sizes[i])
            };
            self.layout_node(cid, child_rect, true, out);
            cursor = cursor.saturating_add(sizes[i].saturating_add(node.style.gap) as i32);
        }
    }
}

/// Partitions `container` into non-overlapping rects matching clamped ratios (`0.05..=0.95`).
#[must_use]
pub fn split_pane_rects(
    container: Rect,
    direction: FlexDirection,
    ratios: &[f32],
    gap_px: u32,
) -> Vec<Rect> {
    if ratios.is_empty() {
        return Vec::new();
    }
    let n = ratios.len();
    let total_gap = gap_px.saturating_mul(n.saturating_sub(1) as u32);
    let is_row = direction == FlexDirection::Row;
    let main_avail = if is_row {
        container.width
    } else {
        container.height
    }
    .saturating_sub(total_gap);

    let norm: Vec<f64> = ratios
        .iter()
        .map(|&r| {
            if r.is_finite() {
                f64::from(r.clamp(0.05, 0.95))
            } else {
                1.0
            }
        })
        .collect();
    let sum: f64 = norm.iter().sum();

    let mut out = Vec::with_capacity(n);
    let mut cursor = if is_row { container.x } else { container.y };
    let mut used = 0u32;

    for (i, weight) in norm.iter().enumerate() {
        let span = if i + 1 == n {
            main_avail.saturating_sub(used)
        } else {
            ((f64::from(main_avail) * weight) / sum).floor().max(0.0) as u32
        }
        .min(main_avail.saturating_sub(used));
        used = used.saturating_add(span);

        let rect = if is_row {
            Rect::new(cursor, container.y, span, container.height)
        } else {
            Rect::new(container.x, cursor, container.width, span)
        };
        out.push(rect);
        cursor = cursor.saturating_add(span.saturating_add(gap_px) as i32);
    }
    out
}
