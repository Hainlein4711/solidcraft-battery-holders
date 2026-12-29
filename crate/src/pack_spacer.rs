use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Pack Spacer";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell_type: String,
    pub columns: u32,
    pub rows: u32,
    pub spacing: f64,
    pub height: f64,
    pub clearance: f64,
    pub busbar_channel: bool,
}

fn cell_diameter(cell_type: &str) -> f64 {
    match cell_type {
        "21700" => 21.5,
        _ => 18.5,
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        cell_type: common::choice(params, "cell_type", "18650", &["18650", "21700"])?,
        columns: common::integer(params, "columns", 3, (1, 8))?,
        rows: common::integer(params, "rows", 2, (1, 6))?,
        spacing: common::number(params, "spacing", 2.0, (1.0, 6.0))?,
        height: common::number(params, "height", 10.0, (6.0, 25.0))?,
        clearance: common::number(params, "clearance", 0.3, (0.1, 0.8))?,
        busbar_channel: common::boolean(params, "busbar_channel", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let cell_d = cell_diameter(&r.cell_type);
    let bore_d = cell_d + 2.0 * r.clearance;
    let pitch = bore_d + r.spacing;
    let margin = r.spacing.max(2.0);

    let outer_x = f64::from(r.columns) * bore_d
        + f64::from(r.columns.saturating_sub(1)) * r.spacing
        + 2.0 * margin;
    let outer_y = f64::from(r.rows) * bore_d
        + f64::from(r.rows.saturating_sub(1)) * r.spacing
        + 2.0 * margin;

    let mut out = vec![common::block_step(
        0,
        true,
        BODY_NAME,
        &Block::new([x0, 0.0, 0.0], [x0 + outer_x, outer_y, r.height]),
        "new",
    )];

    for col in 0..r.columns {
        let cx = x0 + margin + bore_d * 0.5 + f64::from(col) * pitch;
        for row in 0..r.rows {
            let cy = margin + bore_d * 0.5 + f64::from(row) * pitch;
            out.push(common::cylinder_step(
                0,
                false,
                BODY_NAME,
                [cx, cy, -OVERRUN],
                bore_d,
                r.height + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    if r.busbar_channel {
        let ch_w = 8.0_f64.min(bore_d * 0.55);
        let ch_z0 = r.height - 2.2;
        if r.columns > 1 {
            let x_start = x0 + margin + bore_d * 0.5;
            let x_end = x0 + outer_x - margin - bore_d * 0.5;
            for row in 0..r.rows {
                let cy = margin + bore_d * 0.5 + f64::from(row) * pitch;
                out.push(common::block_step(
                    0,
                    false,
                    BODY_NAME,
                    &Block::new(
                        [x_start, cy - ch_w * 0.5, ch_z0],
                        [x_end, cy + ch_w * 0.5, r.height + OVERRUN],
                    ),
                    "cut",
                ));
            }
        }
        if r.rows > 1 {
            let y_start = margin + bore_d * 0.5;
            let y_end = outer_y - margin - bore_d * 0.5;
            for col in 0..r.columns {
                let cx = x0 + margin + bore_d * 0.5 + f64::from(col) * pitch;
                out.push(common::block_step(
                    0,
                    false,
                    BODY_NAME,
                    &Block::new(
                        [cx - ch_w * 0.5, y_start, ch_z0],
                        [cx + ch_w * 0.5, y_end, r.height + OVERRUN],
                    ),
                    "cut",
                ));
            }
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let bore_d = cell_diameter(&r.cell_type) + 2.0 * r.clearance;
    json!({
        "body": body,
        "cell_type": r.cell_type,
        "cells_total": r.columns * r.rows,
        "bore_diameter_mm": common::round(bore_d),
        "pitch_mm": common::round(bore_d + r.spacing),
        "print_orientation": "Print flat on Z = 0; print two matching frames for top and bottom of the pack.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacer_grid_math() {
        let r = request(&json!({"columns": 4, "rows": 3})).unwrap();
        let rep = reply(&r, "Pack Spacer");
        assert_eq!(rep["cells_total"], 12);
    }
}
