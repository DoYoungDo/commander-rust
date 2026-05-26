use commander_rust::{Action, Context, Varaint, new};
use std::env;

fn main() {
    let mut app = new("todo");
    app.description("待办项").version("0.0.1").arguments(
        "[todo...]",
        "添加 待办项",
        Varaint::empty(),
    );

    app.command("add", "添加 待办项")
        .arguments("<todo...>", "待办项", Varaint::empty())
        .options("-d, --done", "添加时完成", Varaint::from_bool(false))
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("add todo: {:?}", ctx.args());
        }) as Action));

    app.command("rm", "删除 待办项")
        .arguments("<index...>", "索引序号", Varaint::empty())
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("rm todo: {:?}", ctx.args());
        }) as Action));

    app.command("mod", "修改 待办项")
        .arguments("<index>", "索引序号", Varaint::empty())
        .arguments("[todo]", "待办内容", Varaint::empty())
        .options("-a, --append", "在原内容上追加", Varaint::from_bool(false))
        .options("-i, --insert", "在原内容上头插", Varaint::from_bool(false))
        .options("-d, --done [done]", "修改为完成", Varaint::empty())
        .options(
            "-p, --priority <priority>",
            "设置优先级，取值1-5",
            Varaint::empty(),
        )
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("mod todo index: {:?}", ctx.args());
        }) as Action));

    app.command("list", "显示 待办项")
        .arguments("[range]", "显示范围", Varaint::empty())
        .options("-d, --done [done]", "只显示完成的", Varaint::empty())
        .options("-c, --count", "显示数量", Varaint::from_bool(false))
        .action(Some(Box::new(|_ctx: &mut Context| {
            println!("list todos");
        }) as Action));

    app.command("done", "完成 待办项")
        .arguments("<index...>", "索引序号", Varaint::empty())
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("done todo: {:?}", ctx.args());
        }) as Action));

    app.command("mv", "移动 待办项")
        .arguments("<index>", "待移动的待办项索引序号", Varaint::empty())
        .arguments("<distindex>", "目标索引序号", Varaint::empty())
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("mv todo: {:?}", ctx.args());
        }) as Action));

    app.command("find", "查找 待办项")
        .arguments("<todo...>", "查找内容", Varaint::empty())
        .options(
            "-c, --caseSensitive",
            "区分大小写",
            Varaint::from_bool(false),
        )
        .options("-s, --single", "匹配单个条件", Varaint::from_bool(false))
        .options("-d, --done [done]", "匹配完成待办", Varaint::empty())
        .action(Some(Box::new(|ctx: &mut Context| {
            println!("find todo: {:?}", ctx.args());
        }) as Action));

    app.command("clear", "清空 待办项")
        .action(Some(Box::new(|_ctx: &mut Context| {
            println!("clear all todos");
        }) as Action));

    app.action(Some(Box::new(|ctx: &mut Context| {
        let todo = ctx.args();
        println!("add todo: {:?}", todo);
    }) as Action));

    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(err) = app.parse(&args) {
        eprintln!("error: {}", err);
        std::process::exit(1);
    }
}
