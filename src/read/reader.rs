use crate::header::mhd_header::{MhdHeader, ElementDataFile, ElementType};
use crate::utils::{parse_bool, parse_f64_vec, parse_usize_vec};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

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
            _ => {}
        }
    }

    Ok(header)
}
