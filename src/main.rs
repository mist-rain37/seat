use crate::workbook::{read_from_workbook, write_to_workbook};

pub mod config;
pub mod log;
pub mod workbook;


fn main() {
    //读入配置
    let config:config::Config=
        match config::read_config(){
            Ok(c)=>c,
            Err(e)=>{
                log::elog("error:",&format!("{e}\n提示:这可能是因为缺乏配置文件或必要的配置项"));
                log::pause();
                std::process::exit(1);
            }
    };

    if config.exclude.len()>config.total as usize 
        -config.row as usize 
        *config.column as usize
    {
        log::elog("error:","排除的人过多");
        log::pause();
        std::process::exit(1);
    }

    //读入文件
    let names: Vec<String>={
        match read_from_workbook(&config){
            Ok(c)=>c,
            Err(e)=>{
                log::elog("error:",&format!("{e}\n提示:这可能是因为输入文件名不匹配或正在被占用"));
                log::pause();
                std::process::exit(1);
            }
        }
    };

    //输出文件
    match write_to_workbook(&config, &names){
        Ok(())=> {}
        Err(e)=>{
            log::elog("error:",e);
            log::pause();
            std::process::exit(1);
        }
    };

}



