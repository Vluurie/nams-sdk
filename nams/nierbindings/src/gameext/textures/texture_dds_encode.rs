#[derive(Clone, Copy, Debug)]
pub struct Description {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub mip_levels: u32,
    pub array_size: u32,
    pub is_cube: bool,
}

fn block(format: u32) -> Option<(u32, u32)> {
    match format {
        1..=4 => Some((1, 16)),
        5..=8 => Some((1, 12)),
        9..=18 => Some((1, 8)),
        23..=43 | 67 | 87..=93 => Some((1, 4)),
        48..=59 | 85..=86 => Some((1, 2)),
        60..=65 => Some((1, 1)),
        70..=72 | 79..=81 => Some((4, 8)),
        73..=78 | 82..=84 | 94..=99 => Some((4, 16)),
        _ => None,
    }
}

/// The row pitch in bytes and the row count of one `width` x `height` image in DXGI `format`, rows of 4x4 blocks for BC formats; an error for an unsupported format, a zero side or a side above 16384.
pub fn layout(width: u32, height: u32, format: u32) -> Result<(u32, u32), String> {
    let (edge, bytes) =
        block(format).ok_or_else(|| format!("unsupported DDS DXGI format {format}"))?;
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(String::from(
            "DDS dimensions are outside the 2D texture limits",
        ));
    }
    let pitch = width
        .div_ceil(edge)
        .checked_mul(bytes)
        .ok_or("DDS row size overflow")?;
    Ok((pitch, height.div_ceil(edge)))
}

fn push(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

/// Builds `.dds` file bytes with a DX10 header from `subresources`, all mips of the first array slice first; an error when the mip or slice counts are invalid, a cube is not square or not a multiple of 6 slices, or a subresource is not exactly its tightly packed size.
pub fn encode(description: Description, subresources: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    let (pitch, rows) = layout(description.width, description.height, description.format)?;
    let possible_mips = u32::BITS - description.width.max(description.height).leading_zeros();
    if description.mip_levels == 0
        || description.mip_levels > possible_mips
        || description.array_size == 0
        || description.array_size > 2048
        || (description.is_cube
            && (description.array_size % 6 != 0 || description.width != description.height))
    {
        return Err(String::from("DDS mip or array shape is invalid"));
    }
    let count = description
        .mip_levels
        .checked_mul(description.array_size)
        .ok_or("DDS subresource count overflow")?;
    if usize::try_from(count).ok() != Some(subresources.len()) {
        return Err(String::from(
            "DDS subresource count does not match its shape",
        ));
    }
    let mut total = 148usize;
    for (index, bytes) in subresources.iter().enumerate() {
        let mip = u32::try_from(index).map_err(|_| "DDS subresource index overflow")?
            % description.mip_levels;
        let width = (description.width >> mip).max(1);
        let height = (description.height >> mip).max(1);
        let (pitch, rows) = layout(width, height, description.format)?;
        let expected = usize::try_from(pitch)
            .ok()
            .and_then(|pitch| {
                usize::try_from(rows)
                    .ok()
                    .and_then(|rows| pitch.checked_mul(rows))
            })
            .ok_or("DDS mip size overflow")?;
        if bytes.len() != expected {
            return Err(format!(
                "DDS subresource {index} has {} bytes, expected {expected}",
                bytes.len()
            ));
        }
        total = total
            .checked_add(expected)
            .ok_or("DDS total size overflow")?;
    }
    let compressed = block(description.format).is_some_and(|(edge, _)| edge == 4);
    let mut output = Vec::new();
    output
        .try_reserve_exact(total)
        .map_err(|error| error.to_string())?;
    push(&mut output, u32::from_le_bytes(*b"DDS "));
    push(&mut output, 124);
    let mip_flag = if description.mip_levels > 1 {
        0x2_0000
    } else {
        0
    };
    push(
        &mut output,
        0x1007 | mip_flag | if compressed { 0x8_0000 } else { 0x8 },
    );
    push(&mut output, description.height);
    push(&mut output, description.width);
    push(
        &mut output,
        if compressed {
            pitch.checked_mul(rows).ok_or("DDS linear size overflow")?
        } else {
            pitch
        },
    );
    push(&mut output, 0);
    push(&mut output, description.mip_levels);
    for _ in 0..11 {
        push(&mut output, 0);
    }
    push(&mut output, 32);
    push(&mut output, 0x4);
    push(&mut output, u32::from_le_bytes(*b"DX10"));
    for _ in 0..5 {
        push(&mut output, 0);
    }
    let mut caps = 0x1000;
    if description.mip_levels > 1 {
        caps |= 0x40_0008;
    }
    if description.array_size > 1 || description.is_cube {
        caps |= 0x8;
    }
    push(&mut output, caps);
    push(&mut output, if description.is_cube { 0xfe00 } else { 0 });
    for _ in 0..3 {
        push(&mut output, 0);
    }
    push(&mut output, description.format);
    push(&mut output, 3);
    push(&mut output, if description.is_cube { 0x4 } else { 0 });
    push(
        &mut output,
        if description.is_cube {
            description.array_size / 6
        } else {
            description.array_size
        },
    );
    push(&mut output, 0);
    for bytes in subresources {
        output.extend_from_slice(bytes);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{Description, encode};
    use crate::gameext::dds::DdsImage;

    #[test]
    fn bc_array_roundtrip_preserves_format_and_every_mip() {
        let description = Description {
            width: 8,
            height: 8,
            format: 78,
            mip_levels: 4,
            array_size: 2,
            is_cube: false,
        };
        let payload = [64, 16, 16, 16, 64, 16, 16, 16]
            .into_iter()
            .enumerate()
            .map(|(index, size)| vec![index as u8; size])
            .collect::<Vec<_>>();
        let bytes = encode(description, &payload).unwrap();
        let image = DdsImage::parse(&bytes, None).unwrap();
        assert_eq!(image.format().0, 78);
        assert_eq!(image.mip_levels(), 4);
        assert_eq!(image.array_size(), 2);
        for (actual, expected) in image.subresources().iter().zip(&payload) {
            assert_eq!(actual.data, expected);
        }
    }

    #[test]
    fn cube_roundtrip_preserves_six_faces_and_refuses_truncated_data() {
        let description = Description {
            width: 4,
            height: 4,
            format: 28,
            mip_levels: 1,
            array_size: 6,
            is_cube: true,
        };
        let mut payload = vec![vec![91; 64]; 6];
        let bytes = encode(description, &payload).unwrap();
        let image = DdsImage::parse(&bytes, None).unwrap();
        assert!(image.is_cube());
        assert_eq!(image.array_size(), 6);
        payload[4].pop();
        assert!(encode(description, &payload).is_err());
        assert!(
            encode(
                Description {
                    array_size: 5,
                    ..description
                },
                &payload
            )
            .is_err()
        );
    }
}
