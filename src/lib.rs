//! Steady-state thermal limits of a fanless charger.
//!
//! A charger's rating is a peak figure. What it can hold indefinitely is decided
//! by a different equation entirely: heat generated must equal heat shed, and a
//! sealed plastic brick sheds heat only through its own surface.
//!
//! This matters because the two numbers diverge sharply as chargers get smaller.
//! Shrinking a case halves nothing linearly — volume falls with the cube of
//! length while surface area falls with the square, so a compact charger has
//! proportionally less skin to lose heat through than the bulky one it replaced.

use std::f64::consts::PI;

/// Natural-convection heat transfer coefficient for a vertical plastic surface
/// in still air, in watts per square metre per kelvin. Fanless enclosures sit
/// near the low end of the usual 5–10 range.
pub const NATURAL_CONVECTION_H: f64 = 6.0;

/// Surface area of a rectangular brick, in square metres, from millimetre dimensions.
pub fn brick_area_m2(l_mm: f64, w_mm: f64, h_mm: f64) -> f64 {
    let (l, w, h) = (l_mm / 1000.0, w_mm / 1000.0, h_mm / 1000.0);
    2.0 * (l * w + l * h + w * h)
}

/// Surface area of a cylindrical enclosure, in square metres.
pub fn cylinder_area_m2(diameter_mm: f64, length_mm: f64) -> f64 {
    let (d, l) = (diameter_mm / 1000.0, length_mm / 1000.0);
    PI * d * l + 2.0 * PI * (d / 2.0).powi(2)
}

/// Heat the enclosure can shed at a given temperature rise above ambient, in watts.
pub fn sheddable_watts(area_m2: f64, rise_k: f64) -> f64 {
    NATURAL_CONVECTION_H * area_m2 * rise_k
}

/// Heat produced at a given output, in watts, from conversion efficiency.
///
/// Note this is heat from *losses*, not from output. A 94 % efficient 65 W
/// charger dissipates about 4 W; an 88 % efficient one dissipates over 8 W —
/// twice the thermal problem for the same delivered power, which is most of
/// what separates a GaN design from an older silicon one.
pub fn waste_heat_watts(output_watts: f64, efficiency: f64) -> f64 {
    output_watts * (1.0 - efficiency) / efficiency
}

/// Steady-state temperature rise above ambient at a sustained output, in kelvin.
pub fn steady_rise_k(output_watts: f64, efficiency: f64, area_m2: f64) -> f64 {
    waste_heat_watts(output_watts, efficiency) / (NATURAL_CONVECTION_H * area_m2)
}

/// The highest output the enclosure can sustain indefinitely without exceeding
/// a chosen surface-temperature limit, in watts.
///
/// Consumer safety standards commonly cap touchable plastic around 70 °C, which
/// in a 35 °C Cairo summer leaves a 35 K budget — roughly half the 60 K budget
/// available in a 10 °C room. Sustained output is therefore a function of where
/// the charger is, not only of what it is.
pub fn sustainable_watts(area_m2: f64, efficiency: f64, max_rise_k: f64) -> f64 {
    let budget = sheddable_watts(area_m2, max_rise_k);
    budget * efficiency / (1.0 - efficiency)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn efficiency_matters_more_than_it_sounds() {
        // Six points of efficiency roughly doubles the heat to be shed.
        let good = waste_heat_watts(65.0, 0.94);
        let poor = waste_heat_watts(65.0, 0.88);
        assert!(poor > good * 1.9, "{good:.1} W vs {poor:.1} W");
    }

    #[test]
    fn shrinking_the_case_costs_sustained_output() {
        let bulky = brick_area_m2(70.0, 50.0, 30.0);
        let compact = brick_area_m2(50.0, 42.0, 28.0);
        let a = sustainable_watts(bulky, 0.93, 45.0);
        let b = sustainable_watts(compact, 0.93, 45.0);
        assert!(a > b, "larger case should sustain more: {a:.0} W vs {b:.0} W");
    }

    #[test]
    fn a_hot_room_is_a_smaller_charger() {
        // Same hardware, Cairo summer versus a cool room.
        let area = brick_area_m2(60.0, 45.0, 30.0);
        let cool = sustainable_watts(area, 0.93, 60.0);
        let hot = sustainable_watts(area, 0.93, 35.0);
        assert!(hot < cool * 0.7, "ambient should bite hard: {cool:.0} W vs {hot:.0} W");
    }

    #[test]
    fn the_square_cube_law_punishes_small_chargers() {
        // Halve every dimension: volume falls 8x, surface area only 4x. So the
        // small case has TWICE the area per unit of volume — it sheds better per
        // gram, yet worse in absolute terms, which is the whole squeeze.
        let big = brick_area_m2(80.0, 60.0, 40.0);
        let small = brick_area_m2(40.0, 30.0, 20.0);
        assert!((big / small - 4.0).abs() < 0.01, "area should scale with the square: {big} vs {small}");

        let vol_big: f64 = 80.0 * 60.0 * 40.0;
        let vol_small: f64 = 40.0 * 30.0 * 20.0;
        assert!((vol_big / vol_small - 8.0).abs() < 0.01, "volume should scale with the cube");

        // The consequence: the small case sustains a quarter of the output.
        let a = sustainable_watts(big, 0.93, 45.0);
        let b = sustainable_watts(small, 0.93, 45.0);
        assert!((a / b - 4.0).abs() < 0.05, "sustained output tracks area: {a:.0} W vs {b:.0} W");
    }

    #[test]
    fn equal_volume_shapes_shed_almost_equally() {
        // A tempting intuition is that shape matters a lot. Measured, it barely
        // does at equal volume: a cylinder and a squat brick of ~87 cm3 land
        // within a few percent. Area is what matters, and volume mostly sets it.
        let cyl = cylinder_area_m2(35.0, 90.0);
        let brick = brick_area_m2(55.0, 45.0, 35.0);
        let diff = (cyl - brick).abs() / brick;
        assert!(diff < 0.05, "shapes of equal volume differ by only {:.1}%", diff * 100.0);
    }
}
