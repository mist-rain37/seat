use std::collections::HashSet;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config{
    pub row:u16,
    pub column:u16,
    pub total:i32,
    
    #[serde(default)]
    pub exclude:HashSet<String>,

    #[serde(default="default_step")]
    pub step:u16,

    #[serde(default="default_input")]
    pub input:String,

    #[serde(default="default_input_sheet")]
    pub input_sheet:String,

    #[serde(default="default_input_column")]
    pub input_column:usize,

    #[serde(default="default_input_skip")]
    pub input_skip:usize,

    #[serde(default="default_output")]
    pub output:String,

    pub style:StyleConfig,
}

#[derive(Debug, Deserialize)]
pub struct StyleConfig{
    #[serde(default="default_space")]
    pub space:u16,

    #[serde(default="default_font_size")]
    pub font_size:i32,

    #[serde(default="default_column_width")]
    pub column_width:i32,

    #[serde(default="default_row_height")]
    pub row_height:i32,
}

pub fn read_config()
    ->Result<Config, Box<dyn std::error::Error>>{
    let content=std::fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&content)?;
    Ok(config)
}
const STEP:u16=2; //每组的列数
const INPUT_COLUMN:usize=2;
const INPUT_SKIP:usize=2;
const SPACE:u16=1; //空格数
const FONT_SIZE:i32=24;
const COLUMN_WIDTH:i32=15;
const ROW_HEIGHT:i32=40;


const fn default_step()->u16{STEP}
fn default_input()->String{String::from("data.xlsx")}
fn default_input_sheet()->String{String::from("Sheet1")}
const fn default_input_column()->usize{INPUT_COLUMN}
const fn default_input_skip()->usize{INPUT_SKIP}
fn default_output()->String{String::from("output.xlsx")}
const fn default_space()->u16{SPACE}
const fn default_font_size()->i32{FONT_SIZE}
const fn default_column_width()->i32{COLUMN_WIDTH}
const fn default_row_height()->i32{ROW_HEIGHT}
