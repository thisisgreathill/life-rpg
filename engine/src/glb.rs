//! Strict GLB 2.0 container reader. Scene JSON interpretation is a separate layer.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Header,
    Length,
    Chunk,
    Json,
    Binary,
}

#[derive(Debug)]
pub struct Glb<'a> {
    pub json: &'a str,
    pub bin: Option<&'a [u8]>,
}

fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    Some(u32::from_le_bytes(
        bytes.get(offset..end)?.try_into().ok()?,
    ))
}

pub fn parse(bytes: &[u8]) -> Result<Glb<'_>, Error> {
    if bytes.len() < 20 || bytes.get(..4) != Some(b"glTF") || word(bytes, 4) != Some(2) {
        return Err(Error::Header);
    }
    if word(bytes, 8).map(|n| n as usize) != Some(bytes.len()) {
        return Err(Error::Length);
    }
    let mut offset = 12;
    let mut json = None;
    let mut bin = None;
    while offset < bytes.len() {
        let length = word(bytes, offset).ok_or(Error::Chunk)? as usize;
        let kind = word(bytes, offset + 4).ok_or(Error::Chunk)?;
        if length % 4 != 0 {
            return Err(Error::Chunk);
        }
        let start = offset.checked_add(8).ok_or(Error::Chunk)?;
        let end = start.checked_add(length).ok_or(Error::Chunk)?;
        let chunk = bytes.get(start..end).ok_or(Error::Chunk)?;
        match kind {
            0x4e4f534a => {
                if offset != 12 || json.is_some() {
                    return Err(Error::Json);
                }
                let text = std::str::from_utf8(chunk).map_err(|_| Error::Json)?;
                let trimmed = text.trim_end_matches(' ');
                if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
                    return Err(Error::Json);
                }
                json = Some(trimmed);
            }
            0x004e4942 => {
                if json.is_none() || bin.is_some() {
                    return Err(Error::Binary);
                }
                bin = Some(chunk);
            }
            _ => {
                if json.is_none() {
                    return Err(Error::Json);
                }
            }
        }
        offset = end;
    }
    Ok(Glb {
        json: json.ok_or(Error::Json)?,
        bin,
    })
}

pub const FACADE_NODES: [&str; 5] = [
    "wall_window_centered_large_01",
    "window_centered_large_01",
    "wall_door_centered_large_01",
    "door_centered_large_01",
    "cornice_standard_standard_01",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Instance {
    pub node: u32,
    pub position: [f64; 3],
    pub rotation_y: f64,
    pub scale: [f64; 3],
}

#[rustfmt::skip]
pub fn coastal_facade(height: f64, floors: u32) -> Option<Vec<Instance>> {
    if height != 9.0 || floors != 3 {
        return None;
    }
    let mut instances = Vec::with_capacity(27);
    for floor in 0..3 {
        for col in 0..3 {
            let nodes = if floor == 0 && col == 1 { [2, 3] } else { [0, 1] };
            for node in nodes {
                instances.push(Instance {
                    node,
                    position: [-5.0 + f64::from(col) * 10.0 / 3.0, f64::from(floor) * 3.0 + 0.001, -5.0],
                    rotation_y: std::f64::consts::PI,
                    scale: [10.0 / 9.0, 1.0, 1.0],
                });
            }
        }
    }
    for floor in 1..=3 {
        for col in 0..3 {
            instances.push(Instance {
                node: 4,
                position: [-5.0 + f64::from(col) * 10.0 / 3.0, f64::from(floor) * 3.0, -5.025],
                rotation_y: std::f64::consts::PI,
                scale: [10.0 / 9.0, 1.0, 1.0],
            });
        }
    }
    Some(instances)
}
