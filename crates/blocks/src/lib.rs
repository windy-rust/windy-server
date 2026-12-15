#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockStateId(pub u32);

impl BlockStateId {
    pub const AIR: Self = Self(0);
    pub const STONE: Self = Self(1);
    pub const GRASS_BLOCK: Self = Self(9);
    pub const DIRT: Self = Self(10);
    pub const COBBLESTONE: Self = Self(14);
    pub const OAK_PLANKS: Self = Self(15);
    pub const BEDROCK: Self = Self(85);
    pub const GLASS: Self = Self(159);

    #[inline]
    pub const fn is_air(self) -> bool {
        self.0 == 0
    }

    pub const fn from_hotbar_slot(slot: u8) -> Self {
        match slot {
            0 => Self::GRASS_BLOCK,
            1 => Self::DIRT,
            2 => Self::STONE,
            3 => Self::COBBLESTONE,
            4 => Self::OAK_PLANKS,
            5 => Self::GLASS,
            _ => Self::STONE,
        }
    }
}
