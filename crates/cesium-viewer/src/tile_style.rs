//! Subset evaluator for Cesium 3D Tiles styling (`Cesium3DTileStyle`).
//!
//! Supports `color` and `show` expressions with `conditions`, `isExactClass`,
//! `isClass`, `getExactClassName`, `${property}` lookups (including
//! `3DTILES_batch_table_hierarchy`), boolean/comparison operators, and CSS/RGB
//! color constructors.

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct TileStyle {
    color: Option<StyleExpr>,
    show: Option<StyleExpr>,
    pub color_blend_mode: u32,
    pub color_blend_amount: f32,
    pub unlit: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum StyleExpr {
    Constant(String),
    Bool(bool),
    Conditions(Vec<(String, String)>),
}

#[derive(Clone, Debug, PartialEq)]
enum EvalVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Color([f32; 4]),
}

impl TileStyle {
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let obj = value
            .as_object()
            .ok_or_else(|| "TileStyle must be a JSON object".to_string())?;
        let color = obj.get("color").map(parse_style_expr).transpose()?;
        let show = obj.get("show").map(parse_style_expr).transpose()?;
        let color_blend_mode = match obj
            .get("colorBlendMode")
            .and_then(Value::as_str)
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("replace") => 1,
            Some("mix") => 2,
            _ => 0,
        };
        let color_blend_amount = obj
            .get("colorBlendAmount")
            .and_then(Value::as_f64)
            .map(|v| (v as f32).clamp(0.0, 1.0))
            .unwrap_or(0.5);
        let unlit = obj.get("unlit").and_then(Value::as_bool).unwrap_or(false);
        Ok(Self {
            color,
            show,
            color_blend_mode,
            color_blend_amount,
            unlit,
        })
    }

    pub fn evaluate_feature(&self, feature_id: u32, metadata: &Value) -> (bool, Option<[f32; 4]>) {
        self.evaluate_feature_with_hierarchy(feature_id, metadata, None)
    }

    pub fn evaluate_feature_with_hierarchy(
        &self,
        feature_id: u32,
        metadata: &Value,
        bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
    ) -> (bool, Option<[f32; 4]>) {
        let visible = match &self.show {
            Some(expr) => match eval_style_expr(expr, feature_id as usize, metadata, bth) {
                EvalVal::Bool(b) => b,
                EvalVal::Num(n) => n != 0.0,
                _ => true,
            },
            None => true,
        };
        let color = match &self.color {
            Some(expr) => match eval_style_expr(expr, feature_id as usize, metadata, bth) {
                EvalVal::Color(c) => Some(c),
                _ => None,
            },
            None => None,
        };
        (visible, color)
    }
}

fn parse_style_expr(value: &Value) -> Result<StyleExpr, String> {
    match value {
        Value::Bool(b) => Ok(StyleExpr::Bool(*b)),
        Value::String(s) => Ok(StyleExpr::Constant(s.clone())),
        Value::Object(map) => {
            let conds = map
                .get("conditions")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "style object must have conditions array".to_string())?;
            let mut out = Vec::with_capacity(conds.len());
            for pair in conds {
                let arr = pair
                    .as_array()
                    .filter(|a| a.len() >= 2)
                    .ok_or_else(|| "condition entry must be [cond, expr]".to_string())?;
                let c = arr[0].as_str().unwrap_or("false").to_string();
                let e = arr[1].as_str().unwrap_or("color('white')").to_string();
                out.push((c, e));
            }
            Ok(StyleExpr::Conditions(out))
        }
        _ => Err("unsupported style expression".to_string()),
    }
}

fn eval_style_expr(
    expr: &StyleExpr,
    feature_id: usize,
    metadata: &Value,
    bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
) -> EvalVal {
    match expr {
        StyleExpr::Bool(b) => EvalVal::Bool(*b),
        StyleExpr::Constant(s) => eval_expr(s, feature_id, metadata, bth),
        StyleExpr::Conditions(conds) => {
            for (cond, res) in conds {
                if as_bool(&eval_expr(cond, feature_id, metadata, bth)) {
                    return eval_expr(res, feature_id, metadata, bth);
                }
            }
            EvalVal::Null
        }
    }
}

fn as_bool(v: &EvalVal) -> bool {
    match v {
        EvalVal::Bool(b) => *b,
        EvalVal::Num(n) => *n != 0.0 && !n.is_nan(),
        EvalVal::Str(s) => !s.is_empty(),
        EvalVal::Null => false,
        EvalVal::Color(_) => true,
    }
}

fn as_num(v: &EvalVal) -> Option<f64> {
    match v {
        EvalVal::Num(n) => Some(*n),
        EvalVal::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        EvalVal::Str(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

fn eval_expr(
    raw: &str,
    feature_id: usize,
    metadata: &Value,
    bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
) -> EvalVal {
    let s = raw.trim();
    if s.is_empty() || s == "null" || s == "undefined" {
        return EvalVal::Null;
    }
    if s == "true" {
        return EvalVal::Bool(true);
    }
    if s == "false" {
        return EvalVal::Bool(false);
    }
    if let Some((cond, rest)) = split_top_level(s, "?") {
        if let Some((when_true, when_false)) = split_top_level(rest, ":") {
            return if as_bool(&eval_expr(cond, feature_id, metadata, bth)) {
                eval_expr(when_true, feature_id, metadata, bth)
            } else {
                eval_expr(when_false, feature_id, metadata, bth)
            };
        }
    }
    if let Some((lhs, rhs)) = split_top_level(s, "||") {
        return EvalVal::Bool(
            as_bool(&eval_expr(lhs, feature_id, metadata, bth))
                || as_bool(&eval_expr(rhs, feature_id, metadata, bth)),
        );
    }
    if let Some((lhs, rhs)) = split_top_level(s, "&&") {
        return EvalVal::Bool(
            as_bool(&eval_expr(lhs, feature_id, metadata, bth))
                && as_bool(&eval_expr(rhs, feature_id, metadata, bth)),
        );
    }
    for op in ["===", "!==", "==", "!=", ">=", "<=", ">", "<"] {
        if let Some((lhs, rhs)) = split_top_level(s, op) {
            let l = eval_expr(lhs, feature_id, metadata, bth);
            let r = eval_expr(rhs, feature_id, metadata, bth);
            return EvalVal::Bool(compare_vals(op, &l, &r));
        }
    }
    for op in ["+", "-"] {
        if let Some((lhs, rhs)) = split_top_level(s, op) {
            let l_trim = lhs.trim();
            if !l_trim.is_empty()
                && !l_trim.ends_with(['e', 'E', '+', '-', '*', '/', '%', '('])
            {
                if let (Some(l), Some(r)) = (
                    as_num(&eval_expr(lhs, feature_id, metadata, bth)),
                    as_num(&eval_expr(rhs, feature_id, metadata, bth)),
                ) {
                    return EvalVal::Num(if op == "+" { l + r } else { l - r });
                }
            }
        }
    }
    for op in ["*", "/", "%"] {
        if let Some((lhs, rhs)) = split_top_level(s, op) {
            if let (Some(l), Some(r)) = (
                as_num(&eval_expr(lhs, feature_id, metadata, bth)),
                as_num(&eval_expr(rhs, feature_id, metadata, bth)),
            ) {
                return match op {
                    "*" => EvalVal::Num(l * r),
                    "/" if r != 0.0 => EvalVal::Num(l / r),
                    "%" if r != 0.0 => EvalVal::Num(l % r),
                    _ => EvalVal::Null,
                };
            }
        }
    }
    if let Some(rest) = s.strip_prefix('!') {
        if !rest.starts_with('=') {
            return EvalVal::Bool(!as_bool(&eval_expr(rest, feature_id, metadata, bth)));
        }
    }
    if s.starts_with('(') && s.ends_with(')') && matching_outer_parens(s) {
        return eval_expr(&s[1..s.len() - 1], feature_id, metadata, bth);
    }
    if (s.starts_with('\'') && s.ends_with('\'')) || (s.starts_with('"') && s.ends_with('"')) {
        return EvalVal::Str(s[1..s.len() - 1].to_string());
    }
    if let Some(inner) = s.strip_prefix("${").and_then(|v| v.strip_suffix('}')) {
        let prop = normalize_feature_prop(inner.trim());
        return lookup_property(prop, feature_id, metadata, bth);
    }
    if let Ok(n) = s.parse::<f64>() {
        return EvalVal::Num(n);
    }
    if let Some((name, args_str)) = parse_call(s) {
        let args = split_args(args_str);
        return eval_call(name, &args, feature_id, metadata, bth);
    }
    EvalVal::Null
}

fn eval_call(
    name: &str,
    args: &[&str],
    feature_id: usize,
    metadata: &Value,
    bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
) -> EvalVal {
    match name {
        "isExactClass" => {
            let target = args
                .first()
                .map(|a| eval_expr(a, feature_id, metadata, bth))
                .and_then(|v| match v {
                    EvalVal::Str(s) => Some(s),
                    _ => None,
                });
            let actual = if let Some(hierarchy) = bth {
                hierarchy.get_class_name(feature_id).map(|s| s.to_string())
            } else {
                hierarchy_exact_class(feature_id, metadata)
            };
            EvalVal::Bool(target.is_some() && target.as_deref() == actual.as_deref())
        }
        "isClass" => {
            let target = args
                .first()
                .map(|a| eval_expr(a, feature_id, metadata, bth))
                .and_then(|v| match v {
                    EvalVal::Str(s) => Some(s),
                    _ => None,
                });
            let ok = if let Some(hierarchy) = bth {
                target
                    .as_deref()
                    .is_some_and(|t| hierarchy.is_class(feature_id, t))
            } else {
                target
                    .as_deref()
                    .is_some_and(|t| hierarchy_is_class(feature_id, t, metadata))
            };
            EvalVal::Bool(ok)
        }
        "getExactClassName" => {
            let actual = if let Some(hierarchy) = bth {
                hierarchy.get_class_name(feature_id).map(|s| s.to_string())
            } else {
                hierarchy_exact_class(feature_id, metadata)
            };
            match actual {
                Some(name) => EvalVal::Str(name),
                None => EvalVal::Null,
            }
        }
        "color" => {
            let spec = args
                .first()
                .map(|a| eval_expr(a, feature_id, metadata, bth))
                .and_then(|v| match v {
                    EvalVal::Str(s) => Some(s),
                    _ => None,
                })
                .unwrap_or_else(|| "white".to_string());
            let mut rgba = parse_css_color(&spec).unwrap_or([1.0, 1.0, 1.0, 1.0]);
            if let Some(alpha_arg) = args.get(1) {
                if let Some(a) = as_num(&eval_expr(alpha_arg, feature_id, metadata, bth)) {
                    rgba[3] = a.clamp(0.0, 1.0) as f32;
                }
            }
            EvalVal::Color(rgba)
        }
        "rgb" | "rgba" => {
            let r = args
                .first()
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(255.0) as f32
                / 255.0;
            let g = args
                .get(1)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(255.0) as f32
                / 255.0;
            let b = args
                .get(2)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(255.0) as f32
                / 255.0;
            let a = args
                .get(3)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(1.0) as f32;
            EvalVal::Color([
                srgb_to_linear(r.clamp(0.0, 1.0)),
                srgb_to_linear(g.clamp(0.0, 1.0)),
                srgb_to_linear(b.clamp(0.0, 1.0)),
                a.clamp(0.0, 1.0),
            ])
        }
        "vec4" => {
            let x = args
                .first()
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(1.0) as f32;
            let y = args
                .get(1)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(1.0) as f32;
            let z = args
                .get(2)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(1.0) as f32;
            let w = args
                .get(3)
                .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
                .unwrap_or(1.0) as f32;
            EvalVal::Color([x, y, z, w])
        }
        "Number" => args
            .first()
            .and_then(|a| as_num(&eval_expr(a, feature_id, metadata, bth)))
            .map_or(EvalVal::Null, EvalVal::Num),
        "Boolean" => args
            .first()
            .map(|a| EvalVal::Bool(as_bool(&eval_expr(a, feature_id, metadata, bth))))
            .unwrap_or(EvalVal::Bool(false)),
        _ => EvalVal::Null,
    }
}

fn compare_vals(op: &str, l: &EvalVal, r: &EvalVal) -> bool {
    match op {
        "===" => match (l, r) {
            (EvalVal::Null, EvalVal::Null) => true,
            (EvalVal::Bool(a), EvalVal::Bool(b)) => a == b,
            (EvalVal::Num(a), EvalVal::Num(b)) => a == b,
            (EvalVal::Str(a), EvalVal::Str(b)) => a == b,
            _ => match (as_num(l), as_num(r)) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            },
        },
        "==" => match (l, r) {
            (EvalVal::Null, EvalVal::Null) => true,
            (EvalVal::Bool(a), EvalVal::Bool(b)) => a == b,
            (EvalVal::Num(a), EvalVal::Num(b)) => a == b,
            (EvalVal::Str(a), EvalVal::Str(b)) => a == b,
            _ => match (as_num(l), as_num(r)) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            },
        },
        "!==" => !compare_vals("===", l, r),
        "!=" => !compare_vals("==", l, r),
        ">=" => match (as_num(l), as_num(r)) {
            (Some(a), Some(b)) => a >= b,
            _ => false,
        },
        "<=" => match (as_num(l), as_num(r)) {
            (Some(a), Some(b)) => a <= b,
            _ => false,
        },
        ">" => match (as_num(l), as_num(r)) {
            (Some(a), Some(b)) => a > b,
            _ => false,
        },
        "<" => match (as_num(l), as_num(r)) {
            (Some(a), Some(b)) => a < b,
            _ => false,
        },
        _ => false,
    }
}

fn normalize_feature_prop(raw: &str) -> &str {
    let t = raw.trim();
    if let Some(rest) = t.strip_prefix("feature.") {
        return rest.trim();
    }
    if let Some(inner) = t.strip_prefix("feature[").and_then(|v| v.strip_suffix(']')) {
        let inner = inner.trim();
        if (inner.starts_with('\'') && inner.ends_with('\''))
            || (inner.starts_with('"') && inner.ends_with('"'))
        {
            return &inner[1..inner.len() - 1];
        }
        return inner;
    }
    t
}

fn json_to_eval(v: &Value) -> EvalVal {
    match v {
        Value::Null => EvalVal::Null,
        Value::Bool(b) => EvalVal::Bool(*b),
        Value::Number(n) => n.as_f64().map_or(EvalVal::Null, EvalVal::Num),
        Value::String(s) => EvalVal::Str(s.clone()),
        _ => EvalVal::Null,
    }
}

fn lookup_property(
    name: &str,
    feature_id: usize,
    metadata: &Value,
    bth: Option<&cesium_renderer::batch_table_hierarchy::BatchTableHierarchy>,
) -> EvalVal {
    if let Some(val) = metadata.get(name).and_then(|v| v.get(feature_id)) {
        return json_to_eval(val);
    }
    if let Some(hierarchy) = bth {
        if let Some(val) = hierarchy.get_property(feature_id, name) {
            return json_to_eval(&val);
        }
    } else if let Some(bth_json) = metadata
        .get("extensions")
        .and_then(|e| e.get("3DTILES_batch_table_hierarchy"))
    {
        if let Ok(hierarchy) =
            cesium_renderer::batch_table_hierarchy::BatchTableHierarchy::new(Some(bth_json), None)
        {
            if let Some(val) = hierarchy.get_property(feature_id, name) {
                return json_to_eval(&val);
            }
        }
    }
    EvalVal::Null
}



fn hierarchy_exact_class(feature_id: usize, metadata: &Value) -> Option<String> {
    let bth = metadata
        .get("extensions")?
        .get("3DTILES_batch_table_hierarchy")?;
    let hierarchy =
        cesium_renderer::batch_table_hierarchy::BatchTableHierarchy::new(Some(bth), None).ok()?;
    hierarchy.get_class_name(feature_id).map(|s| s.to_string())
}

fn hierarchy_is_class(feature_id: usize, target: &str, metadata: &Value) -> bool {
    let Some(bth) = metadata
        .get("extensions")
        .and_then(|e| e.get("3DTILES_batch_table_hierarchy"))
    else {
        return false;
    };
    if let Ok(hierarchy) =
        cesium_renderer::batch_table_hierarchy::BatchTableHierarchy::new(Some(bth), None)
    {
        return hierarchy.is_class(feature_id, target);
    }
    false
}

fn split_top_level<'a>(s: &'a str, op: &str) -> Option<(&'a str, &'a str)> {
    let bytes = s.as_bytes();
    let op_bytes = op.as_bytes();
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i + op_bytes.len() <= bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q && (i == 0 || bytes[i - 1] != b'\\') {
                quote = None;
            }
            i += 1;
            continue;
        }
        match b {
            b'\'' | b'"' => quote = Some(b),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && &bytes[i..i + op_bytes.len()] == op_bytes => {
                // Avoid matching `=` inside `===` or `!` inside `!==` when op is shorter
                if (op == ">" || op == "<") && bytes.get(i + 1) == Some(&b'=') {
                    i += 2;
                    continue;
                }
                return Some((&s[..i], &s[i + op_bytes.len()..]));
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn matching_outer_parens(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    for (i, &b) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if b == q && (i == 0 || bytes[i - 1] != b'\\') {
                quote = None;
            }
            continue;
        }
        match b {
            b'\'' | b'"' => quote = Some(b),
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 && i + 1 < bytes.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn parse_call(s: &str) -> Option<(&str, &str)> {
    let open = s.find('(')?;
    if !s.ends_with(')') {
        return None;
    }
    let name = s[..open].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some((name, &s[open + 1..s.len() - 1]))
}

fn split_args(s: &str) -> Vec<&str> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if let Some(q) = quote {
            if b == q && (i == 0 || bytes[i - 1] != b'\\') {
                quote = None;
            }
            continue;
        }
        match b {
            b'\'' | b'"' => quote = Some(b),
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn parse_css_color(spec: &str) -> Option<[f32; 4]> {
    let s = spec.trim().to_ascii_lowercase();
    if let Some(inner) = s
        .strip_prefix("rgb(")
        .and_then(|v| v.strip_suffix(')'))
        .or_else(|| s.strip_prefix("rgba(").and_then(|v| v.strip_suffix(')')))
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() >= 3 {
            let parse_ch = |p: &str| -> Option<f32> {
                if let Some(pct) = p.strip_suffix('%') {
                    Some((pct.trim().parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0))
                } else {
                    Some((p.parse::<f32>().ok()? / 255.0).clamp(0.0, 1.0))
                }
            };
            let r = parse_ch(parts[0])?;
            let g = parse_ch(parts[1])?;
            let b = parse_ch(parts[2])?;
            let a = if parts.len() >= 4 {
                parts[3].parse::<f32>().ok()?.clamp(0.0, 1.0)
            } else {
                1.0
            };
            return Some([srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), a]);
        }
    }
    if let Some(hex) = s.strip_prefix('#') {
        let (r, g, b, a) = match hex.len() {
            3 => (
                u8::from_str_radix(&hex[0..1], 16).ok()? * 17,
                u8::from_str_radix(&hex[1..2], 16).ok()? * 17,
                u8::from_str_radix(&hex[2..3], 16).ok()? * 17,
                255,
            ),
            6 => (
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
                255,
            ),
            8 => (
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
                u8::from_str_radix(&hex[6..8], 16).ok()?,
            ),
            _ => return None,
        };
        return Some([
            srgb_to_linear(r as f32 / 255.0),
            srgb_to_linear(g as f32 / 255.0),
            srgb_to_linear(b as f32 / 255.0),
            a as f32 / 255.0,
        ]);
    }
    let (r, g, b, a) = match s.as_str() {
        "white" => (255, 255, 255, 255),
        "black" => (0, 0, 0, 255),
        "red" => (255, 0, 0, 255),
        "green" => (0, 128, 0, 255),
        "lime" => (0, 255, 0, 255),
        "blue" => (0, 0, 255, 255),
        "yellow" => (255, 255, 0, 255),
        "orange" => (255, 165, 0, 255),
        "purple" => (128, 0, 128, 255),
        "cyan" | "aqua" => (0, 255, 255, 255),
        "magenta" | "fuchsia" => (255, 0, 255, 255),
        "gray" | "grey" => (128, 128, 128, 255),
        "lightgray" | "lightgrey" => (211, 211, 211, 255),
        "darkgray" | "darkgrey" => (169, 169, 169, 255),
        "silver" => (192, 192, 192, 255),
        "navy" => (0, 0, 128, 255),
        "teal" => (0, 128, 128, 255),
        "maroon" => (128, 0, 0, 255),
        "olive" => (128, 128, 0, 255),
        "coral" => (255, 127, 80, 255),
        "gold" => (255, 215, 0, 255),
        "pink" => (255, 192, 203, 255),
        "brown" => (165, 42, 42, 255),
        "lightblue" => (173, 216, 230, 255),
        "lightgreen" => (144, 238, 144, 255),
        "darkblue" => (0, 0, 139, 255),
        "darkred" => (139, 0, 0, 255),
        "skyblue" => (135, 206, 235, 255),
        "tan" => (210, 180, 140, 255),
        "beige" => (245, 245, 220, 255),
        "wheat" => (245, 222, 179, 255),
        "burlywood" => (222, 184, 135, 255),
        "chocolate" => (210, 105, 30, 255),
        "sienna" => (160, 82, 45, 255),
        "saddlebrown" => (139, 69, 19, 255),
        "sandybrown" => (244, 164, 96, 255),
        "peru" => (205, 133, 63, 255),
        "rosybrown" => (188, 143, 143, 255),
        "goldenrod" => (218, 165, 32, 255),
        "khaki" => (240, 230, 140, 255),
        "linen" => (250, 240, 230, 255),
        "ivory" => (255, 255, 240, 255),
        "cornsilk" => (255, 248, 220, 255),
        "aliceblue" => (240, 248, 255, 255),
        "whitesmoke" => (245, 245, 245, 255),
        "snow" => (255, 250, 250, 255),
        "gainsboro" => (220, 220, 220, 255),
        "dimgray" | "dimgrey" => (105, 105, 105, 255),
        "slategray" | "slategrey" => (112, 128, 144, 255),
        "lightslategray" | "lightslategrey" => (119, 136, 153, 255),
        "darkslategray" | "darkslategrey" => (47, 79, 79, 255),
        "lightsteelblue" => (176, 196, 222, 255),
        "steelblue" => (70, 130, 180, 255),
        "cadetblue" => (95, 158, 160, 255),
        "cornflowerblue" => (100, 149, 237, 255),
        "lightskyblue" => (135, 206, 250, 255),
        "dodgerblue" => (30, 144, 255, 255),
        "royalblue" => (65, 105, 225, 255),
        "midnightblue" => (25, 25, 112, 255),
        "seagreen" => (46, 139, 87, 255),
        "darkolivegreen" => (85, 107, 47, 255),
        "darkseagreen" => (143, 188, 143, 255),
        "firebrick" => (178, 34, 34, 255),
        "indianred" => (205, 92, 92, 255),
        "tomato" => (255, 99, 71, 255),
        "salmon" => (250, 128, 114, 255),
        "transparent" => (0, 0, 0, 0),
        _ => return None,
    };
    Some([
        srgb_to_linear(r as f32 / 255.0),
        srgb_to_linear(g as f32 / 255.0),
        srgb_to_linear(b as f32 / 255.0),
        a as f32 / 255.0,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn evaluates_batch_table_hierarchy_and_properties() {
        let meta = json!({
            "height": [5.0, 12.0, 20.0],
            "extensions": {
                "3DTILES_batch_table_hierarchy": {
                    "instancesLength": 4,
                    "classes": [
                        { "name": "doorknob", "length": 1, "instances": { "knob": ["brass"] } },
                        { "name": "door", "length": 1, "instances": { "door_name": ["front"] } },
                        { "name": "building", "length": 2, "instances": { "building_name": ["building0", "building1"] } }
                    ],
                    "classIds": [0, 1, 2, 2],
                    "parentIds": [1, 2, 2, 3]
                }
            }
        });
        let style = TileStyle::from_json(&json!({
            "color": {
                "conditions": [
                    ["isExactClass('door')", "color('orange')"],
                    ["${building_name} === 'building0'", "color('purple')"],
                    ["true", "color('white')"]
                ]
            },
            "show": "${height} >= 5"
        }))
        .unwrap();

        let (v0, c0) = style.evaluate_feature(0, &meta);
        assert!(v0);
        assert_eq!(c0, parse_css_color("purple")); // doorknob inherits building0!

        let (v1, c1) = style.evaluate_feature(1, &meta);
        assert!(v1);
        assert_eq!(c1, parse_css_color("orange")); // exact class door!

        let (v2, c2) = style.evaluate_feature(2, &meta);
        assert!(v2);
        assert_eq!(c2, parse_css_color("purple")); // building0!
    }

    #[test]
    fn evaluates_osm_buildings_default_style() {
        let meta = json!({
            "cesium#color": ["#aabbcc", "tan", null]
        });
        let style = TileStyle::from_json(&json!({
            "color": "Boolean(${feature['cesium#color']}) ? color(${feature['cesium#color']}) : color('#ffffff')"
        }))
        .unwrap();
        assert_eq!(style.evaluate_feature(0, &meta).1, parse_css_color("#aabbcc"));
        assert_eq!(style.evaluate_feature(1, &meta).1, parse_css_color("tan"));
        assert_eq!(style.evaluate_feature(2, &meta).1, parse_css_color("#ffffff"));
    }

    #[test]
    fn evaluates_vector_3d_tiles_style() {
        let meta = json!({
            "cnstrct_yr": [1970, 1994, 0, Value::Null]
        });
        let style = TileStyle::from_json(&json!({
            "color": {
                "conditions": [
                    ["Number(${cnstrct_yr}) === 0 || ${cnstrct_yr} === null", "color('grey', 0.6)"],
                    ["Number(${cnstrct_yr}) < 1900", "color('#4b0082', 0.8)"],
                    ["Number(${cnstrct_yr}) < 1940", "color('#0000cd', 0.8)"],
                    ["Number(${cnstrct_yr}) < 1970", "color('#008080', 0.8)"],
                    ["Number(${cnstrct_yr}) < 1990", "color('#228b22', 0.8)"],
                    ["Number(${cnstrct_yr}) < 2000", "color('#ffd700', 0.8)"],
                    ["Number(${cnstrct_yr}) < 2010", "color('#ff8c00', 0.8)"],
                    ["true", "color('#ff3300', 0.8)"]
                ]
            }
        })).unwrap();
        let (_v0, c0) = style.evaluate_feature(0, &meta);
        println!("Feature 0 (1970): {:?}", c0);
        let (_v2, c2) = style.evaluate_feature(2, &meta);
        println!("Feature 2 (0): {:?}", c2);
        assert_eq!(c0, Some([0.015996292, 0.2581829, 0.015996292, 0.8]));
    }

    #[test]
    fn evaluates_modulo_operator() {
        let meta = json!({
            "id": [0, 1, 2, 3]
        });
        let style = TileStyle::from_json(&json!({
            "color": {
                "conditions": [
                    ["${id} === 1", "color('yellow')"],
                    ["${id} % 2 === 0", "rgba(255, 255, 255, 0.5)"],
                    ["true", "rgba(255, 255, 255, 1.0)"]
                ]
            }
        }))
        .unwrap();
        assert_eq!(style.evaluate_feature(0, &meta).1, Some([1.0, 1.0, 1.0, 0.5]));
        assert_eq!(style.evaluate_feature(1, &meta).1, parse_css_color("yellow"));
        assert_eq!(style.evaluate_feature(2, &meta).1, Some([1.0, 1.0, 1.0, 0.5]));
        assert_eq!(style.evaluate_feature(3, &meta).1, Some([1.0, 1.0, 1.0, 1.0]));
    }
}
