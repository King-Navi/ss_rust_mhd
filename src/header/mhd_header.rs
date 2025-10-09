use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct MhdHeader {
    pub object_type: Option<String>,
    pub n_dims: Option<usize>,                         //imagen 2D o volumen 3D).

    pub binary_data: Option<bool>,                     // default práctico: true
    pub binary_data_byte_order_msb: Option<bool>,      // alternativa histórica
    pub element_byte_order_msb: Option<bool>,          // preferida en muchos .mhd

    pub compressed_data: Option<bool>,                 // default: false
    pub compressed_data_size: Option<usize>,

    pub transform_matrix: Option<Vec<f64>>,            // len = D*D
    pub offset: Option<Vec<f64>>,                      // len = D
    pub center_of_rotation: Option<Vec<f64>>,          // len = D
    pub anatomical_orientation: Option<String>,

    pub element_spacing: Option<Vec<f64>>,             // tamaño físico del vóxel (mm) por eje.
    pub dim_size: Option<Vec<usize>>,                  // (X,Y,Z).
    pub element_number_of_channels: Option<usize>,     // default: 1

    pub element_type: Option<ElementType>,             //tipo de dato (MET_UCHAR, MET_USHORT, MET_FLOAT, etc.).
    pub element_data_file: Option<ElementDataFile>,    //nombre del .raw (o LOCAL/LIST).  Single | List | Local

    pub header_size: Option<usize>,                    // para LOCAL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown_keys: Option<std::collections::BTreeMap<String, String>>,
}

impl MhdHeader {
    pub fn big_endian(&self) -> bool {
        self.element_byte_order_msb
            .or(self.binary_data_byte_order_msb)
            .unwrap_or(false)
    }

    pub fn validate(&self) -> Result<(), String> {
        let d = self.n_dims.ok_or("NDims ausente")?;
        if !(2..=4).contains(&d) {
            return Err(format!("NDims inválido: {}", d));
        }

        if let Some(ds) = &self.dim_size {
            if ds.len() != d {
                return Err(format!("DimSize debe tener {} entradas, tiene {}", d, ds.len()));
            }
            if ds.iter().any(|&x| x == 0) {
                return Err("DimSize no puede contener ceros".into());
            }
        } else {
            return Err("DimSize ausente".into());
        }

        if let Some(sp) = &self.element_spacing {
            if sp.len() != d {
                return Err(format!("ElementSpacing debe tener {} entradas, tiene {}", d, sp.len()));
            }
        }

        if let Some(tm) = &self.transform_matrix {
            if tm.len() != d * d {
                return Err(format!("TransformMatrix debe tener {} entradas, tiene {}", d*d, tm.len()));
            }
        }

        if let Some(off) = &self.offset {
            if off.len() != d {
                return Err(format!("Offset debe tener {} entradas, tiene {}", d, off.len()));
            }
        }
        if let Some(cor) = &self.center_of_rotation {
            if cor.len() != d {
                return Err(format!("CenterOfRotation debe tener {} entradas, tiene {}", d, cor.len()));
            }
        }

        if self.element_type.is_none() {
            return Err("ElementType ausente".into());
        }
        if self.element_data_file.is_none() {
            return Err("ElementDataFile ausente".into());
        }
        Ok(())
    }

}


#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ElementType {
    MetChar,     // i8
    MetUChar,    // u8
    MetShort,    // i16
    MetUShort,   // u16
    MetInt,      // i32
    MetUInt,     // u32
    MetFloat,    // f32
    MetDouble,   // f64
    // others less common : MetLong, MetULong, MetLongLong, ...
}

impl std::str::FromStr for ElementType {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "MET_CHAR"   => Ok(ElementType::MetChar),
            "MET_UCHAR"  => Ok(ElementType::MetUChar),
            "MET_SHORT"  => Ok(ElementType::MetShort),
            "MET_USHORT" => Ok(ElementType::MetUShort),
            "MET_INT"    => Ok(ElementType::MetInt),
            "MET_UINT"   => Ok(ElementType::MetUInt),
            "MET_FLOAT"  => Ok(ElementType::MetFloat),
            "MET_DOUBLE" => Ok(ElementType::MetDouble),
            _ => Err(()),
        }
    }
}


#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum ElementDataFile {
    Single(String),      // "Case48.raw"
    List(Vec<String>),   // "LIST" + líneas siguientes
    Local,               // "LOCAL" (datos van al final del .mhd)
}


impl std::str::FromStr for ElementDataFile {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "LOCAL" => Ok(ElementDataFile::Local),
            "LIST" => Ok(ElementDataFile::List(Vec::new())),
            other => Ok(ElementDataFile::Single(other.to_string())),
        }
    }
}


