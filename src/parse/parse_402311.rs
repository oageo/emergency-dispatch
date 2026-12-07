use serde_json::json;
use std::fs::File;
use std::io::Write;
use scraper::{Html, Selector};
use crate::to_half_width;

use super::super::{get_source_with_config, HttpRequestConfig};

const HOST: &str = "m119.city.fukuoka.lg.jp";
// 福岡市（parse_401307）・粕屋北部（parse_402231）と同じ、福岡都市圏の共同指令のページ
const GET_SOURCE: &str = "https://m119.city.fukuoka.lg.jp/kasuga/hpinfo.html";

pub fn return_402311() -> Result<(), Box<dyn std::error::Error>> {
    println!("402311, 那珂川市（春日・大野城・那珂川消防組合消防本部）");

    let config = HttpRequestConfig::new(HOST, GET_SOURCE);
    let body = get_source_with_config(&config)?;
    let document = Html::parse_document(&body);

    let selector = Selector::parse("dl.emergencyinfo dd").unwrap();
    let mut disaster_data = vec![];

    for element in document.select(&selector) {
        // 全角数字を半角数字に変換
        let text = to_half_width(&element.text().collect::<String>());
        let text = text.trim();

        // 災害がない場合
        if text.contains("災害は発生しておりません") {
            continue;
        }

        // 終了・鎮火した事案はスキップ（現在進行中の災害ではないため）
        if text.contains("終了") || text.contains("鎮火") {
            continue;
        }

        // 例: "11：12　宇美町　貴船2丁目14番付近に建物火災のため、消防隊が出動しています。"
        let Some((time_part, rest)) = text.split_once('　') else {
            continue;
        };

        // "11：12" → "11:12"
        let Some((hour, minute)) = time_part.split_once('：') else {
            continue;
        };
        let (Ok(hour), Ok(minute)) = (hour.trim().parse::<u32>(), minute.trim().parse::<u32>()) else {
            continue;
        };
        let time = format!("{:02}:{:02}", hour, minute);

        let Some((location, type_part)) = rest.split_once("付近に") else {
            continue;
        };
        let Some((disaster_type, _)) = type_part.split_once("のため") else {
            continue;
        };

        // 住所の空白を詰める（例: "宇美町　貴船2丁目14番" → "宇美町貴船2丁目14番"）
        let location: String = location.chars().filter(|c| !c.is_whitespace()).collect();

        // 那珂川市の事案のみ
        if !location.starts_with("那珂川市") {
            continue;
        }
        let address = format!("福岡県{}", location);

        if !disaster_type.is_empty() {
            disaster_data.push(json!({
                "type": disaster_type,
                "address": address,
                "time": time
            }));
        }
    }

    let output = json!({
        "jisx0402": "402311",
        "source": [
            {
                "url": GET_SOURCE,
                "name": "春日・大野城・那珂川消防組合消防本部"
            }
        ],
        "disasters": disaster_data
    });

    let mut file = File::create("dist/402311.json")?;
    file.write_all(output.to_string().as_bytes())?;
    eprintln!("{:?}", output);
    println!("JSONファイルが出力されました: 402311.json （那珂川市・春日・大野城・那珂川消防組合消防本部）");
    Ok(())
}
