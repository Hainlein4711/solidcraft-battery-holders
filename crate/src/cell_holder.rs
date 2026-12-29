use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Battery Holder";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell_type: String,
    pub protected: bool,
    pub cell_count: u32,
    pub wall: f64,
    pub clearance: f64,
    pub contact_style: String,
    pub eject_slot: bool,
    pub mount_ears: bool,
}

fn cell_dims(cell_type: &str) -> (f64, f64) {
    match cell_type {
        "21700" => (21.5, 70.2),
        "aa" => (14.5, 50.5),
        "aaa" => (10.5, 44.5),
        "18350" => (18.5, 35.2),
        _ => (18.5, 65.2),
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        cell_type: common::choice(
            params,
            "cell_type",
            "18650",
            &["18650", "21700", "aa", "aaa", "18350"],
        )?,
        protected: common::boolean(params, "protected", false)?,
        cell_count: common::integer(params, "cell_count", 2, (1, 6))?,
        wall: common::number(params, "wall", 2.4, (1.6, 6.0))?,
        clearance: common::number(params, "clearance", 0.4, (0.1, 1.2))?,
        contact_style: common::choice(
            params,
            "contact_style",
            "keystone-5209",
            &["keystone-5209", "wire-slot", "spring-tab"],
        )?,
        eject_slot: common::boolean(params, "eject_slot", true)?,
        mount_ears: common::boolean(params, "mount_ears", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let (cell_d, base_len) = cell_dims(&r.cell_type);
    let cell_len = base_len + if r.protected { 4.0 } else { 0.0 };
    let bay_d = cell_d + 2.0 * r.clearance;
    let bay_len = cell_len + 2.0 * r.clearance;

    let wall = r.wall;
    let outer_x = bay_len + 2.0 * wall;
    let outer_y = f64::from(r.cell_count) * bay_d + f64::from(r.cell_count + 1) * wall;
    let outer_z = wall + bay_d * 0.72;

    let mut out = vec![common::block_step(
        0,
        true,
        BODY_NAME,
        &Block::new([x0, 0.0, 0.0], [x0 + outer_x, outer_y, outer_z]),
        "new",
    )];

    if r.mount_ears {
        let ear_w = 8.0;
        let ear_len = 16.0_f64.min(outer_x * 0.4);
        let ear_z = wall.max(3.0);
        let ear_x0 = x0 + (outer_x - ear_len) * 0.5;
        for (y0, y1, hole_y) in [
            (-ear_w, 0.2, -ear_w * 0.5),
            (outer_y - 0.2, outer_y + ear_w, outer_y + ear_w * 0.5),
        ] {
            out.push(common::block_step(
                0,
                false,
                BODY_NAME,
                &Block::new([ear_x0, y0, 0.0], [ear_x0 + ear_len, y1, ear_z]),
                "join",
            ));
            out.push(common::cylinder_step(
                0,
                false,
                BODY_NAME,
                [x0 + outer_x * 0.5, hole_y, -OVERRUN],
                3.4,
                ear_z + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    let cz = wall + bay_d * 0.5;
    let pitch = bay_d + wall;
    for i in 0..r.cell_count {
        let cy = wall + bay_d * 0.5 + f64::from(i) * pitch;

        // Cylindrical cradle along X
        out.push(common::cylinder_step(
            0,
            false,
            BODY_NAME,
            [x0 + wall, cy, cz],
            bay_d,
            bay_len,
            Some([1.0, 0.0, 0.0]),
            "cut",
        ));

        // Top drop-in opening
        let top_half = bay_d * 0.46;
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [x0 + wall, cy - top_half, cz],
                [x0 + wall + bay_len, cy + top_half, outer_z + OVERRUN],
            ),
            "cut",
        ));

        // Contact / wire slots in both end walls
        match r.contact_style.as_str() {
            "keystone-5209" => {
                let slot_w = (bay_d * 0.52).min(9.0);
                let tab_w = 4.4;
                for (wx0, wx1) in [
                    (x0 - OVERRUN, x0 + wall + OVERRUN),
                    (x0 + outer_x - wall - OVERRUN, x0 + outer_x + OVERRUN),
                ] {
                    out.push(common::block_step(
                        0,
                        false,
                        BODY_NAME,
                        &Block::new(
                            [wx0, cy - tab_w * 0.5, -OVERRUN],
                            [wx1, cy + tab_w * 0.5, wall + 2.2],
                        ),
                        "cut",
                    ));
                    out.push(common::block_step(
                        0,
                        false,
                        BODY_NAME,
                        &Block::new(
                            [wx0, cy - slot_w * 0.5, wall + 2.0],
                            [wx1, cy + slot_w * 0.5, outer_z - 1.5],
                        ),
                        "cut",
                    ));
                }
            }
            "spring-tab" => {
                let slot_w = (bay_d * 0.55).min(8.5);
                for (wx0, wx1) in [
                    (x0 - OVERRUN, x0 + wall + OVERRUN),
                    (x0 + outer_x - wall - OVERRUN, x0 + outer_x + OVERRUN),
                ] {
                    out.push(common::block_step(
                        0,
                        false,
                        BODY_NAME,
                        &Block::new(
                            [wx0, cy - slot_w * 0.5, wall + 1.5],
                            [wx1, cy + slot_w * 0.5, outer_z + OVERRUN],
                        ),
                        "cut",
                    ));
                }
            }
            _ => {
                // wire-slot
                for (wx0, wx1) in [
                    (x0 - OVERRUN, x0 + wall + OVERRUN),
                    (x0 + outer_x - wall - OVERRUN, x0 + outer_x + OVERRUN),
                ] {
                    out.push(common::block_step(
                        0,
                        false,
                        BODY_NAME,
                        &Block::new(
                            [wx0, cy - 1.6, wall],
                            [wx1, cy + 1.6, outer_z + OVERRUN],
                        ),
                        "cut",
                    ));
                }
            }
        }

        if r.eject_slot {
            let slot_len = (bay_len * 0.42).min(22.0);
            let slot_w = (bay_d * 0.5).min(10.0);
            let sx0 = x0 + outer_x * 0.5 - slot_len * 0.5;
            out.push(common::block_step(
                0,
                false,
                BODY_NAME,
                &Block::new(
                    [sx0, cy - slot_w * 0.5, -OVERRUN],
                    [sx0 + slot_len, cy + slot_w * 0.5, wall + OVERRUN],
                ),
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let (cell_d, base_len) = cell_dims(&r.cell_type);
    let cell_len = base_len + if r.protected { 4.0 } else { 0.0 };
    json!({
        "body": body,
        "cell_type": r.cell_type,
        "cell_count": r.cell_count,
        "protected": r.protected,
        "bay_diameter_mm": common::round(cell_d + 2.0 * r.clearance),
        "bay_length_mm": common::round(cell_len + 2.0 * r.clearance),
        "contact_style": r.contact_style,
        "print_orientation": "Print flat on its base (Z = 0) with no supports.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_bounds() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.cell_type, "18650");
        assert_eq!(r.cell_count, 2);
        assert!(request(&json!({"wall": 1.0})).is_err());
        assert!(request(&json!({"cell_count": 7})).is_err());
    }

    #[test]
    fn generates_steps_with_mount_ears() {
        let r = request(&json!({"cell_type": "aa", "cell_count": 3})).unwrap();
        let s = steps(&r, 0.0);
        assert!(s[0].creates);
        assert!(s.len() > 10);
    }
}
