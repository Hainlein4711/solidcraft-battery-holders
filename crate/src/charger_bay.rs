use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Charger Bay";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub cell_type: String,
    pub protected: bool,
    pub charger_module: String,
    pub wall: f64,
    pub clearance: f64,
    pub mount_ears: bool,
}

fn cell_dims(cell_type: &str) -> (f64, f64) {
    match cell_type {
        "21700" => (21.5, 70.2),
        _ => (18.5, 65.2),
    }
}

fn module_dims(module: &str) -> (f64, f64, f64) {
    match module {
        "bms-1s" => (28.0, 10.0, 5.5),
        _ => (26.2, 17.2, 6.5), // tp4056-usbc
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        cell_type: common::choice(params, "cell_type", "18650", &["18650", "21700"])?,
        protected: common::boolean(params, "protected", false)?,
        charger_module: common::choice(
            params,
            "charger_module",
            "tp4056-usbc",
            &["tp4056-usbc", "bms-1s"],
        )?,
        wall: common::number(params, "wall", 2.2, (1.8, 5.0))?,
        clearance: common::number(params, "clearance", 0.35, (0.15, 0.8))?,
        mount_ears: common::boolean(params, "mount_ears", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let (cell_d, base_len) = cell_dims(&r.cell_type);
    let cell_len = base_len + if r.protected { 4.0 } else { 0.0 };
    let bay_d = cell_d + 2.0 * r.clearance;
    let bay_len = cell_len + 2.0 * r.clearance;

    let (pcb_l, pcb_w, pcb_h) = module_dims(&r.charger_module);
    let pcb_pocket_l = pcb_l + 2.0 * r.clearance;
    let pcb_pocket_w = pcb_w + 2.0 * r.clearance;

    let wall = r.wall;
    let outer_x = bay_len + 2.0 * wall;
    let cell_cy = wall + bay_d * 0.5;
    let pcb_y0 = wall + bay_d + wall;
    let outer_y = pcb_y0 + pcb_pocket_w + wall;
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
        let ear_len = 14.0;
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

    // Cylindrical cell bay
    let cz = wall + bay_d * 0.5;
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [x0 + wall, cell_cy, cz],
        bay_d,
        bay_len,
        Some([1.0, 0.0, 0.0]),
        "cut",
    ));
    let top_half = bay_d * 0.46;
    out.push(common::block_step(
        0,
        false,
        BODY_NAME,
        &Block::new(
            [x0 + wall, cell_cy - top_half, cz],
            [x0 + wall + bay_len, cell_cy + top_half, outer_z + OVERRUN],
        ),
        "cut",
    ));

    // Cell contact slots + floor eject slot
    for (wx0, wx1) in [
        (x0 - OVERRUN, x0 + wall + OVERRUN),
        (x0 + outer_x - wall - OVERRUN, x0 + outer_x + OVERRUN),
    ] {
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new([wx0, cell_cy - 2.0, wall], [wx1, cell_cy + 2.0, outer_z + OVERRUN]),
            "cut",
        ));
    }
    let ej_len = 20.0;
    let ej_x0 = x0 + outer_x * 0.5 - ej_len * 0.5;
    out.push(common::block_step(
        0,
        false,
        BODY_NAME,
        &Block::new(
            [ej_x0, cell_cy - 4.5, -OVERRUN],
            [ej_x0 + ej_len, cell_cy + 4.5, wall + OVERRUN],
        ),
        "cut",
    ));

    // Charger PCB pocket (positioned at +X end so USB-C port faces +X wall)
    let pcb_x0 = x0 + outer_x - wall - pcb_pocket_l;
    let pcb_z0 = (outer_z - pcb_h).max(wall);
    out.push(common::block_step(
        0,
        false,
        BODY_NAME,
        &Block::new(
            [pcb_x0, pcb_y0, pcb_z0],
            [pcb_x0 + pcb_pocket_l, pcb_y0 + pcb_pocket_w, outer_z + OVERRUN],
        ),
        "cut",
    ));

    // USB-C port cutout in +X wall for TP4056
    if r.charger_module == "tp4056-usbc" {
        let port_w = 9.6;
        let port_h = 4.0;
        let py = pcb_y0 + pcb_pocket_w * 0.5 - port_w * 0.5;
        let pz = pcb_z0 + 1.2;
        out.push(common::block_step(
            0,
            false,
            BODY_NAME,
            &Block::new(
                [x0 + outer_x - wall - OVERRUN, py, pz],
                [x0 + outer_x + OVERRUN, py + port_w, pz + port_h],
            ),
            "cut",
        ));
    }

    // Wire pass-through slot between cell bay and PCB pocket
    out.push(common::block_step(
        0,
        false,
        BODY_NAME,
        &Block::new(
            [pcb_x0 + 2.0, wall + bay_d - OVERRUN, pcb_z0],
            [pcb_x0 + 7.0, pcb_y0 + OVERRUN, outer_z + OVERRUN],
        ),
        "cut",
    ));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "cell_type": r.cell_type,
        "charger_module": r.charger_module,
        "print_orientation": "Print flat on Z = 0 with no supports.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charger_bay_defaults() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.charger_module, "tp4056-usbc");
        assert!(steps(&r, 0.0).len() >= 9);
    }
}
