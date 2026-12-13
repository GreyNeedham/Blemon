use crate::cli::Format;
use crate::render::make_table;
use std::io::{self};
use serde::Serialize;
use tabled::Tabled;
use anyhow::Result;

pub fn format_info<T: Tabled + Serialize>(format: Format, rows: &[T]) -> Result<()>{
    match format {
        Format::Text => {
            if rows.is_empty() {
                return Ok(());
            }
            println!("{}", make_table(rows));
            Ok(())
        }
        Format::Json => {
            let json = serde_json::to_string_pretty(&rows).unwrap();
            println!("{json}");
            Ok(())
        }
        Format::Csv => {
            if rows.is_empty() {
                return Ok(());
            }
            let mut wtr = csv::WriterBuilder::new()
                .has_headers(true)
                .from_writer(io::stdout());

            for row in rows {
                wtr.serialize(row)?;
            }
            wtr.flush()?;
            Ok(())
        }
    }
}

pub fn format_changes<T: std::fmt::Display>(item: Option<T>) -> String {
    item.map_or_else(|| "None".to_string(), |v| v.to_string())
}