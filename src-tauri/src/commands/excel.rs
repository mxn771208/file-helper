use file_helper_logging::{logging, Type};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcelProcessResult {
    pub file: String,
    pub success: bool,
    pub message: String,
    pub row_count: Option<usize>,
    pub sheet_count: Option<usize>,
}

#[tauri::command]
pub fn read_excel(path: String) -> Result<Vec<Vec<String>>, String> {
    read_excel_impl(&path)
}

fn read_excel_impl(path: &str) -> Result<Vec<Vec<String>>, String> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext == "xlsx" || ext == "xls" || ext == "xlsm" {
        read_xlsx_single(path)
    } else {
        let content = std::fs::read(path).map_err(|e| e.to_string())?;
        let text = String::from_utf8(content).map_err(|e| e.to_string())?;
        let result: Vec<Vec<String>> = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split(',').map(|s| s.trim().to_string()).collect())
            .collect();
        Ok(result)
    }
}

fn read_xlsx_all_sheets(path: &str) -> Result<HashMap<String, Vec<Vec<String>>>, String> {
    use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
    use std::io::Cursor;

    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let cursor = Cursor::new(data);
    let mut workbook: Xlsx<Cursor<Vec<u8>>> =
        open_workbook_from_rs(cursor).map_err(|e: calamine::XlsxError| e.to_string())?;

    let sheet_names = workbook.sheet_names().to_owned();
    let mut result = HashMap::new();

    for sheet_name in &sheet_names {
        let range = workbook
            .worksheet_range(sheet_name)
            .map_err(|e: calamine::XlsxError| e.to_string())?;
        let mut rows = Vec::new();
        for row in range.rows() {
            let row_data: Vec<String> = row
                .iter()
                .map(|cell: &Data| match cell {
                    Data::DateTime(dt) => format_excel_datetime(dt),
                    _ => cell.to_string(),
                })
                .collect();
            if !row_data.is_empty() {
                rows.push(row_data);
            }
        }
        result.insert(sheet_name.clone(), rows);
    }
    Ok(result)
}

fn read_xlsx_single(path: &str) -> Result<Vec<Vec<String>>, String> {
    use calamine::{open_workbook_from_rs, Data, Reader, Xlsx};
    use std::io::Cursor;

    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let cursor = Cursor::new(data);
    let mut workbook: Xlsx<Cursor<Vec<u8>>> =
        open_workbook_from_rs(cursor).map_err(|e: calamine::XlsxError| e.to_string())?;

    let sheet_names = workbook.sheet_names().to_owned();
    if sheet_names.is_empty() {
        return Ok(Vec::new());
    }
    let sheet = &sheet_names[0];
    let range = workbook
        .worksheet_range(sheet)
        .map_err(|e: calamine::XlsxError| e.to_string())?;

    let mut result = Vec::new();
    for row in range.rows() {
        let row_data: Vec<String> = row
            .iter()
            .map(|cell: &Data| match cell {
                Data::DateTime(dt) => format_excel_datetime(dt),
                _ => cell.to_string(),
            })
            .collect();
        if !row_data.is_empty() {
            result.push(row_data);
        }
    }
    Ok(result)
}

fn format_excel_datetime(dt: &calamine::ExcelDateTime) -> String {
    use chrono::NaiveDate;
    let excel_value = dt.as_f64();
    let days = excel_value as i64;
    let fraction = excel_value.fract();
    let seconds = (fraction * 86400.0) as i64;
    let date = NaiveDate::from_ymd_opt(1899, 12, 30)
        .unwrap()
        .checked_add_signed(chrono::Duration::days(days))
        .unwrap_or(NaiveDate::from_ymd_opt(1899, 12, 30).unwrap());
    if seconds > 0 {
        let hours = (seconds / 3600) as u32;
        let mins = ((seconds % 3600) / 60) as u32;
        let secs = (seconds % 60) as u32;
        format!(
            "{} {:02}:{:02}:{:02}",
            date.format("%Y-%m-%d"),
            hours,
            mins,
            secs
        )
    } else {
        date.format("%Y-%m-%d").to_string()
    }
}

#[tauri::command]
pub fn merge_excel(files: Vec<String>, output_path: String) -> ExcelProcessResult {
    logging!(
        info,
        Type::Excel,
        "=== merge_excel called, files: {} ===",
        files.len()
    );

    let output_path = if !output_path.to_lowercase().ends_with(".xlsx") {
        format!("{}.xlsx", output_path)
    } else {
        output_path
    };

    let output_path_abs = Path::new(&output_path)
        .canonicalize()
        .unwrap_or_else(|_| Path::new(&output_path).to_path_buf());
    for f in &files {
        let input_abs = Path::new(f)
            .canonicalize()
            .unwrap_or_else(|_| Path::new(f).to_path_buf());
        if input_abs == output_path_abs {
            return ExcelProcessResult {
                file: output_path.clone(),
                success: false,
                message: "输出文件不能是现有的输入文件".to_string(),
                row_count: None,
                sheet_count: None,
            };
        }
    }

    if files.is_empty() {
        return ExcelProcessResult {
            file: output_path.clone(),
            success: false,
            message: "没有输入文件".to_string(),
            row_count: None,
            sheet_count: None,
        };
    }

    let mut header_groups: HashMap<
        Vec<String>,
        Vec<(Vec<String>, Vec<Vec<String>>, String, usize)>,
    > = HashMap::new();
    let mut file_count = 0usize;
    let mut skipped_files: Vec<String> = Vec::new();

    for file_path in &files {
        let path = Path::new(file_path);
        if !path.exists() {
            logging!(warn, Type::Excel, "File not found: {}", file_path);
            skipped_files.push(file_path.clone());
            continue;
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        logging!(
            info,
            Type::Excel,
            "Processing file: {}, ext: {}",
            file_path,
            ext
        );

        if ext != "xlsx" && ext != "xls" && ext != "xlsm" {
            logging!(info, Type::Excel, "Reading as CSV: {}", file_path);
            match read_excel_impl(file_path) {
                Ok(rows) => {
                    file_count += 1;
                    if rows.is_empty() {
                        logging!(warn, Type::Excel, "File is empty: {}", file_path);
                        skipped_files.push(file_path.clone());
                        continue;
                    }
                    let header = rows[0].clone();
                    let data_rows: Vec<Vec<String>> = rows[1..]
                        .iter()
                        .filter(|row| row.iter().any(|s| !s.is_empty()))
                        .cloned()
                        .collect();
                    let row_count = data_rows.len();
                    let file_name = file_path.clone();
                    header_groups
                        .entry(header.clone())
                        .or_insert_with(Vec::new)
                        .push((header, data_rows, file_name, row_count));
                    logging!(info, Type::Excel, "CSV read success: {} rows", row_count);
                    continue;
                }
                Err(e) => {
                    logging!(
                        error,
                        Type::Excel,
                        "Failed to read CSV {}: {}",
                        file_path,
                        e
                    );
                    skipped_files.push(file_path.clone());
                    continue;
                }
            }
        }

        let read_result = read_xlsx_all_sheets(file_path);
        match read_result {
            Ok(sheets) => {
                if sheets.is_empty() {
                    logging!(warn, Type::Excel, "File has no sheets: {}", file_path);
                    skipped_files.push(file_path.clone());
                    continue;
                }
                file_count += 1;
                let sheets_count = sheets.len();
                for (sheet_name, rows) in sheets {
                    if rows.is_empty() {
                        continue;
                    }
                    let header = rows[0].clone();
                    let data_rows: Vec<Vec<String>> = rows[1..]
                        .iter()
                        .filter(|row| row.iter().any(|s| !s.is_empty()))
                        .cloned()
                        .collect();
                    let row_count = data_rows.len();
                    let file_name = format!("{} ${}", file_path, sheet_name);
                    header_groups
                        .entry(header.clone())
                        .or_insert_with(Vec::new)
                        .push((header, data_rows, file_name, row_count));
                }
                logging!(
                    info,
                    Type::Excel,
                    "Read {} sheets from {}",
                    sheets_count,
                    file_path
                );
            }
            Err(e) => {
                logging!(error, Type::Excel, "Failed to read {}: {}", file_path, e);
                skipped_files.push(file_path.clone());
            }
        }
    }

    if header_groups.is_empty() {
        return ExcelProcessResult {
            file: output_path.clone(),
            success: false,
            message: "没有有效数据可合并".to_string(),
            row_count: None,
            sheet_count: None,
        };
    }

    let mut merged_sheets: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    let mut total_output_rows = 0usize;

    for (header, sheet_data) in header_groups.iter() {
        if sheet_data.is_empty() {
            continue;
        }
        let reference_header = header;
        let sheet_name = format!("Sheet{}", merged_sheets.len() + 1);
        let mut final_output: Vec<Vec<String>> = Vec::new();
        let mut final_header = reference_header.clone();
        final_header.push("来源文件".to_string());
        final_output.push(final_header);

        for (_header, data_rows, file_name, _) in sheet_data {
            for row in data_rows {
                if row.iter().all(|s| s.is_empty()) {
                    continue;
                }
                let mut new_row = row.clone();
                new_row.push(file_name.clone());
                final_output.push(new_row);
            }
        }

        total_output_rows += final_output.len() - 1;
        merged_sheets.insert(sheet_name, final_output);
    }

    let ext = Path::new(&output_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let result = if ext == "csv" {
        let first_sheet = merged_sheets.values().next();
        match first_sheet {
            Some(data) => write_csv(&output_path, data),
            None => ExcelProcessResult {
                file: output_path.clone(),
                success: false,
                message: "没有可合并的数据".to_string(),
                row_count: None,
                sheet_count: None,
            },
        }
    } else {
        write_multi_sheet_xlsx(&output_path, &merged_sheets)
    };

    let message = if result.success {
        let mut msg = format!(
            "合并成功，共 {} 个Sheet，{} 行数据，来源于 {} 个文件",
            merged_sheets.len(),
            total_output_rows,
            file_count
        );
        if !skipped_files.is_empty() {
            msg.push_str(&format!("，跳过 {} 个文件", skipped_files.len()));
        }
        msg
    } else {
        result.message.clone()
    };

    ExcelProcessResult {
        file: output_path,
        success: result.success,
        message,
        row_count: Some(total_output_rows),
        sheet_count: Some(merged_sheets.len()),
    }
}

fn write_csv(path: &str, data: &[Vec<String>]) -> ExcelProcessResult {
    let mut csv_content = String::new();
    for row in data {
        let escaped: Vec<String> = row
            .iter()
            .map(|cell| {
                if cell.contains(',') || cell.contains('"') || cell.contains('\n') {
                    format!("\"{}\"", cell.replace('"', "\"\""))
                } else {
                    cell.clone()
                }
            })
            .collect();
        csv_content.push_str(&escaped.join(","));
        csv_content.push('\n');
    }
    match std::fs::write(path, csv_content) {
        Ok(_) => ExcelProcessResult {
            file: path.to_string(),
            success: true,
            message: format!("CSV写入成功，共 {} 行", data.len()),
            row_count: Some(data.len()),
            sheet_count: Some(1),
        },
        Err(e) => ExcelProcessResult {
            file: path.to_string(),
            success: false,
            message: format!("保存失败: {}", e),
            row_count: None,
            sheet_count: None,
        },
    }
}

fn write_multi_sheet_xlsx(
    path: &str,
    sheets: &HashMap<String, Vec<Vec<String>>>,
) -> ExcelProcessResult {
    use rust_xlsxwriter::Workbook;
    let mut workbook = Workbook::new();
    for (sheet_name, data) in sheets {
        let worksheet = workbook.add_worksheet();
        worksheet.set_name(sheet_name).ok();
        for (row_idx, row) in data.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                let _ = worksheet.write(row_idx as u32, col_idx as u16, cell);
            }
        }
    }
    match workbook.save(path) {
        Ok(_) => ExcelProcessResult {
            file: path.to_string(),
            success: true,
            message: format!("Excel写入成功，{} 个Sheet", sheets.len()),
            row_count: Some(sheets.values().map(|d| d.len()).sum()),
            sheet_count: Some(sheets.len()),
        },
        Err(e) => ExcelProcessResult {
            file: path.to_string(),
            success: false,
            message: format!("保存失败: {}", e),
            row_count: None,
            sheet_count: None,
        },
    }
}

#[tauri::command]
pub fn split_excel(
    input_path: String,
    output_dir: String,
    split_type: String,
    value: Option<usize>,
    _sheet_names: Option<Vec<String>>,
    include_header: Option<bool>,
) -> Vec<ExcelProcessResult> {
    let data = match read_excel_impl(&input_path) {
        Ok(d) => d,
        Err(e) => {
            return vec![ExcelProcessResult {
                file: input_path.clone(),
                success: false,
                message: format!("读取文件失败: {}", e),
                row_count: None,
                sheet_count: None,
            }]
        }
    };
    let output_path = Path::new(&output_dir);
    let input_stem = Path::new(&input_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let mut results = Vec::new();

    match split_type.as_str() {
        "sheet" => {
            let sheets = read_xlsx_all_sheets(&input_path).unwrap_or_default();
            for (sheet_name, sheet_data) in sheets.into_iter() {
                let safe_name = sheet_name.replace(|c: char| !c.is_alphanumeric() && c != '_', "_");
                let out_path = output_path.join(format!("{}_{}.xlsx", input_stem, safe_name));
                let result =
                    write_xlsx_single(out_path.to_str().unwrap_or(""), &sheet_name, &sheet_data);
                results.push(result);
            }
        }
        "rows" => {
            let row_count = value.unwrap_or(100);
            let include_header = include_header.unwrap_or(true);
            let header = if include_header && !data.is_empty() {
                Some(data[0].clone())
            } else {
                None
            };
            let data_start = if include_header && !data.is_empty() {
                1
            } else {
                0
            };
            for (i, chunk) in data[data_start..].chunks(row_count).enumerate() {
                let out_path = output_path.join(format!("{}_part{}.xlsx", input_stem, i + 1));
                let mut chunk_with_header: Vec<Vec<String>> = Vec::new();
                if let Some(ref h) = header {
                    chunk_with_header.push(h.clone());
                }
                chunk_with_header.extend_from_slice(chunk);
                let result = write_xlsx_single(
                    out_path.to_str().unwrap_or(""),
                    "Sheet1",
                    &chunk_with_header,
                );
                results.push(result);
            }
        }
        _ => results.push(ExcelProcessResult {
            file: input_path,
            success: false,
            message: "未知的拆分类型".to_string(),
            row_count: None,
            sheet_count: None,
        }),
    }
    results
}

fn write_xlsx_single(path: &str, sheet_name: &str, data: &[Vec<String>]) -> ExcelProcessResult {
    use rust_xlsxwriter::Workbook;
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name(sheet_name).ok();
    for (row_idx, row) in data.iter().enumerate() {
        for (col_idx, cell) in row.iter().enumerate() {
            let _ = worksheet.write(row_idx as u32, col_idx as u16, cell);
        }
    }
    match workbook.save(path) {
        Ok(_) => ExcelProcessResult {
            file: path.to_string(),
            success: true,
            message: format!("Excel写入成功，共 {} 行", data.len()),
            row_count: Some(data.len()),
            sheet_count: Some(1),
        },
        Err(e) => ExcelProcessResult {
            file: path.to_string(),
            success: false,
            message: format!("保存失败: {}", e),
            row_count: None,
            sheet_count: None,
        },
    }
}

#[tauri::command]
pub fn dedup_excel(input_path: String, output_path: String) -> ExcelProcessResult {
    let mut final_output_path = output_path.clone();
    let input_ext = Path::new(&input_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("xlsx")
        .to_lowercase();
    let output_ext = Path::new(&output_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if output_ext.is_empty() {
        final_output_path = format!("{}.{}", output_path, input_ext);
    }

    let sheets = match read_xlsx_all_sheets(&input_path) {
        Ok(s) => s,
        Err(_) => {
            let data = match read_excel_impl(&input_path) {
                Ok(d) => d,
                Err(e) => {
                    return ExcelProcessResult {
                        file: input_path.clone(),
                        success: false,
                        message: format!("读取文件失败: {}", e),
                        row_count: None,
                        sheet_count: None,
                    }
                }
            };
            let mut seen = std::collections::HashSet::new();
            let mut unique_rows: Vec<Vec<String>> = Vec::new();
            let original_count = data.len();
            for row in &data {
                let key = row.join(",");
                if !seen.contains(&key) {
                    seen.insert(key);
                    unique_rows.push(row.clone());
                }
            }
            let result = write_xlsx_single(&final_output_path, "Sheet1", &unique_rows);
            if result.success {
                return ExcelProcessResult {
                    file: final_output_path,
                    success: true,
                    message: format!(
                        "去重成功，原始 {} 行，去重后 {}",
                        original_count,
                        unique_rows.len()
                    ),
                    row_count: Some(unique_rows.len()),
                    sheet_count: Some(1),
                };
            } else {
                return result;
            }
        }
    };

    let mut merged_sheets: HashMap<String, Vec<Vec<String>>> = HashMap::new();
    let mut total_original = 0usize;
    let mut total_unique = 0usize;

    for (sheet_name, rows) in sheets {
        if rows.is_empty() {
            continue;
        }
        let mut seen = std::collections::HashSet::new();
        let mut unique_rows: Vec<Vec<String>> = Vec::new();
        let original_count = rows.len();
        total_original += original_count;

        for row in &rows {
            let key = row.join(",");
            if !seen.contains(&key) {
                seen.insert(key);
                unique_rows.push(row.clone());
            }
        }
        total_unique += unique_rows.len();
        merged_sheets.insert(sheet_name, unique_rows);
    }

    let result = write_multi_sheet_xlsx(&final_output_path, &merged_sheets);
    if result.success {
        ExcelProcessResult {
            file: final_output_path,
            success: true,
            message: format!(
                "去重成功，原始 {} 行，去重后 {} 行，Sheet数 {}",
                total_original,
                total_unique,
                merged_sheets.len()
            ),
            row_count: Some(total_unique),
            sheet_count: Some(merged_sheets.len()),
        }
    } else {
        result
    }
}

#[tauri::command]
pub fn convert_excel(
    input_path: String,
    output_path: String,
    _format: String,
) -> ExcelProcessResult {
    let data = match read_excel_impl(&input_path) {
        Ok(d) => d,
        Err(e) => {
            return ExcelProcessResult {
                file: input_path.clone(),
                success: false,
                message: format!("读取文件失败: {}", e),
                row_count: None,
                sheet_count: None,
            }
        }
    };
    let out_ext = Path::new(&output_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if out_ext == "csv" {
        let mut csv_content = String::new();
        for row in &data {
            let escaped: Vec<String> = row
                .iter()
                .map(|cell| {
                    if cell.contains(',') || cell.contains('"') || cell.contains('\n') {
                        format!("\"{}\"", cell.replace('"', "\"\""))
                    } else {
                        cell.clone()
                    }
                })
                .collect();
            csv_content.push_str(&escaped.join(","));
            csv_content.push('\n');
        }
        match std::fs::write(&output_path, csv_content) {
            Ok(_) => ExcelProcessResult {
                file: output_path,
                success: true,
                message: format!("转换成功，共 {} 行", data.len()),
                row_count: Some(data.len()),
                sheet_count: Some(1),
            },
            Err(e) => ExcelProcessResult {
                file: output_path,
                success: false,
                message: format!("保存失败: {}", e),
                row_count: None,
                sheet_count: None,
            },
        }
    } else {
        let result = write_xlsx_single(&output_path, "Sheet1", &data);
        if result.success {
            ExcelProcessResult {
                file: output_path,
                success: true,
                message: format!("转换成功，共 {} 行", data.len()),
                row_count: Some(data.len()),
                sheet_count: Some(1),
            }
        } else {
            result
        }
    }
}

#[tauri::command]
pub fn write_excel(
    _path: String,
    _data: Vec<Vec<String>>,
    _sheet_name: Option<String>,
) -> ExcelProcessResult {
    ExcelProcessResult {
        file: _path,
        success: false,
        message: "Excel写入功能开发中".to_string(),
        row_count: None,
        sheet_count: None,
    }
}
