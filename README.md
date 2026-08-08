# charge-thermal-budget

What a fanless charger can sustain, as opposed to what is printed on it.

```toml
[dependencies]
charge-thermal-budget = "0.1"
```

```rust
use charge_thermal_budget::*;

let area = brick_area_m2(60.0, 45.0, 30.0);
waste_heat_watts(65.0, 0.93);            // heat from losses, not from output
steady_rise_k(65.0, 0.93, area);         // how hot it settles above ambient
sustainable_watts(area, 0.93, 35.0);     // ...in a 35 °C room
```

## Two different numbers

The rating is a peak. What a charger holds indefinitely is fixed by an equation
about heat leaving a plastic box: generation must equal dissipation, and a sealed
fanless enclosure dissipates only through its own skin.

The gap widens as chargers shrink. Halve every dimension and volume drops eight
times while surface area drops four — so the compact unit has proportionally more
skin per gram, but far less of it in absolute terms. Sustained output tracks area,
so the smaller case sustains roughly a quarter of what the larger one does.

## Efficiency is a thermal specification

It is easy to read 94 % versus 88 % as a six percent difference. It is not. At
65 W output those figures mean 4.1 W and 8.9 W of heat — the second design has
more than twice the thermal problem while delivering identical power. That single
ratio is most of what separates a modern wide-bandgap converter from an older
silicon one, and it shows up as case temperature rather than as anything on the
label.

## Ambient is part of the specification

Touchable plastic is commonly capped near 70 °C. In a 10 °C room that leaves a
60 K budget; in a 35 °C room it leaves 35 K, and the sustainable output falls with
it. A charger that never throttles in a temperate office can throttle routinely
in a hot climate — same hardware, different equation.

## Simplifications

Natural convection only, no forced airflow. A single lumped surface temperature,
where a real enclosure has hot spots above the transformer. No radiative term,
which is small but not zero at these temperatures. Treat outputs as the shape of
the constraint, not as a substitute for measuring a specific unit.

## Licence

MIT
