/// Fraction of this tick spent in air before reaching a water surface.
/// Visit crossed cells in travel order, even if neither endpoint is wet.
pub(super) fn first_contact(
    start: [f64; 3],
    delta: [f64; 3],
    mut water_height: impl FnMut([i32; 3]) -> Option<f64>,
) -> Option<f64> {
    let mut cell = start.map(|p| p.floor() as i32);
    let step = delta.map(|d| if d < 0.0 { -1 } else { 1 });
    let interval = delta.map(|d| d.abs().recip());
    let mut next = [f64::INFINITY; 3];
    for axis in 0..3 {
        if delta[axis] != 0.0 {
            let face = f64::from(cell[axis]) + if step[axis] > 0 { 1.0 } else { 0.0 };
            next[axis] = (face - start[axis]) / delta[axis];
        }
    }

    let mut enter = 0.0;
    // Bound work for malformed or plugin-supplied velocities.
    for _ in 0..64 {
        let exit = next[0].min(next[1]).min(next[2]).min(1.0);
        if exit > enter
            && let Some(height) = water_height(cell)
            && height > 0.0
        {
            let surface = f64::from(cell[1]) + height;
            if start[1] + delta[1] * enter <= surface {
                return Some(enter);
            }
            if delta[1] < 0.0 && start[1] + delta[1] * exit < surface {
                return Some((surface - start[1]) / delta[1]);
            }
        }
        if exit >= 1.0 {
            break;
        }
        for axis in 0..3 {
            if next[axis] <= exit {
                cell[axis] = cell[axis].saturating_add(step[axis]);
                next[axis] += interval[axis];
            }
        }
        enter = exit;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::first_contact;

    #[test]
    fn crosses_shallow_water_between_dry_endpoints() {
        let contact = first_contact([0.5, 2.0, 0.5], [0.0, -3.0, 0.0], |cell| {
            (cell[1] == 0).then_some(0.5)
        });
        assert_eq!(contact, Some(0.5));
    }

    #[test]
    fn surface_height_and_negative_coordinates() {
        let water = |cell: [i32; 3]| (cell[0] == -2).then_some(0.5);
        assert_eq!(
            first_contact([0.0, 0.8, 0.5], [-4.0, 0.0, 0.0], water),
            None
        );
        assert_eq!(
            first_contact([0.0, 0.2, 0.5], [-4.0, 0.0, 0.0], water),
            Some(0.25)
        );
        assert_eq!(first_contact([-1.2, 0.2, 0.5], [0.0; 3], water), Some(0.0));
    }
}
