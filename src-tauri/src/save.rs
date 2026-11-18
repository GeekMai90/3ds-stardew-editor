// [INPUT]: 本地可移动磁盘路径、SV3DS saveN.bin 二进制数据和用户输入的 UTF-8 文本
// [OUTPUT]: SaveRecord 列表、字段解析结果、备份文件和安全写回结果
// [POS]: 存档领域核心；集中维护已验证字段布局、文件头校验和跨平台扫描边界
// [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
#[cfg(target_os = "linux")]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAGIC: &[u8] = b"SDVS";
const FARMER_OFFSET: usize = 94;
const FARMER_WIDTH: usize = 32;
const FARM_WIDTH: usize = 16;
const FAVORITE_WIDTH: usize = 16;

// +---------------- name block ----------------+
// | farm name 16 | favorite 16 | padding 4 | trailer |
// +---------------------------------------------+
const NAME_FIELDS_TRAILER: &[u8] = b"\x01\x00\x0490\x05JL>KH\x02\x00\x00\x00";
const FARM_TRAILER_DISTANCE: usize = FARM_WIDTH + FAVORITE_WIDTH + 4;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRecord {
    pub save_path: String,
    pub slot: u8,
    pub file_size: u64,
    pub modified_at: u64,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteSaveRequest {
    pub save_path: String,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub save_path: String,
    pub backup_path: String,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

fn parse_fixed_text(data: &[u8], offset: usize, width: usize) -> Result<String, String> {
    let field = data
        .get(offset..offset + width)
        .ok_or_else(|| format!("存档长度不足，无法读取字段 @{}", offset))?;
    let end = field.iter().position(|byte| *byte == 0).unwrap_or(width);
    std::str::from_utf8(&field[..end])
        .map(|value| value.to_owned())
        .map_err(|_| format!("字段 @{} 不是合法 UTF-8", offset))
}

fn write_fixed_text(
    data: &mut [u8],
    offset: usize,
    width: usize,
    value: &str,
) -> Result<(), String> {
    if value.contains('\0') {
        return Err("名称不能包含 NUL 字符".to_owned());
    }
    let encoded = value.as_bytes();
    if encoded.len() >= width {
        return Err(format!(
            "名称“{}”占用 {} bytes，字段容量只有 {} bytes",
            value,
            encoded.len(),
            width - 1
        ));
    }
    let field = data
        .get_mut(offset..offset + width)
        .ok_or_else(|| format!("存档长度不足，无法写入字段 @{}", offset))?;
    field.fill(0);
    field[..encoded.len()].copy_from_slice(encoded);
    Ok(())
}

fn locate_name_fields(data: &[u8]) -> Result<(usize, usize), String> {
    let mut trailer_offset = None;
    for (offset, window) in data.windows(NAME_FIELDS_TRAILER.len()).enumerate() {
        if window != NAME_FIELDS_TRAILER {
            continue;
        }
        if trailer_offset.is_some() {
            return Err("存档中发现多个名称字段尾标记，无法安全定位字段".to_owned());
        }
        trailer_offset = Some(offset);
    }

    let trailer_offset = trailer_offset
        .ok_or_else(|| "存档中缺少名称字段尾标记，无法安全定位农场名和喜欢的事".to_owned())?;
    let farm_offset = trailer_offset
        .checked_sub(FARM_TRAILER_DISTANCE)
        .ok_or_else(|| "名称字段尾标记位置异常".to_owned())?;
    let favorite_offset = farm_offset + FARM_WIDTH;
    data.get(farm_offset..favorite_offset + FAVORITE_WIDTH)
        .ok_or_else(|| "存档长度不足，无法读取农场名和喜欢的事".to_owned())?;

    Ok((farm_offset, favorite_offset))
}

fn validate_save(data: &[u8]) -> Result<(), String> {
    if !data.starts_with(MAGIC) {
        return Err("不是有效的 SV3DS 存档：缺少 SDVS 文件头".to_owned());
    }
    locate_name_fields(data)?;
    Ok(())
}

fn slot_from_path(path: &Path) -> Option<u8> {
    let stem = path.file_stem()?.to_str()?;
    let number = stem.strip_prefix("save")?;
    if number.is_empty() || !number.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    number.parse().ok()
}

fn canonical_or_original(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn is_supported_save_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("bin"))
        && slot_from_path(path).is_some()
        && path
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("sdv3ds"))
}

fn parse_save(path: &Path) -> Option<SaveRecord> {
    let path = canonical_or_original(path);
    let slot = slot_from_path(&path)?;
    let data = fs::read(&path).ok()?;
    validate_save(&data).ok()?;
    let (farm_offset, favorite_offset) = locate_name_fields(&data).ok()?;
    let metadata = fs::metadata(&path).ok()?;
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or_default();

    Some(SaveRecord {
        save_path: path.to_string_lossy().into_owned(),
        slot,
        file_size: metadata.len(),
        modified_at,
        farmer_name: parse_fixed_text(&data, FARMER_OFFSET, FARMER_WIDTH).ok()?,
        farm_name: parse_fixed_text(&data, farm_offset, FARM_WIDTH).ok()?,
        favorite_thing: parse_fixed_text(&data, favorite_offset, FAVORITE_WIDTH).ok()?,
    })
}

fn save_directories(root: &Path) -> Vec<PathBuf> {
    let candidates = [
        root.join("3DS/sdv3ds"),
        root.join("3ds/sdv3ds"),
        root.join("sdv3ds"),
        root.to_path_buf(),
    ];
    let mut seen = HashSet::new();
    candidates
        .into_iter()
        .filter_map(|path| {
            if !path.is_dir() {
                return None;
            }
            let resolved = canonical_or_original(&path);
            seen.insert(resolved.clone()).then_some(resolved)
        })
        .collect()
}

fn collect_saves(root: &Path) -> Vec<SaveRecord> {
    let mut records = Vec::new();
    for directory in save_directories(root) {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file()
                || !path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("bin"))
            {
                continue;
            }
            if !path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| stem.starts_with("save"))
            {
                continue;
            }
            if let Some(record) = parse_save(&path) {
                if !records
                    .iter()
                    .any(|item: &SaveRecord| item.save_path == record.save_path)
                {
                    records.push(record);
                }
            }
        }
    }
    records.sort_by_key(|record| record.slot);
    records
}

fn standard_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();

    #[cfg(target_os = "macos")]
    if let Ok(entries) = fs::read_dir("/Volumes") {
        roots.extend(entries.flatten().map(|entry| entry.path()));
    }

    #[cfg(target_os = "windows")]
    for letter in b'A'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", letter as char));
        if root.is_dir() {
            roots.push(root);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(user) = env::var("USER") {
            roots.push(PathBuf::from(format!("/media/{user}")));
            roots.push(PathBuf::from(format!("/run/media/{user}")));
        }
        roots.push(PathBuf::from("/mnt"));
        roots.push(PathBuf::from("/media"));
    }

    roots
}

pub fn scan_saves() -> Result<Vec<SaveRecord>, String> {
    let mut records = Vec::new();
    for root in standard_roots() {
        for record in collect_saves(&root) {
            if !records
                .iter()
                .any(|item: &SaveRecord| item.save_path == record.save_path)
            {
                records.push(record);
            }
        }
    }
    records.sort_by_key(|record| record.slot);
    Ok(records)
}

pub fn scan_saves_in_root(root: &str) -> Result<Vec<SaveRecord>, String> {
    let path = PathBuf::from(root);
    if !path.is_dir() {
        return Err("选择的目录不存在或不可读取".to_owned());
    }
    Ok(collect_saves(&path))
}

fn backup_path(path: &Path) -> Result<PathBuf, String> {
    let parent = path.parent().ok_or_else(|| "存档没有父目录".to_owned())?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "无法读取存档文件名".to_owned())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "系统时间异常".to_owned())?
        .as_secs();
    let mut candidate = parent.join(format!("{name}.bak-{timestamp}"));
    let mut suffix = 1u32;
    while candidate.exists() {
        candidate = parent.join(format!("{name}.bak-{timestamp}-{suffix}"));
        suffix += 1;
    }
    Ok(candidate)
}

pub fn write_save(request: WriteSaveRequest) -> Result<WriteResult, String> {
    let path = PathBuf::from(&request.save_path);
    if !is_supported_save_path(&path) {
        return Err("只允许写回 sdv3ds 目录中的 saveN.bin 文件".to_owned());
    }
    let mut data = fs::read(&path).map_err(|error| format!("读取存档失败：{error}"))?;
    validate_save(&data)?;
    let (farm_offset, favorite_offset) = locate_name_fields(&data)?;

    write_fixed_text(&mut data, FARMER_OFFSET, FARMER_WIDTH, &request.farmer_name)?;
    write_fixed_text(&mut data, farm_offset, FARM_WIDTH, &request.farm_name)?;
    write_fixed_text(
        &mut data,
        favorite_offset,
        FAVORITE_WIDTH,
        &request.favorite_thing,
    )?;

    let backup = backup_path(&path)?;
    fs::copy(&path, &backup).map_err(|error| format!("创建原存档备份失败：{error}"))?;
    fs::write(&path, &data).map_err(|error| {
        format!(
            "写回存档失败，原文件备份在：{}；原因：{error}",
            backup.display()
        )
    })?;

    let written = fs::read(&path).map_err(|error| format!("回读存档失败：{error}"))?;
    validate_save(&written)?;
    let (farm_offset, favorite_offset) = locate_name_fields(&written)?;
    let farmer_name = parse_fixed_text(&written, FARMER_OFFSET, FARMER_WIDTH)?;
    let farm_name = parse_fixed_text(&written, farm_offset, FARM_WIDTH)?;
    let favorite_thing = parse_fixed_text(&written, favorite_offset, FAVORITE_WIDTH)?;

    Ok(WriteResult {
        save_path: request.save_path,
        backup_path: backup.to_string_lossy().into_owned(),
        farmer_name,
        farm_name,
        favorite_thing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_save() -> (Vec<u8>, usize, usize) {
        let trailer_offset = 256;
        let mut data = vec![0u8; trailer_offset + NAME_FIELDS_TRAILER.len()];
        data[..MAGIC.len()].copy_from_slice(MAGIC);
        data[trailer_offset..].copy_from_slice(NAME_FIELDS_TRAILER);
        let (farm_offset, favorite_offset) = locate_name_fields(&data).unwrap();
        (data, farm_offset, favorite_offset)
    }

    #[test]
    fn reads_and_writes_utf8_fixed_fields() {
        let (mut data, farm_offset, favorite_offset) = synthetic_save();
        write_fixed_text(&mut data, FARMER_OFFSET, FARMER_WIDTH, "麦麦").unwrap();
        write_fixed_text(&mut data, farm_offset, FARM_WIDTH, "四岔林场").unwrap();
        write_fixed_text(&mut data, favorite_offset, FAVORITE_WIDTH, "发呆").unwrap();

        assert_eq!(
            parse_fixed_text(&data, FARMER_OFFSET, FARMER_WIDTH).unwrap(),
            "麦麦"
        );
        assert_eq!(
            parse_fixed_text(&data, farm_offset, FARM_WIDTH).unwrap(),
            "四岔林场"
        );
        assert_eq!(
            parse_fixed_text(&data, favorite_offset, FAVORITE_WIDTH).unwrap(),
            "发呆"
        );
    }

    #[test]
    fn rejects_values_that_do_not_fit_in_bytes() {
        let (mut data, _, favorite_offset) = synthetic_save();
        let too_long = "一二三四五六";
        assert!(write_fixed_text(&mut data, favorite_offset, FAVORITE_WIDTH, too_long).is_err());
    }

    #[test]
    fn validates_magic_and_minimum_length() {
        assert!(validate_save(b"not-a-save").is_err());
        let (data, _, _) = synthetic_save();
        assert!(validate_save(&data).is_ok());
    }

    #[test]
    fn locates_the_verified_sv3ds_name_block() {
        assert_eq!(FARMER_OFFSET, 94);
        let (data, farm_offset, favorite_offset) = synthetic_save();
        let trailer_offset = data
            .windows(NAME_FIELDS_TRAILER.len())
            .position(|window| window == NAME_FIELDS_TRAILER)
            .unwrap();
        assert_eq!(trailer_offset - farm_offset, FARM_TRAILER_DISTANCE);
        assert_eq!(favorite_offset, farm_offset + FARM_WIDTH);
    }

    #[cfg(unix)]
    #[test]
    fn deduplicates_case_aliases_to_same_save_directory() {
        let root = std::env::temp_dir().join(format!(
            "3ds-stardew-editor-scan-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let primary = root.join("3DS/sdv3ds");
        fs::create_dir_all(&primary).unwrap();
        let alias = root.join("3ds");
        if !alias.exists() {
            std::os::unix::fs::symlink(root.join("3DS"), &alias).unwrap();
        }

        let directories = save_directories(&root);
        let canonical = fs::canonicalize(&primary).unwrap();
        assert_eq!(
            directories
                .iter()
                .filter(|path| path.as_path() == canonical.as_path())
                .count(),
            1
        );

        fs::remove_dir_all(root).unwrap();
    }
}
