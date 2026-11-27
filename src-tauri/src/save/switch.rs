// [INPUT]: Switch JKSV Stardew Valley ZIP，以及人物名、农场名、喜欢的事三项 UTF-8 文本
// [OUTPUT]: JKSV 存档记录，或不覆盖原 ZIP 的修改版恢复包
// [POS]: Switch 格式适配器；处理外层 ZIP、内层 zlib XML 与 SaveGameInfo 双文件同步
// [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md

use super::{ParsedSave, SaveFields, SaveFormat, WriteArtifact};
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use quick_xml::{events::Event, Reader};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

struct ArchiveEntry {
    name: String,
    data: Vec<u8>,
    directory: bool,
}

#[derive(Debug, Clone)]
struct ArchiveLayout {
    folder: String,
    info_name: String,
    main_name: String,
}

fn canonical_or_original(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn switch_directories(root: &Path) -> Vec<PathBuf> {
    let candidates = [
        root.join("JKSV/Stardew Valley"),
        root.join("JKSV/stardew valley"),
        root.join("Stardew Valley"),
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

fn is_zip_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
}

fn read_archive(path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let file = File::open(path).map_err(|error| format!("打开 Switch ZIP 失败：{error}"))?;
    let mut archive =
        ZipArchive::new(file).map_err(|error| format!("读取 Switch ZIP 失败：{error}"))?;
    let mut entries = Vec::with_capacity(archive.len());

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("读取 ZIP 条目失败：{error}"))?;
        let name = entry.name().to_owned();
        let directory = entry.is_dir() || name.ends_with('/');
        let mut data = Vec::new();
        if !directory {
            entry
                .read_to_end(&mut data)
                .map_err(|error| format!("读取 ZIP 条目“{name}”失败：{error}"))?;
        }
        entries.push(ArchiveEntry {
            name,
            data,
            directory,
        });
    }
    Ok(entries)
}

fn archive_layouts(entries: &[ArchiveEntry]) -> Result<Vec<ArchiveLayout>, String> {
    let info_names: Vec<&str> = entries
        .iter()
        .filter(|entry| !entry.directory && entry.name.ends_with("/SaveGameInfo"))
        .map(|entry| entry.name.as_str())
        .collect();
    if info_names.is_empty() {
        return Err("JKSV ZIP 中没有找到 SaveGameInfo".to_owned());
    }

    let mut layouts = Vec::with_capacity(info_names.len());
    for info_name in info_names {
        let folder = info_name
            .strip_suffix("/SaveGameInfo")
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "SaveGameInfo 不在有效存档目录中".to_owned())?;
        let folder_name = folder
            .rsplit('/')
            .next()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "无法读取 JKSV 存档目录名".to_owned())?;
        let main_name = format!("{folder}/{folder_name}");
        if !entries
            .iter()
            .any(|entry| !entry.directory && entry.name == main_name)
        {
            return Err(format!("JKSV ZIP 中缺少主存档文件“{main_name}”"));
        }
        layouts.push(ArchiveLayout {
            folder: folder.to_owned(),
            info_name: info_name.to_owned(),
            main_name,
        });
    }
    Ok(layouts)
}

fn select_layout<'a>(
    layouts: &'a [ArchiveLayout],
    entry_path: Option<&str>,
) -> Result<&'a ArchiveLayout, String> {
    if let Some(entry_path) = entry_path {
        return layouts
            .iter()
            .find(|layout| layout.folder == entry_path)
            .ok_or_else(|| format!("JKSV ZIP 中找不到存档目录“{entry_path}”"));
    }
    if layouts.len() == 1 {
        return Ok(&layouts[0]);
    }
    Err("JKSV ZIP 中包含多个存档，请重新扫描后选择具体存档".to_owned())
}

fn entry_data<'a>(entries: &'a [ArchiveEntry], name: &str) -> Result<&'a [u8], String> {
    entries
        .iter()
        .find(|entry| !entry.directory && entry.name == name)
        .map(|entry| entry.data.as_slice())
        .ok_or_else(|| format!("JKSV ZIP 中缺少文件“{name}”"))
}

fn utf8_text(bytes: &[u8], label: &str) -> Result<String, String> {
    String::from_utf8(bytes.to_vec()).map_err(|error| format!("{label} 不是合法 UTF-8：{error}"))
}

fn validate_xml(bytes: &[u8], label: &str) -> Result<(), String> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(false);
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Eof) => return Ok(()),
            Ok(_) => buffer.clear(),
            Err(error) => return Err(format!("{label} XML 格式无效：{error}")),
        }
    }
}

fn xml_unescape(value: &str) -> Result<String, String> {
    quick_xml::escape::unescape(value)
        .map(|value| value.into_owned())
        .map_err(|error| format!("XML 文本实体无效：{error}"))
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn first_tag(scope: &str, tag: &str) -> Result<(usize, usize, String), String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = scope
        .find(&open)
        .ok_or_else(|| format!("XML 中缺少 <{tag}> 字段"))?;
    let value_start = start + open.len();
    let value_end = scope[value_start..]
        .find(&close)
        .map(|offset| value_start + offset)
        .ok_or_else(|| format!("XML 中缺少 </{tag}> 结束标签"))?;
    let end = value_end + close.len();
    let value = xml_unescape(&scope[value_start..value_end])?;
    Ok((start, end, value))
}

fn first_tag_value(scope: &str, tag: &str) -> Result<String, String> {
    first_tag(scope, tag).map(|(_, _, value)| value)
}

fn scope<'a>(text: &'a str, open: &str, close: &str, label: &str) -> Result<&'a str, String> {
    let start = text
        .find(open)
        .ok_or_else(|| format!("{label} XML 中缺少 {open}"))?;
    let end = text[start..]
        .find(close)
        .map(|offset| start + offset + close.len())
        .ok_or_else(|| format!("{label} XML 中缺少 {close}"))?;
    Ok(&text[start..end])
}

fn read_fields(main_xml: &[u8], info_xml: &[u8]) -> Result<SaveFields, String> {
    validate_xml(main_xml, "主存档")?;
    validate_xml(info_xml, "SaveGameInfo")?;
    let main_text = utf8_text(main_xml, "主存档")?;
    let info_text = utf8_text(info_xml, "SaveGameInfo")?;
    let player = scope(&main_text, "<player>", "</player>", "主存档")?;

    let fields = SaveFields {
        farmer_name: first_tag_value(player, "name")?,
        farm_name: first_tag_value(player, "farmName")?,
        favorite_thing: first_tag_value(player, "favoriteThing")?,
    };
    let info_fields = SaveFields {
        farmer_name: first_tag_value(&info_text, "name")?,
        farm_name: first_tag_value(&info_text, "farmName")?,
        favorite_thing: first_tag_value(&info_text, "favoriteThing")?,
    };
    if fields != info_fields {
        return Err("主存档与 SaveGameInfo 的三个名称字段不一致".to_owned());
    }
    let unique_id = first_tag_value(&main_text, "uniqueIDForThisGame")?;
    if unique_id.is_empty()
        || !unique_id
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Err("主存档缺少有效的 uniqueIDForThisGame".to_owned());
    }
    Ok(fields)
}

fn patch_first_tag(
    scope: &str,
    tag: &str,
    expected: &str,
    replacement: &str,
) -> Result<String, String> {
    let (start, end, actual) = first_tag(scope, tag)?;
    if actual != expected {
        return Err(format!(
            "XML 字段 <{tag}> 当前值为“{actual}”，与扫描结果不一致"
        ));
    }
    let replacement = format!("<{tag}>{}</{tag}>", xml_escape(replacement));
    let mut result = scope.to_owned();
    result.replace_range(start..end, &replacement);
    Ok(result)
}

fn patch_main_xml(xml: &[u8], old: &SaveFields, new: &SaveFields) -> Result<Vec<u8>, String> {
    let text = utf8_text(xml, "主存档")?;
    let player_start = text
        .find("<player>")
        .ok_or_else(|| "主存档 XML 中缺少 <player>".to_owned())?;
    let player_end = text[player_start..]
        .find("</player>")
        .map(|offset| player_start + offset + "</player>".len())
        .ok_or_else(|| "主存档 XML 中缺少 </player>".to_owned())?;
    let mut player = text[player_start..player_end].to_owned();
    player = patch_first_tag(&player, "name", &old.farmer_name, &new.farmer_name)?;
    player = patch_first_tag(&player, "farmName", &old.farm_name, &new.farm_name)?;
    player = patch_first_tag(
        &player,
        "favoriteThing",
        &old.favorite_thing,
        &new.favorite_thing,
    )?;
    let mut result = text;
    result.replace_range(player_start..player_end, &player);
    validate_xml(result.as_bytes(), "修改后的主存档")?;
    Ok(result.into_bytes())
}

fn patch_info_xml(xml: &[u8], old: &SaveFields, new: &SaveFields) -> Result<Vec<u8>, String> {
    let mut text = utf8_text(xml, "SaveGameInfo")?;
    text = patch_first_tag(&text, "name", &old.farmer_name, &new.farmer_name)?;
    text = patch_first_tag(&text, "farmName", &old.farm_name, &new.farm_name)?;
    text = patch_first_tag(
        &text,
        "favoriteThing",
        &old.favorite_thing,
        &new.favorite_thing,
    )?;
    validate_xml(text.as_bytes(), "修改后的 SaveGameInfo")?;
    Ok(text.into_bytes())
}

fn decode_main(data: &[u8]) -> Result<(Vec<u8>, bool), String> {
    if data.first() != Some(&0x78) {
        return Ok((data.to_vec(), false));
    }
    let mut decoder = ZlibDecoder::new(data);
    let mut decoded = Vec::new();
    decoder
        .read_to_end(&mut decoded)
        .map_err(|error| format!("解压 Switch 主存档失败：{error}"))?;
    Ok((decoded, true))
}

fn encode_main(data: &[u8], compressed: bool) -> Result<Vec<u8>, String> {
    if !compressed {
        return Ok(data.to_vec());
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(data)
        .map_err(|error| format!("压缩 Switch 主存档失败：{error}"))?;
    encoder
        .finish()
        .map_err(|error| format!("完成 Switch 主存档压缩失败：{error}"))
}

fn parse_archive_entry(
    path: &Path,
    entries: &[ArchiveEntry],
    layout: &ArchiveLayout,
) -> Result<ParsedSave, String> {
    let (main_xml, _) = decode_main(entry_data(entries, &layout.main_name)?)?;
    let info_xml = entry_data(entries, &layout.info_name)?;
    let fields = read_fields(&main_xml, info_xml)?;
    let metadata =
        fs::metadata(path).map_err(|error| format!("读取 Switch ZIP 元数据失败：{error}"))?;
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let archive_name = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("Switch JKSV 备份");
    Ok(ParsedSave {
        save_path: canonical_or_original(path),
        entry_path: Some(layout.folder.clone()),
        format: SaveFormat::SwitchJksv,
        slot: None,
        display_name: format!("{archive_name} · {}", layout.folder),
        file_size: metadata.len(),
        modified_at,
        fields,
    })
}

#[cfg(test)]
fn parse_archive(path: &Path, entry_path: Option<&str>) -> Result<ParsedSave, String> {
    let entries = read_archive(path)?;
    let layouts = archive_layouts(&entries)?;
    let layout = select_layout(&layouts, entry_path)?;
    parse_archive_entry(path, &entries, layout)
}

#[cfg(test)]
fn parse_archive_all(path: &Path) -> Result<Vec<ParsedSave>, String> {
    let entries = read_archive(path)?;
    let layouts = archive_layouts(&entries)?;
    layouts
        .iter()
        .map(|layout| parse_archive_entry(path, &entries, layout))
        .collect()
}

pub(crate) fn collect(root: &Path) -> Vec<ParsedSave> {
    let mut records = Vec::new();
    for directory in switch_directories(root) {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_zip_path(&path) {
                let Ok(archive_entries) = read_archive(&path) else {
                    continue;
                };
                let Ok(layouts) = archive_layouts(&archive_entries) else {
                    continue;
                };
                for layout in layouts {
                    let Ok(record) = parse_archive_entry(&path, &archive_entries, &layout) else {
                        continue;
                    };
                    records.push(record);
                }
            }
        }
    }
    records
}

fn patched_output_path(path: &Path) -> Result<PathBuf, String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Switch ZIP 没有父目录".to_owned())?;
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "无法读取 Switch ZIP 文件名".to_owned())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "系统时间异常".to_owned())?
        .as_secs();
    let base = parent.join(format!("{stem}_patched.zip"));
    if !base.exists() {
        return Ok(base);
    }
    Ok(parent.join(format!("{stem}_patched_{timestamp}.zip")))
}

fn temporary_path(output: &Path) -> Result<PathBuf, String> {
    let parent = output
        .parent()
        .ok_or_else(|| "Switch 输出 ZIP 没有父目录".to_owned())?;
    let name = output
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "无法读取 Switch 输出文件名".to_owned())?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "系统时间异常".to_owned())?
        .as_nanos();
    Ok(parent.join(format!(".{name}.tmp-{}-{timestamp}", std::process::id())))
}

fn write_archive(output: &Path, entries: &[ArchiveEntry]) -> Result<(), String> {
    let temporary = temporary_path(output)?;
    let result = (|| {
        let file = File::create(&temporary)
            .map_err(|error| format!("创建 Switch 临时 ZIP 失败：{error}"))?;
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for entry in entries {
            if entry.directory {
                writer
                    .add_directory(&entry.name, options)
                    .map_err(|error| format!("写入 ZIP 目录失败：{error}"))?;
            } else {
                writer
                    .start_file(&entry.name, options)
                    .map_err(|error| format!("写入 ZIP 文件名失败：{error}"))?;
                writer
                    .write_all(&entry.data)
                    .map_err(|error| format!("写入 ZIP 文件内容失败：{error}"))?;
            }
        }
        writer
            .finish()
            .map_err(|error| format!("完成 Switch ZIP 失败：{error}"))?;
        fs::rename(&temporary, output)
            .map_err(|error| format!("移动 Switch 修改包失败：{error}"))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub(crate) fn write(
    path: &Path,
    entry_path: Option<&str>,
    fields: &SaveFields,
) -> Result<WriteArtifact, String> {
    if !is_zip_path(path) {
        return Err("只允许写回 JKSV 的 ZIP 备份文件".to_owned());
    }
    let mut entries = read_archive(path)?;
    let layouts = archive_layouts(&entries)?;
    let layout = select_layout(&layouts, entry_path)?;
    let (main_xml, compressed) = decode_main(entry_data(&entries, &layout.main_name)?)?;
    let info_xml = entry_data(&entries, &layout.info_name)?.to_vec();
    let old_fields = read_fields(&main_xml, &info_xml)?;
    let patched_main_xml = patch_main_xml(&main_xml, &old_fields, fields)?;
    let patched_main = encode_main(&patched_main_xml, compressed)?;
    let patched_info = patch_info_xml(&info_xml, &old_fields, fields)?;

    for entry in &mut entries {
        if entry.name == layout.main_name {
            entry.data = patched_main.clone();
        } else if entry.name == layout.info_name {
            entry.data = patched_info.clone();
        }
    }

    let output = patched_output_path(path)?;
    write_archive(&output, &entries)?;
    let verified_entries = match read_archive(&output) {
        Ok(entries) => entries,
        Err(error) => {
            let _ = fs::remove_file(&output);
            return Err(format!("Switch 修改包回读失败：{error}"));
        }
    };
    let verified_layouts = match archive_layouts(&verified_entries) {
        Ok(layouts) => layouts,
        Err(error) => {
            let _ = fs::remove_file(&output);
            return Err(format!("Switch 修改包回读布局失败：{error}"));
        }
    };
    let verified_layout = match select_layout(&verified_layouts, Some(&layout.folder)) {
        Ok(layout) => layout,
        Err(error) => {
            let _ = fs::remove_file(&output);
            return Err(format!("Switch 修改包回读目标失败：{error}"));
        }
    };
    let verified = match parse_archive_entry(&output, &verified_entries, verified_layout) {
        Ok(record) => record,
        Err(error) => {
            let _ = fs::remove_file(&output);
            return Err(format!("Switch 修改包回读校验失败：{error}"));
        }
    };
    if verified.fields != *fields {
        let _ = fs::remove_file(&output);
        return Err("Switch 修改包回读字段与输入不一致".to_owned());
    }

    Ok(WriteArtifact {
        output_path: output,
        backup_path: None,
        fields: verified.fields,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "3ds-stardew-editor-switch-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn write_fixture(path: &Path) {
        let main_xml = br#"<?xml version="1.0" encoding="utf-8"?><SaveGame><player><name>GeekMai</name><farmName>SiCha</farmName><favoriteThing>Apple</favoriteThing></player><uniqueIDForThisGame>455415587</uniqueIDForThisGame></SaveGame>"#;
        let info_xml = br#"<?xml version="1.0" encoding="utf-8"?><Farmer><name>GeekMai</name><farmName>SiCha</farmName><favoriteThing>Apple</favoriteThing></Farmer>"#;
        let main = encode_main(main_xml, true).unwrap();
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file(".nx_save_meta.bin", options).unwrap();
        writer.write_all(b"JKSV fixture").unwrap();
        writer.add_directory("SiCha_455415587/", options).unwrap();
        writer
            .start_file("SiCha_455415587/SaveGameInfo", options)
            .unwrap();
        writer.write_all(info_xml).unwrap();
        writer
            .start_file("SiCha_455415587/SiCha_455415587", options)
            .unwrap();
        writer.write_all(&main).unwrap();
        writer.start_file("startup_preferences", options).unwrap();
        writer.write_all(b"<StartupPreferences />").unwrap();
        writer.finish().unwrap();
    }

    fn write_inner_save(
        writer: &mut ZipWriter<File>,
        options: SimpleFileOptions,
        folder: &str,
        farmer_name: &str,
        farm_name: &str,
        favorite_thing: &str,
        unique_id: &str,
    ) {
        let main_xml = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><SaveGame><player><name>{farmer_name}</name><farmName>{farm_name}</farmName><favoriteThing>{favorite_thing}</favoriteThing></player><uniqueIDForThisGame>{unique_id}</uniqueIDForThisGame></SaveGame>"
        );
        let info_xml = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><Farmer><name>{farmer_name}</name><farmName>{farm_name}</farmName><favoriteThing>{favorite_thing}</favoriteThing></Farmer>"
        );
        let main = encode_main(main_xml.as_bytes(), true).unwrap();
        writer.add_directory(format!("{folder}/"), options).unwrap();
        writer
            .start_file(format!("{folder}/SaveGameInfo"), options)
            .unwrap();
        writer.write_all(info_xml.as_bytes()).unwrap();
        writer
            .start_file(format!("{folder}/{folder}"), options)
            .unwrap();
        writer.write_all(&main).unwrap();
    }

    fn write_multi_fixture(path: &Path) {
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file(".nx_save_meta.bin", options).unwrap();
        writer.write_all(b"JKSV fixture").unwrap();
        write_inner_save(
            &mut writer,
            options,
            "SiCha_455415587",
            "麦麦",
            "四岔林场",
            "自由",
            "455415587",
        );
        write_inner_save(
            &mut writer,
            options,
            "sicha_455423931",
            "GeekMai",
            "SiCha",
            "Apple",
            "455423931",
        );
        writer.start_file("startup_preferences", options).unwrap();
        writer.write_all(b"<StartupPreferences />").unwrap();
        writer.finish().unwrap();
    }

    #[test]
    fn reads_and_writes_jksv_zip_without_touching_original() {
        let directory = fixture_path();
        fs::create_dir_all(&directory).unwrap();
        let source = directory.join("GeekMai_fixture.zip");
        write_fixture(&source);

        let original = fs::read(&source).unwrap();
        let fields = SaveFields {
            farmer_name: "麦麦".to_owned(),
            farm_name: "四岔林场".to_owned(),
            favorite_thing: "自由".to_owned(),
        };
        let result = write(&source, Some("SiCha_455415587"), &fields).unwrap();

        assert_eq!(fs::read(&source).unwrap(), original);
        assert_ne!(result.output_path, source);
        assert_eq!(result.fields, fields);
        let parsed = parse_archive(&result.output_path, Some("SiCha_455415587")).unwrap();
        assert_eq!(parsed.fields, fields);
        let entries = read_archive(&result.output_path).unwrap();
        let layouts = archive_layouts(&entries).unwrap();
        assert_eq!(layouts.len(), 1);
        let main_name = &layouts[0].main_name;
        assert_eq!(entries.len(), 5);
        assert_eq!(
            entry_data(&entries, main_name).unwrap().first(),
            Some(&0x78)
        );

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn discovers_jksv_zip_under_switch_directory() {
        let directory = fixture_path();
        let switch_directory = directory.join("JKSV/Stardew Valley");
        fs::create_dir_all(&switch_directory).unwrap();
        let source = switch_directory.join("GeekMai_fixture.zip");
        write_fixture(&source);

        let records = collect(&directory);
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].format, SaveFormat::SwitchJksv);
        assert_eq!(records[0].slot, None);
        assert_eq!(records[0].fields.farm_name, "SiCha");

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn discovers_multiple_saves_across_backup_archives() {
        let directory = fixture_path();
        let switch_directory = directory.join("JKSV/Stardew Valley");
        fs::create_dir_all(&switch_directory).unwrap();
        write_fixture(&switch_directory.join("old.zip"));
        std::thread::sleep(std::time::Duration::from_secs(1));
        write_multi_fixture(&switch_directory.join("current.zip"));

        let records = collect(&directory);
        assert_eq!(records.len(), 3);
        assert!(records.iter().any(|record| {
            record.entry_path.as_deref() == Some("SiCha_455415587")
                && record.fields.farmer_name == "麦麦"
        }));
        assert!(records.iter().any(|record| {
            record.entry_path.as_deref() == Some("SiCha_455415587")
                && record.fields.farmer_name == "GeekMai"
        }));
        assert!(records
            .iter()
            .any(|record| record.entry_path.as_deref() == Some("sicha_455423931")));

        let fields = SaveFields {
            farmer_name: "第二个存档".to_owned(),
            farm_name: "第二片地".to_owned(),
            favorite_thing: "测试".to_owned(),
        };
        let source = switch_directory.join("current.zip");
        let result = write(&source, Some("sicha_455423931"), &fields).unwrap();
        let parsed = parse_archive_all(&result.output_path).unwrap();
        assert_eq!(parsed.len(), 2);
        assert!(parsed.iter().any(|record| {
            record.entry_path.as_deref() == Some("SiCha_455415587")
                && record.fields.farmer_name == "麦麦"
        }));
        assert!(parsed.iter().any(|record| {
            record.entry_path.as_deref() == Some("sicha_455423931") && record.fields == fields
        }));

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    #[ignore = "设置 SV_SWITCH_FIXTURE 后运行真实 JKSV ZIP 回归"]
    fn reads_real_switch_fixture() {
        let path = std::env::var_os("SV_SWITCH_FIXTURE")
            .expect("SV_SWITCH_FIXTURE must point to a real JKSV ZIP");
        let source = Path::new(&path);
        let records = parse_archive_all(source).unwrap();
        assert!(!records.is_empty());
        let record = &records[0];
        assert_eq!(record.format, SaveFormat::SwitchJksv);
        assert!(!record.fields.farmer_name.is_empty());
        assert!(!record.fields.farm_name.is_empty());
        assert!(!record.fields.favorite_thing.is_empty());
        let entry_path = record.entry_path.clone().unwrap();

        let scan_directory = fixture_path();
        let scan_path = scan_directory.join("JKSV/Stardew Valley/real-fixture.zip");
        fs::create_dir_all(scan_path.parent().unwrap()).unwrap();
        fs::copy(source, &scan_path).unwrap();
        assert_eq!(collect(&scan_directory).len(), records.len());
        fs::remove_dir_all(scan_directory).unwrap();

        let directory = fixture_path();
        fs::create_dir_all(&directory).unwrap();
        let copied = directory.join("real-fixture.zip");
        fs::copy(source, &copied).unwrap();
        let fields = SaveFields {
            farmer_name: "麦先生".to_owned(),
            farm_name: "中文农场".to_owned(),
            favorite_thing: "自由".to_owned(),
        };
        let result = write(&copied, Some(&entry_path), &fields).unwrap();
        assert_eq!(
            parse_archive(&result.output_path, Some(&entry_path))
                .unwrap()
                .fields,
            fields
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
