use calamine::{Reader,DataType};
pub fn read_from_workbook(config:&crate::config::Config)
->Result<Vec<String>,Box<dyn std::error::Error>>{
    let total=config.total;
    let mut wb_in = calamine::open_workbook_auto(&config.input)?;
    let ws_in = wb_in.worksheet_range(&config.input_sheet)?;
    let mut names:Vec<String>=Vec::with_capacity(total as usize);
    for i in 0..total{
        let name=ws_in.get((i as usize +config.input_skip,config.input_column))
            .ok_or("内容为空")?.as_string().ok_or("内容为空")?;
        if config.exclude.contains(&name) {continue;}
        names.push(name);
    }
    Ok(names)
}

use rust_xlsxwriter::{Workbook, Format, FormatAlign, FormatBorder};
pub fn write_to_workbook(
    config:&crate::config::Config,
    names:&Vec<String>
)->Result<(),Box<dyn std::error::Error>>{
    
    let n=config.row; //行数
    let m=config.column; //列数
    let step=config.step;
    let space=config.style.space;

    let mut wb_out = Workbook::new();
    let ws_out=wb_out.add_worksheet();
    
    let fmt=Format::new()
        .set_align(FormatAlign::Center)//水平居中
        .set_align(FormatAlign::VerticalCenter)//垂直居中
        .set_border(FormatBorder::Thin)//全框线
        .set_font_size(config.style.font_size);//字体大小

    //定义一个闭包 其发挥类似迭代器的作用
    //正确性由调用方保证
    //索引从0开始
    let mut cnt=0;
    let mut get_index= ||{
        cnt+=1;
        let g=(cnt-1)/m; //组号
        let i=(cnt-1)%m; //组内序号:[0,m)
        //偶数组代表倒数
        if g % 2==0 {
            n*m-g/2*m-1-i 
            //经过测试,n*m换成total也成立,可以在total范围内给出数据
            //未来可以根据这个继续扩展功能
        }
        //正数
        else {
            g/2*m+i
        }

    };

    //生成文件
    ws_out.set_column_range_width(0, m+(m+step-1)/step*space-1,config.style.column_width)?;
    ws_out.set_row_height(0,config.style.row_height)?;

    for i in 1..=n {
        ws_out.set_row_height(i as u32,config.style.row_height)?;
        for j in 0..(m+(m+step-1)/step*space) {
            if j%(step+space)<step {
                //println!("{}",get_index()); //调试代码
                ws_out.write_with_format(i as u32, j, &names[get_index() as usize], &fmt)?;
            }
        }
    }
    wb_out.save(&config.output)?;
    Ok(())
}