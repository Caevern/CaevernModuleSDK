use crate::game::{game_get_tags, get_position, set_position};

#[derive(Clone, Copy)]
pub struct Object {
    object_id: usize,
}
impl Object {
    pub fn new(object_id: usize) -> Self {
        Self { object_id }
    }

    pub fn get_id(&self) -> usize {
        self.object_id
    }
    pub fn get_position(&self) -> (f32, f32, f32) {
        get_position(self.object_id)
    }
    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        set_position(self.object_id, x, y, z);
    }
    pub fn get_tags(&self) -> Vec<String> {
        unsafe {
            let required = game_get_tags(self.object_id as u32, 0, 0);

            if required == 0 {
                return Vec::new();
            }

            let mut buffer = vec![0u8; required as usize];

            let written = game_get_tags(
                self.object_id as u32,
                buffer.as_mut_ptr() as u32,
                buffer.len() as u32,
            );

            if written > buffer.len() as u32 {
                return Vec::new();
            }

            buffer.truncate(written as usize);

            let mut cursor = 0;
            let read_u32 = |buffer: &[u8], cursor: &mut usize| -> Option<u32> {
                let end = cursor.checked_add(4)?;
                let bytes: [u8; 4] = buffer.get(*cursor..end)?.try_into().ok()?;
                *cursor = end;
                Some(u32::from_le_bytes(bytes))
            };

            let Some(count) = read_u32(&buffer, &mut cursor) else {
                return Vec::new();
            };
            let mut tags = Vec::with_capacity(count as usize);

            for _ in 0..count {
                let Some(len) = read_u32(&buffer, &mut cursor) else {
                    return Vec::new();
                };

                let Some(end) = cursor.checked_add(len as usize) else {
                    return Vec::new();
                };

                let Some(bytes) = buffer.get(cursor..end) else {
                    return Vec::new();
                };

                let Ok(tag) = std::str::from_utf8(bytes) else {
                    return Vec::new();
                };

                tags.push(tag.to_owned());
                cursor = end;
            }

            tags
        }
    }
}
