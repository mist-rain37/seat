pub mod config;
pub mod log;
use calamine::{Reader,DataType};
use rust_xlsxwriter::{Workbook, Format, FormatAlign, FormatBorder};
fn main() {
    let config:config::Config=
        match config::read_config(){
            Ok(c)=>c,
            Err(e)=>{
                log::elog("error:",&format!("{e}\n提示:这可能是因为缺乏配置文件或必要的配置项"));
                log::pause();
                std::process::exit(1);
            }
    };

    let n=config.row; //行数
    let m=config.column; //列数
    let total=config.total; //总人数
    let step=config.step;
    let space=config.style.space;

    //输入
    let mut wb_in = calamine::open_workbook_auto(config.input).unwrap();
    let ws_in = wb_in.worksheet_range("Sheet1").unwrap();
    let mut names:Vec<String>=Vec::with_capacity(total as usize);
    for i in 0..total{
        let name=ws_in.get((i as usize +2,config.input_column))
            .unwrap().as_string().unwrap();
        if config.exclude.contains(&name) {continue;}
        names.push(name);

    }
    //输出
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
    ws_out.set_column_range_width(0, m+(m+step-1)/step*space-1,config.style.column_width).unwrap();
    ws_out.set_row_height(0,config.style.row_height).unwrap();

    for i in 1..=n {
        ws_out.set_row_height(i as u32,config.style.row_height).unwrap();
        for j in 0..(m+(m+step-1)/step*space) {
            if j%(step+space)<step {
                //println!("{}",get_index()); //调试代码
                ws_out.write_with_format(i as u32, j, &names[get_index() as usize], &fmt).unwrap();
            }
        }
    }
    wb_out.save(config.output).unwrap();

}



