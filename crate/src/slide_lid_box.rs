use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BOX_NAME: &str = "Battery Box";
const LID_NAME: &str = "Battery Box Lid";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell_type: String,
    pub cell_count: u32,
    pub wall: f64,
    pub clearance: f64,
    pub slide_switch: bool,
    pub wire_hole: f64,
}

fn inner_dims(cell_type: &str, count: u32, clearance: f64) -> (f64, f64, f64, u32) {
    match cell_type {
        "9v" => (
            48.5 + 2.0 * clearance + 4.0,
            26.5 + 2.0 * clearance,
            17.5 + 2.0 * clearance,
            1,
        ),
        "21700" => {
            let d = 21.5 + 2.0 * clearance;
            (70.2 + 2.0 * clearance + 4.0, f64::from(count) * d + f64::from(count - 1) * 1.2, d, count)
        }
        "18650" => {
            let d = 18.5 + 2.0 * clearance;
            (65.2 + 2.0 * clearance + 4.0, f64::from(count) * d + f64::from(count - 1) * 1.2, d, count)
        }
        "aa" => {
            let d = 14.5 + 2.0 * clearance;
            (50.5 + 2.0 * clearance + 3.0, f64::from(count) * d + f64::from(count - 1) * 1.0, d, count)
        }
        _ => {
            // aaa
            let d = 10.5 + 2.0 * clearance;
            (44.5 + 2.0 * clearance + 3.0, f64::from(count) * d + f64::from(count - 1) * 1.0, d, count)
        }
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        cell_type: common::choice(
            params,
            "cell_type",
            "aaa",
            &["aaa", "aa", "18650", "21700", "9v"],
        )?,
        cell_count: common::integer(params, "cell_count", 4, (1, 4))?,
        wall: common::number(params, "wall", 2.0, (1.6, 5.0))?,
        clearance: common::number(params, "clearance", 0.25, (0.1, 0.6))?,
        slide_switch: common::boolean(params, "slide_switch", true)?,
        wire_hole: common::number(params, "wire_hole", 3.0, (0.0, 8.0))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let (inner_x, inner_y, inner_z, eff_count) =
        inner_dims(&r.cell_type, r.cell_count, r.clearance);
    let wall = r.wall;
    let lid_t = 2.0;
    let groove_depth = (wall * 0.45).min(1.1);
    let outer_x = inner_x + 2.0 * wall;
    let outer_y = inner_y + 2.0 * wall;
    let outer_z = wall + inner_z + lid_t + 1.0;

    let mut out = vec![common::block_step(
        0,
        true,
        BOX_NAME,
        &Block::new([x0, 0.0, 0.0], [x0 + outer_x, outer_y, outer_z]),
        "new",
    )];

    // Main cavity
    out.push(common::block_step(
        0,
        false,
        BOX_NAME,
        &Block::new(
            [x0 + wall, wall, wall],
            [x0 + wall + inner_x, wall + inner_y, outer_z + OVERRUN],
        ),
        "cut",
    ));

    // Slide-lid grooves on -Y/+Y walls + open -X entry slot
    let groove_z0 = outer_z - lid_t - 0.2;
    out.push(common::block_step(
        0,
        false,
        BOX_NAME,
        &Block::new(
            [x0 - OVERRUN, wall - groove_depth, groove_z0],
            [
                x0 + wall + inner_x + groove_depth,
                wall + inner_y + groove_depth,
                outer_z + OVERRUN,
            ],
        ),
        "cut",
    ));

    // Internal cell dividers
    if eff_count > 1 {
        let cell_pitch = inner_y / f64::from(eff_count);
        let div_h = inner_z * 0.55;
        for i in 1..eff_count {
            let dy = wall + f64::from(i) * cell_pitch;
            out.push(common::block_step(
                0,
                false,
                BOX_NAME,
                &Block::new(
                    [x0 + wall - 0.2, dy - 0.6, wall - 0.2],
                    [x0 + wall + inner_x + 0.2, dy + 0.6, wall + div_h],
                ),
                "join",
            ));
        }
    }

    // Optional SS12D00 slide switch cutout on +X end wall
    if r.slide_switch {
        let sw_w = 8.8;
        let sw_h = 4.6;
        let sw_y = outer_y * 0.5 - sw_w * 0.5;
        let sw_z = wall + (inner_z - sw_h) * 0.5;
        out.push(common::block_step(
            0,
            false,
            BOX_NAME,
            &Block::new(
                [x0 + outer_x - wall - OVERRUN, sw_y, sw_z],
                [x0 + outer_x + OVERRUN, sw_y + sw_w, sw_z + sw_h],
            ),
            "cut",
        ));
    }

    // Optional wire exit hole on +X end wall
    if r.wire_hole > 0.0 {
        let hy = if r.slide_switch {
            wall + 4.0
        } else {
            outer_y * 0.5
        };
        let hz = wall + r.wire_hole * 0.5 + 1.5;
        out.push(common::cylinder_step(
            0,
            false,
            BOX_NAME,
            [x0 + outer_x - wall - OVERRUN, hy, hz],
            r.wire_hole,
            wall + 2.0 * OVERRUN,
            Some([1.0, 0.0, 0.0]),
            "cut",
        ));
    }

    // Separate Slide Lid placed beside the box at y = outer_y + 10.0
    let lid_y0 = outer_y + 10.0;
    let lid_w = inner_y + 2.0 * (groove_depth - r.clearance);
    let lid_len = wall + inner_x + groove_depth - r.clearance;
    out.push(common::block_step(
        1,
        true,
        LID_NAME,
        &Block::new([x0, lid_y0, 0.0], [x0 + lid_len, lid_y0 + lid_w, lid_t]),
        "new",
    ));

    // Thumb grip ribs on top of the lid
    let rib_y0 = lid_y0 + lid_w * 0.25;
    let rib_y1 = lid_y0 + lid_w * 0.75;
    for i in 0..3 {
        let rx = x0 + 5.0 + f64::from(i) * 3.2;
        out.push(common::block_step(
            1,
            false,
            LID_NAME,
            &Block::new([rx, rib_y0, lid_t - 0.1], [rx + 1.4, rib_y1, lid_t + 0.8]),
            "join",
        ));
    }

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    let (_, _, _, eff_count) = inner_dims(&r.cell_type, r.cell_count, r.clearance);
    json!({
        "bodies": names,
        "cell_type": r.cell_type,
        "cell_count": eff_count,
        "slide_switch": r.slide_switch,
        "wire_hole_mm": r.wire_hole,
        "print_orientation": "Print both box and lid flat on Z = 0; slide lid in from the open end.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_two_bodies() {
        let r = request(&json!({})).unwrap();
        let s = steps(&r, 0.0);
        let creates_count = s.iter().filter(|st| st.creates).count();
        assert_eq!(creates_count, 2);
    }

    #[test]
    fn clamps_9v_count_in_reply() {
        let r = request(&json!({"cell_type": "9v", "cell_count": 4})).unwrap();
        let rep = reply(&r, &["Box".into(), "Lid".into()]);
        assert_eq!(rep["cell_count"], 1);
    }
}
