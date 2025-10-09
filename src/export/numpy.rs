use anyhow::{anyhow, Context, Result};
use ndarray::Array3;
use ndarray_npy::write_npy;
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use crate::header::mhd_header::{ElementType,ElementDataFile, MhdHeader};

// ---- Metadata struct for JSON sidecar ----
#[derive(Serialize)]
pub struct VolumeMeta {
    pub dim_order: &'static str,
    pub spacing: Option<[f32; 3]>,
    pub dtype_src: String,
    pub endian: &'static str,
    pub element_number_of_channels: usize,
    pub element_data_file: String,
}

// ---- Helpers ----
pub fn prod_usize(v: &[usize]) -> Result<usize> {
    v.iter()
        .try_fold(1usize, |acc, &x| acc.checked_mul(x).ok_or(anyhow!("overflow")))
}

pub fn resolve_raw_path(header_path: &Path, edf: &ElementDataFile) -> Result<PathBuf> {
    match edf {
        ElementDataFile::Single(p) => {
            let mut base = header_path.parent().unwrap_or(Path::new(".")).to_path_buf();
            base.push(p);
            Ok(base)
        }
        ElementDataFile::Local => Err(anyhow!("LOCAL not implemented")),
        ElementDataFile::List(_) => Err(anyhow!("LIST not implemented")),
    }
}

pub fn to_f32_vec(bytes: Vec<u8>, dtype: &ElementType, big_endian: bool, n_vox: usize) -> Result<Vec<f32>> {
    match dtype {
        ElementType::MetUChar => {
            if bytes.len() != n_vox { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.into_iter().map(|b| b as f32).collect())
        }
        ElementType::MetChar => {
            if bytes.len() != n_vox { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.into_iter().map(|b| (b as i8) as f32).collect())
        }
        ElementType::MetUShort => {
            if bytes.len() != n_vox * 2 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(2).map(|c| {
                let a = [c[0], c[1]];
                let v = if big_endian { u16::from_be_bytes(a) } else { u16::from_le_bytes(a) };
                v as f32
            }).collect())
        }
        ElementType::MetShort => {
            if bytes.len() != n_vox * 2 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(2).map(|c| {
                let a = [c[0], c[1]];
                let v = if big_endian { i16::from_be_bytes(a) } else { i16::from_le_bytes(a) };
                v as f32
            }).collect())
        }
        ElementType::MetUInt => {
            if bytes.len() != n_vox * 4 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(4).map(|c| {
                let a = [c[0], c[1], c[2], c[3]];
                let v = if big_endian { u32::from_be_bytes(a) } else { u32::from_le_bytes(a) };
                v as f32
            }).collect())
        }
        ElementType::MetInt => {
            if bytes.len() != n_vox * 4 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(4).map(|c| {
                let a = [c[0], c[1], c[2], c[3]];
                let v = if big_endian { i32::from_be_bytes(a) } else { i32::from_le_bytes(a) };
                v as f32
            }).collect())
        }
        ElementType::MetFloat => {
            if bytes.len() != n_vox * 4 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(4).map(|c| {
                let a = [c[0], c[1], c[2], c[3]];
                if big_endian { f32::from_be_bytes(a) } else { f32::from_le_bytes(a) }
            }).collect())
        }
        ElementType::MetDouble => {
            if bytes.len() != n_vox * 8 { return Err(anyhow!("Unexpected byte count")); }
            Ok(bytes.chunks_exact(8).map(|c| {
                let a = [c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]];
                let v = if big_endian { f64::from_be_bytes(a) } else { f64::from_le_bytes(a) };
                v as f32
            }).collect())
        }
    }
}

// ---- Core: load raw -> Array3<f32> with shape (Z,Y,X) ----
pub fn load_volume_as_array3_f32(header: &MhdHeader, header_path: &Path) -> Result<Array3<f32>> {
    header.validate().map_err(|e| anyhow!(e))?;
    let dims = header.dim_size.as_ref().unwrap();
    if dims.len() != 3 {
        return Err(anyhow!("Only NDims=3 supported"));
    }
    let (nx, ny, nz) = (dims[0], dims[1], dims[2]);
    let n_ch = header.element_number_of_channels.unwrap_or(1);
    if n_ch != 1 {
        return Err(anyhow!("Only ElementNumberOfChannels=1 supported (got {})", n_ch));
    }

    let dtype = header.element_type.as_ref().ok_or(anyhow!("ElementType missing"))?;
    let big_endian = header.big_endian();

    let raw_path = resolve_raw_path(header_path, header.element_data_file.as_ref().unwrap())?;
    let mut f = File::open(&raw_path).with_context(|| format!("Opening raw file {:?}", raw_path))?;
    let mut bytes = Vec::<u8>::new();
    f.read_to_end(&mut bytes)?;

    let n_vox = prod_usize(&[nx, ny, nz])?;
    let vox_f32 = to_f32_vec(bytes, dtype, big_endian, n_vox)?;

    // MetaImage linear order: x + nx*(y + ny*z)
    let mut vol = Array3::<f32>::zeros((nz, ny, nx)); // shape (Z,Y,X)
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let idx = x + nx * (y + ny * z);
                vol[(z, y, x)] = vox_f32[idx];
            }
        }
    }
    Ok(vol)
}

// ---- Save helpers ----
pub fn save_npy(path: &Path, vol: &Array3<f32>) -> Result<()> {
    write_npy(path, vol).with_context(|| format!("writing {:?}", path))?;
    Ok(())
}

pub fn save_metadata_json(path: &Path, meta: &VolumeMeta) -> Result<()> {
    let f = File::create(path).with_context(|| format!("creating {:?}", path))?;
    serde_json::to_writer_pretty(f, meta)?;
    Ok(())
}

pub fn save_header_full_json(path: &std::path::Path, hdr: &MhdHeader) -> anyhow::Result<()> {
    let f = std::fs::File::create(path)?;
    serde_json::to_writer_pretty(f, hdr)?;
    Ok(())
}
