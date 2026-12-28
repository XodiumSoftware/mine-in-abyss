//! Drop-table records and deterministic selection for custom creatures.

/// An item referenced by a creature's drop table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DropItem {
    /// A custom item's catalogue name.
    Custom(&'static str),
    /// A vanilla item's registry key.
    Vanilla(&'static str),
}

/// One independent row of a creature's drop table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DropSpec {
    /// The item this row produces.
    pub(crate) item: DropItem,
    /// The chance in basis points, from 0 through 10,000.
    pub(crate) chance_bp: u16,
    /// The inclusive minimum stack count.
    pub(crate) min_count: u8,
    /// The inclusive maximum stack count.
    pub(crate) max_count: u8,
}

impl DropSpec {
    /// Defines a custom-item drop row.
    pub(crate) const fn custom(
        name: &'static str,
        chance_bp: u16,
        min_count: u8,
        max_count: u8,
    ) -> Self {
        Self {
            item: DropItem::Custom(name),
            chance_bp,
            min_count,
            max_count,
        }
    }

    /// Defines a vanilla-item drop row.
    pub(crate) const fn vanilla(
        registry_key: &'static str,
        chance_bp: u16,
        min_count: u8,
        max_count: u8,
    ) -> Self {
        Self {
            item: DropItem::Vanilla(registry_key),
            chance_bp,
            min_count,
            max_count,
        }
    }
}

/// A drop selected by the planner, ready to become a stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlannedDrop {
    /// The item to construct.
    pub(crate) item: DropItem,
    /// The stack size to construct.
    pub(crate) count: u8,
}

/// Selects each row independently using a deterministic seed.
pub(crate) fn plan_drops(drops: &[DropSpec], seed: u64) -> Vec<PlannedDrop> {
    let mut rng = SplitMix64(seed);
    drops
        .iter()
        .filter_map(|spec| {
            if rng.next_below(10_000) >= u64::from(spec.chance_bp) {
                return None;
            }

            let range = u64::from(spec.max_count.saturating_sub(spec.min_count)) + 1;
            let count = spec.min_count + u8::try_from(rng.next_below(range)).unwrap_or(0);
            (count > 0).then_some(PlannedDrop {
                item: spec.item,
                count,
            })
        })
        .collect()
}

/// `SplitMix64` state used to derive independent chance and count draws.
struct SplitMix64(u64);

impl SplitMix64 {
    /// Returns the next value in the `SplitMix64` sequence.
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// Returns a value below `upper` without modulo bias.
    fn next_below(&mut self, upper: u64) -> u64 {
        if upper == 0 {
            return 0;
        }

        let threshold = upper.wrapping_neg() % upper;
        loop {
            let value = self.next_u64();
            if value >= threshold {
                return value % upper;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DropItem, DropSpec, plan_drops};
    use crate::entities::mobs::hostile::orb_piercer::OrbPiercer;

    #[test]
    fn chance_boundaries_never_and_always_select() {
        let never = DropSpec::custom("test", 0, 1, 1);
        let always = DropSpec::custom("test", 10_000, 1, 1);

        assert_eq!(plan_drops(&[never], 42), Vec::new());
        assert_eq!(plan_drops(&[always], 42).len(), 1);
    }

    #[test]
    fn count_selection_is_inclusive() {
        let drop = DropSpec::vanilla("bone", 10_000, 1, 2);
        let counts: Vec<_> = (0..100)
            .map(|seed| plan_drops(&[drop], seed)[0].count)
            .collect();

        assert!(counts.contains(&1));
        assert!(counts.contains(&2));
        assert!(counts.into_iter().all(|count| count <= 2));
    }

    #[test]
    fn zero_count_drops_are_omitted() {
        let drop = DropSpec::vanilla("bone", 10_000, 0, 0);
        assert_eq!(plan_drops(&[drop], 42), Vec::new());
    }

    #[test]
    fn orb_piercer_always_has_both_custom_drops() {
        let expected = [
            DropSpec::custom("orb piercer face fragments", 10_000, 1, 1),
            DropSpec::custom("orb piercer spike", 10_000, 2, 6),
        ];
        assert_eq!(OrbPiercer::DROPS, expected);

        let planned = plan_drops(OrbPiercer::DROPS, 42);

        assert_eq!(planned.len(), 2);
        assert_eq!(
            planned[0].item,
            DropItem::Custom("orb piercer face fragments")
        );
        assert_eq!(planned[0].count, 1);
        assert_eq!(planned[1].item, DropItem::Custom("orb piercer spike"));
        assert!((2..=6).contains(&planned[1].count));
    }
}
