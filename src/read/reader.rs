use crate::header::mhd_header::{ElementDataFile, ElementType, MhdHeader};
use crate::utils::{parse_bool, parse_f64_vec, parse_usize_vec};
use std::{fs, io};
use std::fs::File;
use std::io::{BufRead};
use std::path::{Path};

const FOLDER_PATH: &str = "/home/ivan/Documents/SS/ProstateMR/Databases/Promise12";


const LIVECHALLENGE_TEST_DATA_DIR: &str = "/home/ivan/Documents/SS/ProstateMR/Databases/Promise12/livechallenge_test_data";
const TEST_DATA_DIR: &str = "/home/ivan/Documents/SS/ProstateMR/Databases/Promise12/test_data";
const TRAINING_DATA_DIR: &str = "/home/ivan/Documents/SS/ProstateMR/Databases/Promise12/training_data";



pub fn read_mhd_header<P: AsRef<Path>>(file_abs_path: P) -> io::Result<MhdHeader> {
    let file = File::open(file_abs_path)?;
    let reader = io::BufReader::new(file);

    let mut header = MhdHeader::default();

    for line_result in reader.lines() {
        let line = line_result?;
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        let key = key.trim();
        let value = value.trim();

        match key {
            "ObjectType" => header.object_type = Some(value.to_string()),
            "NDims" => header.n_dims = value.parse::<usize>().ok(),
            "BinaryData" => header.binary_data = Some(parse_bool(value)),
            "BinaryDataByteOrderMSB" => header.binary_data_byte_order_msb = Some(parse_bool(value)),
            "ElementByteOrderMSB" => header.element_byte_order_msb = Some(parse_bool(value)),
            "CompressedData" => header.compressed_data = Some(parse_bool(value)),
            "TransformMatrix" => header.transform_matrix = Some(parse_f64_vec(value)),
            "Offset" => header.offset = Some(parse_f64_vec(value)),
            "CenterOfRotation" => header.center_of_rotation = Some(parse_f64_vec(value)),
            "AnatomicalOrientation" => header.anatomical_orientation = Some(value.to_string()),
            "ElementSpacing" | "ElementSize" => header.element_spacing = Some(parse_f64_vec(value)),
            "DimSize" => header.dim_size = Some(parse_usize_vec(value)),
            "ElementType" => header.element_type = value.parse::<ElementType>().ok(),
            "ElementDataFile" => header.element_data_file = value.parse::<ElementDataFile>().ok(),
            _ => {
                header
                    .unknown_keys
                    .get_or_insert_with(Default::default)
                    .insert(key.to_string(), value.to_string());
            }
        }
    }

    Ok(header)
}


///
/// descarta los no UTF-8
pub fn read_all_files(folder: Option<&str> ) -> io::Result<Vec<String>>  {
    let path = folder.unwrap_or(TRAINING_DATA_DIR);
    if !Path::new(path).exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("El directorio '{path}' no existe")));
    }

    let entries = fs::read_dir(path)?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                e.file_name()
                    .into_string()
                    .ok()
            })
        })
        .collect();
    Ok(entries)
}


#[cfg(test)]
mod tests {
    use anyhow::Ok;

    use super::*;

    #[test]
    fn suma_basica(){
        let list =read_all_files(Some(TRAINING_DATA_DIR));
        println!("{:?}", list);
        assert_eq!(4, 4);
    }
}
