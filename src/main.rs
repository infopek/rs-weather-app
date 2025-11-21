mod current_weather;

use std::{fs, io::Read};

use chrono::NaiveDateTime;
use current_weather::WeatherData;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //let data = get_data(
    //    "fca33d11a7f740cdaf7180434242511".to_string(),
    //    "Budapest".to_string(),
    //)?;
    let data: WeatherData = get_dummy_data()?;
    display_weather(&data);

    Ok(())
}

pub fn display_weather(data: &WeatherData) {
    let w = &data.current;
    let time = NaiveDateTime::parse_from_str(&data.location.localtime, "%Y-%m-%d %H:%M").unwrap();

    println!("+--------------------------------------------------------------+");
    println!("|Current weather\t\t\t\t\t\t|");
    println!("|{}\t\t\t\t\t\t\t\t|", time.format("%H:%M"));
    println!("|\t\t\t\t\t\t\t\t|");
    println!("|\t {}°C\t\t\t\t\t\t\t|", w.temp_c);
    println!("|\t\t\t\t\t\t\t\t\t|");
    println!("|\t{}\t\t\t\t\t\t\t|", w.condition.text);
    println!("|\t\t\t\t\t\t\t\t|");
    println!("|Wind\t\tHumidity\tFeels like\t\t\t|");
    println!(
        "|{} km/h\t{}%\t\t{}°\t\t\t\t\t\t\t|",
        w.wind_kph, w.humidity, w.feelslike_c
    );
    println!("|\t\t\t\t\t\t\t\t|");
    println!("|Visibility\tUV index\tPressure\tDew point\t|");
    println!(
        "|{} km\t\t{}\t\t{} mb\t\t{}°\t\t|",
        w.vis_km, w.uv, w.pressure_mb, w.dewpoint_c
    );
    println!("+--------------------------------------------------------------+");
}

pub fn get_dummy_data() -> Result<WeatherData, Box<dyn std::error::Error>> {
    let mut raw_json = String::new();
    let _ = fs::File::open("dummy.json")?.read_to_string(&mut raw_json);
    let data: WeatherData = serde_json::from_str(&raw_json)?;

    Ok(data)
}

pub fn get_data(
    api_key: String,
    location: String,
) -> Result<WeatherData, Box<dyn std::error::Error>> {
    let base_url = String::from("http://api.weatherapi.com/v1/current.json");
    let url = base_url + "?key=" + &api_key + "&q=" + &location;
    let resp = reqwest::blocking::get(url)?.text()?;
    let data: WeatherData = serde_json::from_str(&resp)?;

    Ok(data)
}
