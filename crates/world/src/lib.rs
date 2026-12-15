use std::collections::HashMap;

pub const CHUNK_WIDTH: usize = 16;
pub const SECTION_HEIGHT: usize = 16;
pub const WORLD_MIN_Y: i32 = -64;
pub const WORLD_HEIGHT: usize = 384;
pub const WORLD_MAX_Y: i32 = WORLD_MIN_Y + WORLD_HEIGHT as i32 - 1;
const SECTION_COUNT: usize = WORLD_HEIGHT / SECTION_HEIGHT;
const SECTION_VOLUME: usize = CHUNK_WIDTH * CHUNK_WIDTH * SECTION_HEIGHT;
pub type BlockState = u32;
pub const AIR: BlockState = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn from_block(x: i32, z: i32) -> (Self, u8, u8) {
        let chunk_x = x.div_euclid(CHUNK_WIDTH as i32);
        let chunk_z = z.div_euclid(CHUNK_WIDTH as i32);
        (
            Self {
                x: chunk_x,
                z: chunk_z,
            },
            x.rem_euclid(CHUNK_WIDTH as i32) as u8,
            z.rem_euclid(CHUNK_WIDTH as i32) as u8,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldError {
    HeightOutOfBounds,
    LocalCoordinateOutOfBounds,
}

#[derive(Clone, Debug)]
pub struct Chunk {
    sections: Vec<Option<Box<[BlockState; SECTION_VOLUME]>>>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self {
            sections: vec![None; SECTION_COUNT],
        }
    }
}

impl Chunk {
    pub fn block(&self, x: u8, y: i32, z: u8) -> Result<BlockState, WorldError> {
        let index = Self::index(x, y, z)?;
        let section_index = index / SECTION_VOLUME;
        let Some(section) = &self.sections[section_index] else {
            return Ok(AIR);
        };
        Ok(section[index % SECTION_VOLUME])
    }

    pub fn set_block(
        &mut self,
        x: u8,
        y: i32,
        z: u8,
        state: BlockState,
    ) -> Result<BlockState, WorldError> {
        let index = Self::index(x, y, z)?;
        let section_index = index / SECTION_VOLUME;
        if self.sections[section_index].is_none() {
            if state == AIR {
                return Ok(AIR);
            }
            self.sections[section_index] = Some(Box::new([AIR; SECTION_VOLUME]));
        }
        let section = self.sections[section_index]
            .as_mut()
            .ok_or(WorldError::HeightOutOfBounds)?;
        let block = &mut section[index % SECTION_VOLUME];
        let previous = *block;
        *block = state;
        Ok(previous)
    }

    fn index(x: u8, y: i32, z: u8) -> Result<usize, WorldError> {
        if x as usize >= CHUNK_WIDTH || z as usize >= CHUNK_WIDTH {
            return Err(WorldError::LocalCoordinateOutOfBounds);
        }
        if !(WORLD_MIN_Y..=WORLD_MAX_Y).contains(&y) {
            return Err(WorldError::HeightOutOfBounds);
        }
        let relative_y = (y - WORLD_MIN_Y) as usize;
        let section_y = relative_y / SECTION_HEIGHT;
        let local_y = relative_y % SECTION_HEIGHT;
        Ok(section_y * SECTION_VOLUME
            + local_y * CHUNK_WIDTH * CHUNK_WIDTH
            + z as usize * CHUNK_WIDTH
            + x as usize)
    }
}

#[derive(Default)]
pub struct World {
    chunks: HashMap<ChunkPos, Chunk>,
}

impl World {
    pub fn block(&self, x: i32, y: i32, z: i32) -> Result<BlockState, WorldError> {
        let (position, local_x, local_z) = ChunkPos::from_block(x, z);
        match self.chunks.get(&position) {
            Some(chunk) => chunk.block(local_x, y, local_z),
            None if (WORLD_MIN_Y..=WORLD_MAX_Y).contains(&y) => Ok(AIR),
            None => Err(WorldError::HeightOutOfBounds),
        }
    }

    pub fn set_block(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        state: BlockState,
    ) -> Result<BlockState, WorldError> {
        let (position, local_x, local_z) = ChunkPos::from_block(x, z);
        if state == AIR && !self.chunks.contains_key(&position) {
            if !(WORLD_MIN_Y..=WORLD_MAX_Y).contains(&y) {
                return Err(WorldError::HeightOutOfBounds);
            }
            return Ok(AIR);
        }
        self.chunks
            .entry(position)
            .or_default()
            .set_block(local_x, y, local_z, state)
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_allocates_sections_on_first_non_air_block() {
        let mut chunk = Chunk::default();
        assert_eq!(chunk.block(3, -64, 5), Ok(AIR));
        assert_eq!(chunk.set_block(3, -64, 5, 42), Ok(AIR));
        assert_eq!(chunk.block(3, -64, 5), Ok(42));
        assert_eq!(chunk.set_block(3, -64, 5, 0), Ok(42));
        assert_eq!(chunk.block(3, -64, 5), Ok(AIR));
        assert_eq!(chunk.block(3, -48, 5), Ok(AIR));
    }

    #[test]
    fn world_maps_negative_coordinates_to_correct_chunk() {
        let (position, local_x, local_z) = ChunkPos::from_block(-1, -17);
        assert_eq!(position, ChunkPos { x: -1, z: -2 });
        assert_eq!((local_x, local_z), (15, 15));

        let mut world = World::default();
        assert_eq!(world.set_block(-1, 319, -17, 7), Ok(AIR));
        assert_eq!(world.block(-1, 319, -17), Ok(7));
        assert_eq!(world.block(-1, 319, -16), Ok(AIR));
        assert_eq!(world.loaded_chunk_count(), 1);
    }

    #[test]
    fn world_rejects_invalid_height() {
        assert_eq!(
            Chunk::default().block(0, 320, 0),
            Err(WorldError::HeightOutOfBounds)
        );
        assert_eq!(
            Chunk::default().block(16, 0, 0),
            Err(WorldError::LocalCoordinateOutOfBounds)
        );
    }
}
