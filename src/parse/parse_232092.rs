use serde_json::{json, Value};
use std::fs::File;
use std::io::Write;
use crate::to_half_width;

use super::super::{get_source_with_config, HttpRequestConfig};

const HOST: &str = "www.kinutoh.jp";
// 衣浦東部広域連合消防局のトップページの災害情報欄は、JavaScript（/shared/system/js/disaster/list.js）が
// このURLのJSONを取得して表示しているため、直接こちらを取得する
const GET_SOURCE: &str = "https://www.kinutoh.jp/cgi-bin/disaster/index.php";
// 出力のsourceには、JSONではなく利用者向けの表示ページを載せる
const PAGE_URL: &str = "https://www.kinutoh.jp/";

pub fn return_232092() -> Result<(), Box<dyn std::error::Error>> {
    println!("232092, 碧南市（衣浦東部広域連合消防局）");

    let config = HttpRequestConfig::new(HOST, GET_SOURCE);
    let body = get_source_with_config(&config)?;

    // 例: [{"day":"11月17日","time":"22時45分頃","title":"安城市三河安城本町1丁目付近で発生した救急で、消防隊が出動しております。","id":"3","name":"安城市","path":"/anjo/"}]
    // 災害が無い場合は空の配列やnullとなる。配列でない場合は1件として扱う（list.jsと同様）
    let json: Value = if body.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&body)?
    };
    let items: Vec<&Value> = match &json {
        Value::Array(items) => items.iter().collect(),
        Value::Null => vec![],
        item => vec![item],
    };

    let mut disaster_data = vec![];

    for item in items {
        // 碧南市の事案のみ
        if item["name"].as_str() != Some("碧南市") {
            continue;
        }

        // 全角数字を半角数字に変換し、空白を除去
        let Some(title) = item["title"].as_str() else {
            continue;
        };
        let title: String = to_half_width(title).chars().filter(|c| !c.is_whitespace()).collect();

        // 終了した事案はスキップ（出動中の文が書き換わり、一覧に残るため）
        // 例: "安城市住吉町3丁目付近で発生した救急は、活動を終了しました。"
        if title.contains("終了") || title.contains("鎮火") || title.contains("誤報") {
            continue;
        }

        // 例: "安城市三河安城本町1丁目付近で発生した救急で、消防隊が出動しております。"
        let Some((location, rest)) = title.split_once("で発生した") else {
            continue;
        };
        let Some((disaster_type, _)) = rest.split_once("で、") else {
            continue;
        };
        let address = format!("愛知県{}", location.replace("付近", ""));

        // "22時45分頃" → "22:45"
        let Some(time_text) = item["time"].as_str() else {
            continue;
        };
        let time_text = to_half_width(time_text);
        let Some((hour, minute)) = time_text.split_once('時') else {
            continue;
        };
        let (Ok(hour), Ok(minute)) = (
            hour.trim().parse::<u32>(),
            minute.trim().trim_end_matches('頃').trim_end_matches('分').parse::<u32>(),
        ) else {
            continue;
        };
        let time = format!("{:02}:{:02}", hour, minute);

        if !disaster_type.is_empty() {
            disaster_data.push(json!({
                "type": disaster_type,
                "address": address,
                "time": time
            }));
        }
    }

    let output = json!({
        "jisx0402": "232092",
        "source": [
            {
                "url": PAGE_URL,
                "name": "衣浦東部広域連合消防局"
            }
        ],
        "disasters": disaster_data
    });

    let mut file = File::create("dist/232092.json")?;
    file.write_all(output.to_string().as_bytes())?;
    eprintln!("{:?}", output);
    println!("JSONファイルが出力されました: 232092.json （碧南市・衣浦東部広域連合消防局）");
    Ok(())
}
