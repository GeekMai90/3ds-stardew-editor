// [INPUT]: 可移动磁盘路径、SV3DS 二进制存档或 Switch JKSV ZIP 存档，以及用户输入的 UTF-8 文本
// [OUTPUT]: 统一的存档记录、格式分派、备份/输出结果与 Tauri 命令所需的序列化模型
// [POS]: 存档应用层；只负责发现来源、选择格式适配器和统一结果，不承载具体字节格式
// [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md

mod sv3ds;
mod switch;

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
#[cfg(target_os = "linux")]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SaveFormat {
    #[serde(rename = "sv3ds")]
    Sv3ds,
    #[serde(rename = "switchJksv")]
    SwitchJksv,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaveFields {
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedSave {
    pub save_path: PathBuf,
    pub entry_path: Option<String>,
    pub format: SaveFormat,
    pub slot: Option<u8>,
    pub display_name: String,
    pub file_size: u64,
    pub modified_at: u64,
    pub fields: SaveFields,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveRecord {
    pub save_path: String,
    pub entry_path: Option<String>,
    pub format: SaveFormat,
    pub slot: Option<u8>,
    pub display_name: String,
    pub file_size: u64,
    pub modified_at: u64,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

impl From<ParsedSave> for SaveRecord {
    fn from(save: ParsedSave) -> Self {
        Self {
            save_path: save.save_path.to_string_lossy().into_owned(),
            entry_path: save.entry_path,
            format: save.format,
            slot: save.slot,
            display_name: save.display_name,
            file_size: save.file_size,
            modified_at: save.modified_at,
            farmer_name: save.fields.farmer_name,
            farm_name: save.fields.farm_name,
            favorite_thing: save.fields.favorite_thing,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteSaveRequest {
    pub save_path: String,
    pub entry_path: Option<String>,
    pub format: SaveFormat,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteResult {
    pub save_path: String,
    pub format: SaveFormat,
    pub output_path: String,
    pub backup_path: Option<String>,
    pub farmer_name: String,
    pub farm_name: String,
    pub favorite_thing: String,
}

pub(crate) struct WriteArtifact {
    pub output_path: PathBuf,
    pub backup_path: Option<PathBuf>,
    pub fields: SaveFields,
}

fn collect_saves(root: &Path) -> Vec<SaveRecord> {
    let mut records: Vec<SaveRecord> = sv3ds::collect(root)
        .into_iter()
        .chain(switch::collect(root))
        .map(SaveRecord::from)
        .collect();

    let mut seen = HashSet::new();
    records.retain(|record| seen.insert((record.save_path.clone(), record.entry_path.clone())));
    records.sort_by(|left, right| {
        let left_format = format_order(left.format);
        let right_format = format_order(right.format);
        left_format
            .cmp(&right_format)
            .then_with(|| match left.format {
                SaveFormat::Sv3ds => left
                    .slot
                    .cmp(&right.slot)
                    .then_with(|| left.display_name.cmp(&right.display_name)),
                SaveFormat::SwitchJksv => right
                    .modified_at
                    .cmp(&left.modified_at)
                    .then_with(|| left.display_name.cmp(&right.display_name)),
            })
    });
    records
}

fn format_order(format: SaveFormat) -> u8 {
    match format {
        SaveFormat::Sv3ds => 0,
        SaveFormat::SwitchJksv => 1,
    }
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
        records.extend(collect_saves(&root));
    }

    let mut seen = HashSet::new();
    records.retain(|record| seen.insert((record.save_path.clone(), record.entry_path.clone())));
    records.sort_by(|left, right| {
        format_order(left.format)
            .cmp(&format_order(right.format))
            .then_with(|| match left.format {
                SaveFormat::Sv3ds => left.slot.cmp(&right.slot),
                SaveFormat::SwitchJksv => right.modified_at.cmp(&left.modified_at),
            })
            .then_with(|| left.display_name.cmp(&right.display_name))
    });
    Ok(records)
}

pub fn scan_saves_in_root(root: &str) -> Result<Vec<SaveRecord>, String> {
    let path = PathBuf::from(root);
    if !path.is_dir() {
        return Err("选择的目录不存在或不可读取".to_owned());
    }
    Ok(collect_saves(&path))
}

pub fn write_save(request: WriteSaveRequest) -> Result<WriteResult, String> {
    let fields = SaveFields {
        farmer_name: request.farmer_name,
        farm_name: request.farm_name,
        favorite_thing: request.favorite_thing,
    };
    let path = PathBuf::from(&request.save_path);
    let artifact = match request.format {
        SaveFormat::Sv3ds => sv3ds::write(&path, &fields)?,
        SaveFormat::SwitchJksv => switch::write(&path, request.entry_path.as_deref(), &fields)?,
    };

    Ok(WriteResult {
        save_path: request.save_path,
        format: request.format,
        output_path: artifact.output_path.to_string_lossy().into_owned(),
        backup_path: artifact
            .backup_path
            .map(|path| path.to_string_lossy().into_owned()),
        farmer_name: artifact.fields.farmer_name,
        farm_name: artifact.fields.farm_name,
        favorite_thing: artifact.fields.favorite_thing,
    })
}
