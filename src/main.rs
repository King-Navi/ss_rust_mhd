pub mod export{
    pub mod numpy;
}
pub mod header{
    pub mod mhd_header;
}

pub mod read{
    pub mod reader;
}

pub mod utils;

use std::path::{Path, PathBuf};
use std::fs;
use crate::export::numpy::*;
use crate::read::reader::*;
use crate::header::mhd_header::*;
use anyhow::{Result, Context};


// cargo run -- input/Case00.mhd out/npy out/meta out/hdr
// o
// cargo run -- input_dir/ out/npy out/meta out/hdr

/*

cargo run -- \
"/home/ivan/Documents/SS/ProstateMR/Databases/Promise12/training_data" \
out/npy \
out/meta \
out/hdr



cargo run -- \
"/home/ivan/Documents/SS/ProstateMR/Databases/Promise12/test_data" \
out/test_data/npy \
out/test_data/meta \
out/test_data/hdr
*/

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() < 4 {
        eprintln!("Usage: mhd2npy <input.mhd | input_dir> <out_dir> <out_meta_dir> <out_header_dir>");
        std::process::exit(1);
    }

    let input = PathBuf::from(&args[0]);
    let out_npy_dir = PathBuf::from(&args[1]);
    let out_meta_dir = PathBuf::from(&args[2]);
    let out_hdr_dir = PathBuf::from(&args[3]);

    if input.is_file() {
        process_one(&input, &out_npy_dir, &out_meta_dir, &out_hdr_dir)?;
    } else if input.is_dir() {
        // listar todos los .mhd en el directorio
        for entry in fs::read_dir(&input)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "mhd") {
                process_one(&path, &out_npy_dir, &out_meta_dir, &out_hdr_dir)?;
            }
        }
    } else {
        eprintln!("El path de entrada no es ni archivo ni carpeta: {:?}", input);
    }

    Ok(())
}
fn process_one(mhd_path: &Path, out_npy_dir: &Path, out_meta_dir: &Path, out_hdr_dir: &Path) -> Result<()> {
    let mhd_header = read_mhd_header(mhd_path).context("reading .mhd")?;
    let vol = load_volume_as_array3_f32(&mhd_header, mhd_path)?;

    let stem = mhd_path.file_stem().unwrap().to_string_lossy();

    // Construye los paths de salida
    let npy_path = out_npy_dir.join(format!("{stem}.npy"));
    let meta_json_path = out_meta_dir.join(format!("{stem}_meta.json"));
    let mhd_header_json_path = out_hdr_dir.join(format!("{stem}_header.json"));

    fs::create_dir_all(out_npy_dir)?;
    fs::create_dir_all(out_meta_dir)?;
    fs::create_dir_all(out_hdr_dir)?;

    save_npy(&npy_path, &vol)?;
    let spacing_xyz = mhd_header.element_spacing.as_ref().map(|v| {
        let sx = *v.get(0).unwrap_or(&1.0) as f32;
        let sy = *v.get(1).unwrap_or(&1.0) as f32;
        let sz = *v.get(2).unwrap_or(&1.0) as f32;
        [sz, sy, sx]
    });

    let meta = VolumeMeta {
        dim_order: "ZYX",
        spacing: spacing_xyz,
        dtype_src: format!("{:?}", mhd_header.element_type.as_ref().unwrap()),
        endian: if mhd_header.big_endian() { "big" } else { "little" },
        element_number_of_channels: mhd_header.element_number_of_channels.unwrap_or(1),
        element_data_file: match mhd_header.element_data_file.as_ref().unwrap() {
            ElementDataFile::Single(s) => s.clone(),
            ElementDataFile::Local => "LOCAL".to_string(),
            ElementDataFile::List(_) => "LIST".to_string(),
        },
    };

    save_metadata_json(&meta_json_path, &meta).context("saving meta json")?;
    save_header_full_json(&mhd_header_json_path, &mhd_header).context("saving full header json")?;

    println!("Saved:");
    println!("  NPY  : {:?}", npy_path);
    println!("  META : {:?}", meta_json_path);
    println!("  HDR  : {:?}", mhd_header_json_path);
    Ok(())
}
