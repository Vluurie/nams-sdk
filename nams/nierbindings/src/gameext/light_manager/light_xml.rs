//! A look as the text of a `.gad.xml`, read and written.

use crate::bindings::Hw::Texture::{
    CamFrustumParam, DiffusionParam, DirLightAngles, LightColor, LightDirection, LightDistance,
    LightPosition, RoomLightWork, SAO_Param1, SAO_Param2, SSSSS_Param, VelocityParam, VleColor,
    VleColorRate, VleParams, VleStepSize, WindParam, cLightApplyScale, cLightDataMinimum,
    cLightSaveWork,
};
use crate::bindings::Math::cVec4;
use crate::gameext::bxm_parser::{BxmError, BxmNode, XmlWriter};

#[derive(Debug)]
pub enum LightXmlError {
    XmlParse(BxmError),
    Io(std::io::Error),
    MissingProperty(String),
    ParseError(String),
}

impl From<BxmError> for LightXmlError {
    fn from(err: BxmError) -> Self {
        LightXmlError::XmlParse(err)
    }
}

impl From<std::io::Error> for LightXmlError {
    fn from(err: std::io::Error) -> Self {
        LightXmlError::Io(err)
    }
}

fn find_prop<'a>(node: &'a BxmNode, name: &str) -> Option<&'a BxmNode> {
    node.children
        .iter()
        .filter(|n| n.name == "prop")
        .find(|n| n.get_attr("name") == Some(name))
}

fn get_prop_text<'a>(node: &'a BxmNode, name: &str) -> Option<&'a str> {
    find_prop(node, name).and_then(|n| n.text())
}

fn get_value_elements(node: &BxmNode) -> impl Iterator<Item = &BxmNode> {
    node.children.iter().filter(|n| n.name == "value")
}

fn parse_float_array(text: &str) -> Vec<f32> {
    text.split_whitespace()
        .filter_map(|s| s.parse::<f32>().ok())
        .collect()
}

fn parse_vec4(text: &str) -> cVec4 {
    let values = parse_float_array(text);
    cVec4::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
        values.get(3).copied().unwrap_or(0.0),
    )
}

fn parse_vec3(text: &str) -> [f32; 3] {
    let values = parse_float_array(text);
    [
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
    ]
}

fn format_vec4(v: &cVec4) -> String {
    format!("{} {} {} {}", v.x, v.y, v.z, v.w)
}

fn format_vec3(arr: &[f32; 3]) -> String {
    format!("{} {} {}", arr[0], arr[1], arr[2])
}

fn format_light_position(p: &LightPosition) -> String {
    let layer_id_as_float = f32::from_bits(p.layerId as u32);
    let layer_id = layer_id_as_float as i32;
    format!("{} {} {} {}", p.x, p.y, p.z, layer_id)
}

fn format_light_color(c: &LightColor) -> String {
    format!("{} {} {} {}", c.r, c.g, c.b, c.intensity)
}

fn format_vle_color_rate(v: &VleColorRate) -> String {
    format!("{} {} {} {}", v.r, v.g, v.b, v.rate)
}

fn format_light_direction(d: &LightDirection) -> String {
    format!("{} {} {}", d.horizontal, d.vertical, d.roll)
}

fn format_dir_light_angles(a: &DirLightAngles) -> String {
    format!("{} {}", a.horizontal, a.vertical)
}

fn format_cam_frustum_param(c: &CamFrustumParam) -> String {
    format!("{} {} {} {}", c.frustumX, c.frustumY, c._unk_z, c._unk_w)
}

fn parse_cam_frustum_param(text: &str) -> CamFrustumParam {
    let values = parse_float_array(text);
    let mut param = unsafe { std::mem::zeroed::<CamFrustumParam>() };
    param.frustumX = values.first().copied().unwrap_or(0.1);
    param.frustumY = values.get(1).copied().unwrap_or(10000.0);
    param._unk_z = values.get(2).copied().unwrap_or(1.0);
    param._unk_w = values.get(3).copied().unwrap_or(1.0);
    param
}

fn parse_light_position(text: &str) -> LightPosition {
    let values = parse_float_array(text);
    let layer_id_int = values.get(3).map(|v| *v as i32).unwrap_or(0);
    let layer_id_as_float_bits = (layer_id_int as f32).to_bits() as i32;
    LightPosition::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
        layer_id_as_float_bits,
    )
}

fn parse_light_color(text: &str) -> LightColor {
    let values = parse_float_array(text);
    LightColor::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
        values.get(3).copied().unwrap_or(1.0),
    )
}

fn parse_vle_color_rate(text: &str) -> VleColorRate {
    let values = parse_float_array(text);
    VleColorRate::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
        values.get(3).copied().unwrap_or(0.0),
    )
}

fn parse_light_distance_from_values(values: &[f32]) -> LightDistance {
    LightDistance::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
        values.get(3).copied().unwrap_or(1.0),
    )
}

fn parse_light_direction(text: &str) -> LightDirection {
    let values = parse_float_array(text);
    LightDirection::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
        values.get(2).copied().unwrap_or(0.0),
    )
}

fn parse_dir_light_angles(text: &str) -> DirLightAngles {
    let values = parse_float_array(text);
    DirLightAngles::new(
        values.first().copied().unwrap_or(0.0),
        values.get(1).copied().unwrap_or(0.0),
    )
}

fn format_sssss_param(p: &SSSSS_Param) -> String {
    format!("{} {} {} {}", p._unk_x, p._unk_y, p.scale, p._unk_w)
}

fn parse_sssss_param(text: &str) -> SSSSS_Param {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<SSSSS_Param>() };
    p._unk_x = values.first().copied().unwrap_or(0.0);
    p._unk_y = values.get(1).copied().unwrap_or(0.0);
    p.scale = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_wind_param(p: &WindParam) -> String {
    format!("{} {} {} {}", p.strength, p.frequency, p._unk_z, p._unk_w)
}

fn parse_wind_param(text: &str) -> WindParam {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<WindParam>() };
    p.strength = values.first().copied().unwrap_or(0.0);
    p.frequency = values.get(1).copied().unwrap_or(0.0);
    p._unk_z = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_vle_params(p: &VleParams) -> String {
    format!(
        "{} {} {} {}",
        p.maxDistance, p.fogDensity, p._unk_z, p._unk_w
    )
}

fn parse_vle_params(text: &str) -> VleParams {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<VleParams>() };
    p.maxDistance = values.first().copied().unwrap_or(0.0);
    p.fogDensity = values.get(1).copied().unwrap_or(0.0);
    p._unk_z = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_vle_step_size(p: &VleStepSize) -> String {
    format!(
        "{} {} {} {}",
        p.cascade0, p.cascade1, p.cascade2, p.cascade3
    )
}

/// Minimum VLE step size to prevent division by zero in game rendering.
const VLE_STEP_SIZE_MIN: f32 = 0.001;

fn parse_vle_step_size(text: &str) -> VleStepSize {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<VleStepSize>() };
    // Clamp to minimum to prevent division by zero crash in game's VLE rendering:
    // (cascadeEndDist - cascadeStartDist) / vleStepSize
    p.cascade0 = values
        .first()
        .copied()
        .unwrap_or(VLE_STEP_SIZE_MIN)
        .max(VLE_STEP_SIZE_MIN);
    p.cascade1 = values
        .get(1)
        .copied()
        .unwrap_or(VLE_STEP_SIZE_MIN)
        .max(VLE_STEP_SIZE_MIN);
    p.cascade2 = values
        .get(2)
        .copied()
        .unwrap_or(VLE_STEP_SIZE_MIN)
        .max(VLE_STEP_SIZE_MIN);
    p.cascade3 = values
        .get(3)
        .copied()
        .unwrap_or(VLE_STEP_SIZE_MIN)
        .max(VLE_STEP_SIZE_MIN);
    p
}

fn format_vle_color(c: &VleColor) -> String {
    format!("{} {} {} {}", c.r, c.g, c.b, c.intensity)
}

fn parse_vle_color(text: &str) -> VleColor {
    let values = parse_float_array(text);
    let mut c = unsafe { std::mem::zeroed::<VleColor>() };
    c.r = values.first().copied().unwrap_or(0.0);
    c.g = values.get(1).copied().unwrap_or(0.0);
    c.b = values.get(2).copied().unwrap_or(0.0);
    c.intensity = values.get(3).copied().unwrap_or(0.0);
    c
}

fn format_velocity_param(p: &VelocityParam) -> String {
    format!("{} {} {} {}", p._unk_x, p._unk_y, p._unk_z, p._unk_w)
}

fn parse_velocity_param(text: &str) -> VelocityParam {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<VelocityParam>() };
    p._unk_x = values.first().copied().unwrap_or(0.0);
    p._unk_y = values.get(1).copied().unwrap_or(0.0);
    p._unk_z = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_sao_param1(p: &SAO_Param1) -> String {
    format!("{} {} {} {}", p.radius, p.intensity, p.nearDist, p.farDist)
}

fn parse_sao_param1(text: &str) -> SAO_Param1 {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<SAO_Param1>() };
    p.radius = values.first().copied().unwrap_or(0.0);
    p.intensity = values.get(1).copied().unwrap_or(0.0);
    p.nearDist = values.get(2).copied().unwrap_or(0.0);
    p.farDist = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_sao_param2(p: &SAO_Param2) -> String {
    format!("{} {} {} {}", p.maxDist, p.falloff, p._unk_z, p._unk_w)
}

fn parse_sao_param2(text: &str) -> SAO_Param2 {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<SAO_Param2>() };
    p.maxDist = values.first().copied().unwrap_or(0.0);
    p.falloff = values.get(1).copied().unwrap_or(0.0);
    p._unk_z = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn format_diffusion_param(p: &DiffusionParam) -> String {
    format!("{} {} {} {}", p.min, p.max, p._unk_z, p._unk_w)
}

fn parse_diffusion_param(text: &str) -> DiffusionParam {
    let values = parse_float_array(text);
    let mut p = unsafe { std::mem::zeroed::<DiffusionParam>() };
    p.min = values.first().copied().unwrap_or(0.0);
    p.max = values.get(1).copied().unwrap_or(0.0);
    p._unk_z = values.get(2).copied().unwrap_or(0.0);
    p._unk_w = values.get(3).copied().unwrap_or(0.0);
    p
}

fn write_prop(writer: &mut XmlWriter, name: &str, value: &str) -> Result<(), LightXmlError> {
    writer.start("prop", &[("name", name)]);
    writer.text(value);
    writer.end("prop");
    Ok(())
}

fn write_value(writer: &mut XmlWriter, value: &str) -> Result<(), LightXmlError> {
    writer.start("value", &[]);
    writer.text(value);
    writer.end("value");
    Ok(())
}

fn write_prop_with_values<I, S>(
    writer: &mut XmlWriter,
    name: &str,
    values: I,
) -> Result<(), LightXmlError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    writer.start("prop", &[("name", name)]);

    for value in values {
        write_value(writer, value.as_ref())?;
    }

    writer.end("prop");
    Ok(())
}

impl cLightApplyScale {
    /// The six scales from the node's `m_scale` prop; a value that does not parse becomes 1, a missing one stays uninitialised.
    pub fn from_xml_node(node: &BxmNode) -> Self {
        let mut scale = Self::new();

        if let Some(scale_prop) = find_prop(node, "m_scale") {
            for (i, value_node) in get_value_elements(scale_prop).enumerate() {
                if i < 6
                    && let Some(text) = value_node.text()
                {
                    scale.m_scale[i] = text.trim().parse().unwrap_or(1.0);
                }
            }
        }

        scale
    }

    /// Writes the six scales as a `prop` named `name` holding an `m_scale` prop of six values.
    pub fn write_xml(&self, writer: &mut XmlWriter, name: &str) -> Result<(), LightXmlError> {
        writer.start("prop", &[("name", name)]);
        writer.start("prop", &[("name", "m_scale")]);

        for scale in &self.m_scale {
            write_value(writer, &scale.to_string())?;
        }

        writer.end("prop");
        writer.end("prop");
        Ok(())
    }
}

impl cLightSaveWork {
    /// A stored light from the `prop` children of a `.gad.xml` light node, by field name; the attach fields and every field without a prop stay uninitialised, and a scalar that does not parse becomes 0.
    pub fn from_xml_node(node: &BxmNode) -> Self {
        let mut light = Self::new();

        if let Some(text) = get_prop_text(node, "m_flag") {
            light.m_flag = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_priority") {
            light.m_priority = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_applyFlag") {
            light.m_applyFlag = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_pos") {
            light.m_pos = parse_light_position(text);
        }
        if let Some(text) = get_prop_text(node, "m_color") {
            light.m_color = parse_light_color(text);
        }

        if let Some(dist_node) = find_prop(node, "m_distance") {
            let values: Vec<f32> = get_value_elements(dist_node)
                .filter_map(|n| n.text())
                .filter_map(|t| t.trim().parse().ok())
                .collect();
            light.m_distance = parse_light_distance_from_values(&values);
        }

        if let Some(text) = get_prop_text(node, "m_DirAng") {
            light.m_DirAng = parse_light_direction(text);
        }
        if let Some(text) = get_prop_text(node, "m_group") {
            light.m_group = text.parse().unwrap_or(0);
        }

        if let Some(scale_node) = find_prop(node, "m_applyScale") {
            light.m_applyScale = cLightApplyScale::from_xml_node(scale_node);
        }

        if let Some(text) = get_prop_text(node, "m_lightType") {
            light.m_lightType = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_lightOptionFlag") {
            light.m_lightOptionFlag = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_effectiveDist") {
            light.m_effectiveDist = text.parse().unwrap_or(0.0);
        }

        if let Some(text) = get_prop_text(node, "m_anmParam.m_cycle") {
            light.m_anmParam_cycle = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_anmParam.m_range") {
            light.m_anmParam_range = text.parse().unwrap_or(0.0);
        }

        if let Some(text) = get_prop_text(node, "m_vleColorRate") {
            light.m_vleColorRate = parse_vle_color_rate(text);
        }
        if let Some(text) = get_prop_text(node, "m_vleDistance") {
            light.m_vleDistance = text.parse().unwrap_or(0.0);
        }

        light
    }

    /// Writes the stored light as a `<value>` of `prop` elements in the `.gad.xml` shape; the attach fields are not written.
    pub fn write_xml(&self, writer: &mut XmlWriter) -> Result<(), LightXmlError> {
        writer.start("value", &[]);

        write_prop(writer, "m_flag", &self.m_flag.to_string())?;
        write_prop(writer, "m_priority", &self.m_priority.to_string())?;
        write_prop(writer, "m_applyFlag", &self.m_applyFlag.to_string())?;
        write_prop(writer, "m_pos", &format_light_position(&self.m_pos))?;
        write_prop(writer, "m_color", &format_light_color(&self.m_color))?;

        write_prop_with_values(
            writer,
            "m_distance",
            [
                self.m_distance.innerRadius.to_string(),
                self.m_distance.outerRadius.to_string(),
                self.m_distance.range.to_string(),
                self.m_distance.falloff.to_string(),
            ],
        )?;

        write_prop(writer, "m_DirAng", &format_light_direction(&self.m_DirAng))?;
        write_prop(writer, "m_group", &self.m_group.to_string())?;
        self.m_applyScale.write_xml(writer, "m_applyScale")?;
        write_prop(writer, "m_lightType", &self.m_lightType.to_string())?;
        write_prop(
            writer,
            "m_lightOptionFlag",
            &self.m_lightOptionFlag.to_string(),
        )?;
        write_prop(writer, "m_effectiveDist", &self.m_effectiveDist.to_string())?;
        write_prop(
            writer,
            "m_anmParam.m_cycle",
            &self.m_anmParam_cycle.to_string(),
        )?;
        write_prop(
            writer,
            "m_anmParam.m_range",
            &self.m_anmParam_range.to_string(),
        )?;
        write_prop(
            writer,
            "m_vleColorRate",
            &format_vle_color_rate(&self.m_vleColorRate),
        )?;
        write_prop(writer, "m_vleDistance", &self.m_vleDistance.to_string())?;

        writer.end("value");
        Ok(())
    }
}

impl cLightDataMinimum {
    /// Light data from the text of a `.gad.xml`, failing only when the XML itself does not parse; see `from_xml_node()`.
    pub fn from_xml(xml: &str) -> Result<Self, LightXmlError> {
        let root = BxmNode::from_xml_str(xml)?;
        Ok(Self::from_xml_node(&root))
    }

    /// Light data from the `prop` children of a `.gad.xml` light node, by field name; the room id, the filter number, the sky light and every field without a prop stay uninitialised, and a scalar that does not parse becomes 0.
    pub fn from_xml_node(node: &BxmNode) -> Self {
        let mut data = Self::new();

        if let Some(ang_node) = find_prop(node, "m_DirAng") {
            for (i, value_node) in get_value_elements(ang_node).enumerate() {
                if i < 8
                    && let Some(text) = value_node.text()
                {
                    data.m_DirAng[i] = parse_dir_light_angles(text);
                }
            }
        }

        if let Some(col_node) = find_prop(node, "m_DirCol") {
            for (i, value_node) in get_value_elements(col_node).enumerate() {
                if i < 8
                    && let Some(text) = value_node.text()
                {
                    data.m_DirCol[i] = parse_vec4(text);
                }
            }
        }

        if let Some(flag_node) = find_prop(node, "m_DirApplyFlag") {
            for (i, value_node) in get_value_elements(flag_node).enumerate() {
                if i < 8
                    && let Some(text) = value_node.text()
                {
                    data.m_DirApplyFlag[i] = text.trim().parse().unwrap_or(0);
                }
            }
        }

        if let Some(group_node) = find_prop(node, "m_DirApplyGroup") {
            for (i, value_node) in get_value_elements(group_node).enumerate() {
                if i < 8
                    && let Some(text) = value_node.text()
                {
                    data.m_DirApplyGroup[i] = text.trim().parse().unwrap_or(0);
                }
            }
        }

        if let Some(scale_node) = find_prop(node, "m_DirApplyScale") {
            for (i, value_node) in get_value_elements(scale_node).enumerate() {
                if i < 8 {
                    data.m_DirApplyScale[i] = cLightApplyScale::from_xml_node(value_node);
                }
            }
        }

        if let Some(text) = get_prop_text(node, "m_ShadowDirIdx") {
            data.m_ShadowDirIdx = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_EnlightenLightIdx") {
            data.m_EnlightenLightIdx = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_backLightRate") {
            data.m_backLightRate = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_ShadowMove") {
            data.m_ShadowMove = text.parse().unwrap_or(0);
        }

        if let Some(text) = get_prop_text(node, "m_LightMapShadowPow") {
            data.m_LightMapShadowPow = parse_vec3(text);
        }
        if let Some(text) = get_prop_text(node, "m_LightMapShadowPow2") {
            data.m_LightMapShadowPow2 = parse_vec3(text);
        }

        if let Some(text) = get_prop_text(node, "m_EnlDummyCubeColor") {
            data.m_EnlDummyCubeColor = parse_vec4(text);
        }

        if let Some(room_node) = find_prop(node, "m_RoomLightWork") {
            for (i, value_node) in get_value_elements(room_node).enumerate() {
                if i < 64 {
                    data.m_RoomLightWork[i] = cLightSaveWork::from_xml_node(value_node);
                }
            }
        }

        if let Some(text) = get_prop_text(node, "m_SSSSS_Param1") {
            data.m_SSSSS_Param1 = parse_sssss_param(text);
        }

        if let Some(text) = get_prop_text(node, "m_diffusionParam") {
            data.m_diffusionParam = parse_diffusion_param(text);
        }

        if let Some(text) = get_prop_text(node, "m_WtrUvAnim") {
            data.m_WtrUvAnim = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_WtrNormalAnim") {
            data.m_WtrNormalAnim = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_WtrNormalTexSeed") {
            data.m_WtrNormalTexSeed = parse_vec4(text);
        }

        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Tile1") {
            data.m_Wtr02Param.Tile1 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Tile2") {
            data.m_Wtr02Param.Tile2 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.UvAnim") {
            data.m_Wtr02Param.UvAnim = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.NormalAnim") {
            data.m_Wtr02Param.NormalAnim = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.NormalTexSeed") {
            data.m_Wtr02Param.NormalTexSeed = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Tide1") {
            data.m_Wtr02Param.Tide1 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Tide2") {
            data.m_Wtr02Param.Tide2 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.FogNearFar") {
            data.m_Wtr02Param.FogNearFar = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.FogColor1") {
            data.m_Wtr02Param.FogColor1 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.FogColor2") {
            data.m_Wtr02Param.FogColor2 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.FogColor3") {
            data.m_Wtr02Param.FogColor3 = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.AlbedoColor") {
            data.m_Wtr02Param.AlbedoColor = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Translucent") {
            data.m_Wtr02Param.Translucent = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.Refract") {
            data.m_Wtr02Param.Refract = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.OtherParam") {
            data.m_Wtr02Param.OtherParam = parse_vec4(text);
        }

        if let Some(text) = get_prop_text(node, "m_Wtr02Param.ParamVS[0]") {
            data.m_Wtr02Param.ParamVS[0] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.ParamVS[1]") {
            data.m_Wtr02Param.ParamVS[1] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.ParamVS[2]") {
            data.m_Wtr02Param.ParamVS[2] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.ParamVS[3]") {
            data.m_Wtr02Param.ParamVS[3] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_Wtr02Param.ParamVS[4]") {
            data.m_Wtr02Param.ParamVS[4] = parse_vec4(text);
        }

        if let Some(text) = get_prop_text(node, "m_windParam") {
            data.m_windParam = parse_wind_param(text);
        }
        if let Some(text) = get_prop_text(node, "m_windVec") {
            data.m_windVec = parse_vec4(text);
        }

        if let Some(text) = get_prop_text(node, "m_VleParam") {
            data.m_VleParam = parse_vle_params(text);
        }
        if let Some(text) = get_prop_text(node, "m_VleStepSize") {
            data.m_VleStepSize = parse_vle_step_size(text);
        }
        if let Some(text) = get_prop_text(node, "m_VleColor") {
            data.m_VleColor = parse_vle_color(text);
        }

        if let Some(text) = get_prop_text(node, "m_VleParticleColors[0]") {
            data.m_VleParticleColors[0] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_VleParticleColors[1]") {
            data.m_VleParticleColors[1] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_VleParticleColors[2]") {
            data.m_VleParticleColors[2] = parse_vec4(text);
        }
        if let Some(text) = get_prop_text(node, "m_VleParticleColors[3]") {
            data.m_VleParticleColors[3] = parse_vec4(text);
        }

        if let Some(text) = get_prop_text(node, "m_VelocityParam") {
            data.m_VelocityParam = parse_velocity_param(text);
        }

        if let Some(text) = get_prop_text(node, "m_ReferenceLuminance") {
            data.m_ReferenceLuminance = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_EyeAddaptionSpeed") {
            data.m_EyeAddaptionSpeed = text.parse().unwrap_or(0.0);
        }

        if let Some(text) = get_prop_text(node, "m_SAO_Param1") {
            data.m_SAO_Param1 = parse_sao_param1(text);
        }
        if let Some(text) = get_prop_text(node, "m_SAO_Param2") {
            data.m_SAO_Param2 = parse_sao_param2(text);
        }

        if let Some(text) = get_prop_text(node, "m_DryReady") {
            data.m_DryReady = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_DrySpeed") {
            data.m_DrySpeed = text.parse().unwrap_or(0.0);
        }

        if let Some(text) = get_prop_text(node, "m_VignettoIntensity") {
            data.m_VignettoIntensity = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_VignettoGradation") {
            data.m_VignettoGradation = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_AlphaShadowLV") {
            data.m_AlphaShadowLV = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_dofType") {
            data.m_dofType = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_CamFrustumParam") {
            data.m_CamFrustumParam = parse_cam_frustum_param(text);
        }

        data
    }

    /// The light data as a tab-indented `.gad.xml` `<light>` document; the room id and filter number are not written, and the sky light is written but not read back by `from_xml_node()`.
    pub fn to_xml(&self) -> Result<String, LightXmlError> {
        let mut writer = XmlWriter::new_with_indent('\t', 1);

        writer.start("light", &[]);

        write_prop_with_values(
            &mut writer,
            "m_DirAng",
            self.m_DirAng.iter().map(format_dir_light_angles),
        )?;

        write_prop_with_values(
            &mut writer,
            "m_DirCol",
            self.m_DirCol.iter().map(format_vec4),
        )?;

        write_prop_with_values(
            &mut writer,
            "m_DirApplyFlag",
            self.m_DirApplyFlag.iter().map(|f| f.to_string()),
        )?;

        write_prop_with_values(
            &mut writer,
            "m_DirApplyGroup",
            self.m_DirApplyGroup.iter().map(|g| g.to_string()),
        )?;

        {
            writer.start("prop", &[("name", "m_DirApplyScale")]);

            for scale in &self.m_DirApplyScale {
                writer.start("value", &[]);
                writer.start("prop", &[("name", "m_scale")]);

                for value in &scale.m_scale {
                    write_value(&mut writer, &value.to_string())?;
                }

                writer.end("prop");
                writer.end("value");
            }

            writer.end("prop");
        }

        write_prop(
            &mut writer,
            "m_ShadowDirIdx",
            &self.m_ShadowDirIdx.to_string(),
        )?;
        write_prop(
            &mut writer,
            "m_EnlightenLightIdx",
            &self.m_EnlightenLightIdx.to_string(),
        )?;
        write_prop(
            &mut writer,
            "m_backLightRate",
            &self.m_backLightRate.to_string(),
        )?;
        write_prop(&mut writer, "m_ShadowMove", &self.m_ShadowMove.to_string())?;

        write_prop(
            &mut writer,
            "m_LightMapShadowPow",
            &format_vec3(&self.m_LightMapShadowPow),
        )?;
        write_prop(
            &mut writer,
            "m_LightMapShadowPow2",
            &format_vec3(&self.m_LightMapShadowPow2),
        )?;

        write_prop(&mut writer, "m_SkyLight", &format_vec3(&self.m_SkyLight))?;

        write_prop(
            &mut writer,
            "m_EnlDummyCubeColor",
            &format_vec4(&self.m_EnlDummyCubeColor),
        )?;

        {
            writer.start("prop", &[("name", "m_RoomLightWork")]);

            for light in &self.m_RoomLightWork {
                light.write_xml(&mut writer)?;
            }

            writer.end("prop");
        }

        write_prop(
            &mut writer,
            "m_SSSSS_Param1",
            &format_sssss_param(&self.m_SSSSS_Param1),
        )?;

        write_prop(
            &mut writer,
            "m_diffusionParam",
            &format_diffusion_param(&self.m_diffusionParam),
        )?;

        write_prop(&mut writer, "m_WtrUvAnim", &format_vec4(&self.m_WtrUvAnim))?;
        write_prop(
            &mut writer,
            "m_WtrNormalAnim",
            &format_vec4(&self.m_WtrNormalAnim),
        )?;
        write_prop(
            &mut writer,
            "m_WtrNormalTexSeed",
            &format_vec4(&self.m_WtrNormalTexSeed),
        )?;

        write_prop(
            &mut writer,
            "m_Wtr02Param.Tile1",
            &format_vec4(&self.m_Wtr02Param.Tile1),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.Tile2",
            &format_vec4(&self.m_Wtr02Param.Tile2),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.UvAnim",
            &format_vec4(&self.m_Wtr02Param.UvAnim),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.NormalAnim",
            &format_vec4(&self.m_Wtr02Param.NormalAnim),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.NormalTexSeed",
            &format_vec4(&self.m_Wtr02Param.NormalTexSeed),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.Tide1",
            &format_vec4(&self.m_Wtr02Param.Tide1),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.Tide2",
            &format_vec4(&self.m_Wtr02Param.Tide2),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.FogNearFar",
            &format_vec4(&self.m_Wtr02Param.FogNearFar),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.FogColor1",
            &format_vec4(&self.m_Wtr02Param.FogColor1),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.FogColor2",
            &format_vec4(&self.m_Wtr02Param.FogColor2),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.FogColor3",
            &format_vec4(&self.m_Wtr02Param.FogColor3),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.AlbedoColor",
            &format_vec4(&self.m_Wtr02Param.AlbedoColor),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.Translucent",
            &format_vec4(&self.m_Wtr02Param.Translucent),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.Refract",
            &format_vec4(&self.m_Wtr02Param.Refract),
        )?;
        write_prop(
            &mut writer,
            "m_Wtr02Param.OtherParam",
            &format_vec4(&self.m_Wtr02Param.OtherParam),
        )?;
        for (i, param) in self.m_Wtr02Param.ParamVS.iter().enumerate() {
            write_prop(
                &mut writer,
                &format!("m_Wtr02Param.ParamVS[{}]", i),
                &format_vec4(param),
            )?;
        }

        write_prop(
            &mut writer,
            "m_windParam",
            &format_wind_param(&self.m_windParam),
        )?;
        write_prop(&mut writer, "m_windVec", &format_vec4(&self.m_windVec))?;

        write_prop(
            &mut writer,
            "m_VleParam",
            &format_vle_params(&self.m_VleParam),
        )?;
        write_prop(
            &mut writer,
            "m_VleStepSize",
            &format_vle_step_size(&self.m_VleStepSize),
        )?;
        write_prop(
            &mut writer,
            "m_VleColor",
            &format_vle_color(&self.m_VleColor),
        )?;

        for (i, color) in self.m_VleParticleColors.iter().enumerate() {
            write_prop(
                &mut writer,
                &format!("m_VleParticleColors[{}]", i),
                &format_vec4(color),
            )?;
        }

        write_prop(
            &mut writer,
            "m_VelocityParam",
            &format_velocity_param(&self.m_VelocityParam),
        )?;

        write_prop(
            &mut writer,
            "m_ReferenceLuminance",
            &self.m_ReferenceLuminance.to_string(),
        )?;
        write_prop(
            &mut writer,
            "m_EyeAddaptionSpeed",
            &self.m_EyeAddaptionSpeed.to_string(),
        )?;

        write_prop(
            &mut writer,
            "m_SAO_Param1",
            &format_sao_param1(&self.m_SAO_Param1),
        )?;
        write_prop(
            &mut writer,
            "m_SAO_Param2",
            &format_sao_param2(&self.m_SAO_Param2),
        )?;

        write_prop(&mut writer, "m_DryReady", &self.m_DryReady.to_string())?;
        write_prop(&mut writer, "m_DrySpeed", &self.m_DrySpeed.to_string())?;

        write_prop(
            &mut writer,
            "m_VignettoIntensity",
            &self.m_VignettoIntensity.to_string(),
        )?;
        write_prop(
            &mut writer,
            "m_VignettoGradation",
            &self.m_VignettoGradation.to_string(),
        )?;
        write_prop(
            &mut writer,
            "m_AlphaShadowLV",
            &self.m_AlphaShadowLV.to_string(),
        )?;
        write_prop(&mut writer, "m_dofType", &self.m_dofType.to_string())?;
        write_prop(
            &mut writer,
            "m_CamFrustumParam",
            &format_cam_frustum_param(&self.m_CamFrustumParam),
        )?;

        writer.end("light");

        Ok(writer.into_string())
    }
}

impl RoomLightWork {
    /// A slot from the `prop` children of a `.gad.xml` light node, by field name; every field without a prop stays uninitialised, and a scalar that does not parse becomes 0.
    pub fn from_xml_node(node: &BxmNode) -> Self {
        let mut light = Self::new();

        if let Some(text) = get_prop_text(node, "m_pos") {
            light.m_pos = parse_light_position(text);
        }
        if let Some(text) = get_prop_text(node, "m_color") {
            light.m_color = parse_light_color(text);
        }
        if let Some(text) = get_prop_text(node, "m_vleColorRate") {
            light.m_vleColorRate = parse_vle_color_rate(text);
        }

        if let Some(dist_node) = find_prop(node, "m_distance") {
            let values: Vec<f32> = get_value_elements(dist_node)
                .filter_map(|n| n.text())
                .filter_map(|t| t.trim().parse().ok())
                .collect();
            light.m_distance = parse_light_distance_from_values(&values);
        }

        if let Some(text) = get_prop_text(node, "m_DirAng") {
            light.m_DirAng = parse_light_direction(text);
        }
        if let Some(text) = get_prop_text(node, "m_effectiveDist") {
            light.m_effectiveDist = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_applyFlag") {
            light.m_applyFlag = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_lightOptionFlag") {
            light.m_lightOptionFlag = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_anmParam.m_cycle") {
            light.m_anmParam_cycle = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_anmParam.m_range") {
            light.m_anmParam_range = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_vleDistance") {
            light.m_vleDistance = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "gadFileIndex") {
            light.gadFileIndex = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "filterNo") {
            light.filterNo = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "flags") {
            light.flags = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_priority") {
            light.m_priority = text.parse().unwrap_or(0.0);
        }
        if let Some(text) = get_prop_text(node, "m_group") {
            light.m_group = text.parse().unwrap_or(0);
        }
        if let Some(text) = get_prop_text(node, "m_lightType") {
            light.m_lightType = text.parse().unwrap_or(0);
        }

        if let Some(scale_node) = find_prop(node, "m_applyScale") {
            light.m_applyScale = cLightApplyScale::from_xml_node(scale_node);
        }

        light
    }

    /// Writes the slot as a `<value>` of `prop` elements in the `.gad.xml` shape; the view-space position, random id, countdown and standing with the bounced-light system are not written.
    pub fn write_xml(&self, writer: &mut XmlWriter) -> Result<(), LightXmlError> {
        writer.start("value", &[]);

        write_prop(writer, "m_priority", &self.m_priority.to_string())?;
        write_prop(writer, "m_applyFlag", &self.m_applyFlag.to_string())?;
        write_prop(writer, "m_pos", &format_light_position(&self.m_pos))?;
        write_prop(writer, "m_color", &format_light_color(&self.m_color))?;

        write_prop_with_values(
            writer,
            "m_distance",
            [
                self.m_distance.innerRadius.to_string(),
                self.m_distance.outerRadius.to_string(),
                self.m_distance.range.to_string(),
                self.m_distance.falloff.to_string(),
            ],
        )?;

        write_prop(writer, "m_DirAng", &format_light_direction(&self.m_DirAng))?;
        write_prop(writer, "m_group", &self.m_group.to_string())?;
        self.m_applyScale.write_xml(writer, "m_applyScale")?;
        write_prop(writer, "m_lightType", &self.m_lightType.to_string())?;
        write_prop(
            writer,
            "m_lightOptionFlag",
            &self.m_lightOptionFlag.to_string(),
        )?;
        write_prop(writer, "m_effectiveDist", &self.m_effectiveDist.to_string())?;
        write_prop(
            writer,
            "m_anmParam.m_cycle",
            &self.m_anmParam_cycle.to_string(),
        )?;
        write_prop(
            writer,
            "m_anmParam.m_range",
            &self.m_anmParam_range.to_string(),
        )?;
        write_prop(
            writer,
            "m_vleColorRate",
            &format_vle_color_rate(&self.m_vleColorRate),
        )?;
        write_prop(writer, "m_vleDistance", &self.m_vleDistance.to_string())?;
        write_prop(writer, "gadFileIndex", &self.gadFileIndex.to_string())?;
        write_prop(writer, "filterNo", &self.filterNo.to_string())?;
        write_prop(writer, "flags", &self.flags.to_string())?;

        writer.end("value");
        Ok(())
    }
}
