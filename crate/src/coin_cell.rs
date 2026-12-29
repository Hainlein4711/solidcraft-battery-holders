use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Coin Cell Holder";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell_type: String,
    pub wall: f64,
    pub clearance: f64,
    pub mount_holes: bool,
    pub contact_slots: bool,
}

fn coin_dims(cell_type: &str) -> (f64, f64) {
    match cell_type {
        "cr2025" => (20.0, 2.5),
        "cr2016" => (20.0, 1.6),
        "cr2450" => (24.5, 5.0),
        _ => (20.0, 3.2), // cr2032
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        cell_type: common::choice(
            params,
            "cell_type",
            "cr2032",
            &["cr2032", "cr2025", "cr2016", "cr2450"],
        )?,
        wall: common::number(params, "wall", 2.0, (1.4, 4.0))?,
        clearance: common::number(params, "clearance", 0.25, (0.1, 0.6))?,
        mount_holes: common::boolean(params, "mount_holes", true)?,
        contact_slots: common::boolean(params, "contact_slots", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let (coin_d, coin_h) = coin_dims(&r.cell_type);
    let pocket_d = coin_d + 2.0 * r.clearance;
    let pocket_h = coin_h + 0.4;
    let outer_d = pocket_d + 2.0 * r.wall;
    let outer_h = r.wall + pocket_h + 1.0;

    let cx = x0 + outer_d * 0.5;
    let cy = outer_d * 0.5;

    let mut out = vec![common::cylinder_step(
        0,
        true,
        BODY_NAME,
        [cx, cy, 0.0],
        outer_d,
        outer_h,
        None,
        "new",
    )];

    if r.mount_holes {
        let ear_span = outer_d + 13.0;
        let ear_w = 8.0;
        let ear_z = r.wall.max(2.4);
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::centred(cx, cy, ear_w, ear_span, 0.0, ear_z),
            "join",
        ));
        let hole_off = outer_d * 0.5 + 3.2;
        for hy in [cy - hole_off, cy + hole_off] {
            out.push(common::cylinder_step(
                0,
                false,
                BODY_NAME,
                [cx, hy, -OVERRUN],
                2.8,
                ear_z + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    // Coin pocket
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, r.wall],
        pocket_d,
        pocket_h + 1.0 + OVERRUN,
        None,
        "cut",
    ));

    // Front thumb push-out slot (-X side)
    let slot_w = pocket_d * 0.52;
    out.push(common::block_step(
        0,
        false,
        BODY_NAME,
        &Block::new(
            [x0 - OVERRUN, cy - slot_w * 0.5, r.wall],
            [cx, cy + slot_w * 0.5, outer_h + OVERRUN],
        ),
        "cut",
    ));

    if r.contact_slots {
        // Bottom negative wire/tab slot
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [cx - 3.0, cy - 2.0, -OVERRUN],
                [cx + 6.0, cy + 2.0, r.wall + OVERRUN],
            ),
            "cut",
        ));
        // Rear (+X) positive tab slot
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [cx + pocket_d * 0.35, cy - 2.2, r.wall + 0.6],
                [x0 + outer_d + OVERRUN, cy + 2.2, outer_h + OVERRUN],
            ),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let (coin_d, coin_h) = coin_dims(&r.cell_type);
    json!({
        "body": body,
        "cell_type": r.cell_type,
        "pocket_diameter_mm": common::round(coin_d + 2.0 * r.clearance),
        "pocket_depth_mm": common::round(coin_h + 0.4),
        "print_orientation": "Print flat on Z = 0 with no supports.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_defaults_and_error() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.cell_type, "cr2032");
        assert!(request(&json!({"cell_type": "cr9999"})).is_err());
    }
}
