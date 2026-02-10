use std::{
    env,
    io::{self, Write},
    process::{Command, ExitStatus},
    error::Error,
    fmt,
};

// 自定义错误类型
#[derive(Debug)]
enum ShellError {
    Io(io::Error),
    Parse(String),
    Execution(String),
}

//错误显示实现
impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShellError::Io(e) => write!(f, "IO错误: {}", e),
            ShellError::Parse(s) => write!(f, "解析错误: {}", s),
            ShellError::Execution(s) => write!(f, "执行错误: {}", s),
        }
    }
}

//Error trait实现
impl Error for ShellError {}

//from转换实现
impl From<io::Error> for ShellError {
    fn from(err: io::Error) -> Self {
        ShellError::Io(err)
    }
}

//命令解析函数
fn parse_input(input: &str) -> Result<(&str, Vec<&str>), ShellError> {
    let mut parts = input.trim().split_whitespace();
    
    let command = parts.next().ok_or_else(|| {
        ShellError::Parse("请输入命令".to_string())
    })?;
    
    let args = parts.collect();
    
    Ok((command, args))
}

//外部命令执行函数
fn execute_command(command: &str, args: &[&str]) -> Result<ExitStatus, ShellError> {
    Command::new(command)
        .args(args)
        .spawn()
        .map_err(|e| ShellError::Execution(format!("无法执行命令 '{}': {}", command, e)))?
        .wait()
        .map_err(|e| ShellError::Execution(format!("等待命令完成失败: {}", e)))
}

//内置命令处理
fn handle_builtin(command: &str, args: &[&str]) -> Result<bool, ShellError> {
    match command {
        "exit" => {
            println!("再见！");
            std::process::exit(0);
        }
        "cd" => {
            if args.is_empty() {
                let home = env::var("HOME").map_err(|_| {
                    ShellError::Execution("无法获取HOME环境变量".to_string())
                })?;
                env::set_current_dir(home)?;
            } else {
                env::set_current_dir(args[0])?;
            }
            Ok(true)
        }
        "help" => {
            println!("内置命令:");
            println!("  exit      - 退出shell");
            println!("  cd <dir>  - 切换目录");
            println!("  help      - 显示帮助");
            println!("其他命令将作为系统命令执行");
            Ok(true)
        }
        _ => Ok(false),  // 不是内置命令
    }
}

//主REPL循环
fn run_shell() -> Result<(), ShellError> {
    println!("欢迎使用Rust Shell! 输入'help'获取帮助");
    
    loop {
        // 显示提示符(包含当前目录)
        let current_dir = env::current_dir()?;
        print!("{} $ ", current_dir.display());
        io::stdout().flush()?;
        
        // 读取输入
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        
        // 解析命令
        let (command, args) = parse_input(&input)?;
        
        // 处理内置命令
        if handle_builtin(command, &args)? {
            continue;
        }
        
        // 执行外部命令
        match execute_command(command, &args) {
            Ok(status) => {
                if !status.success() {
                    eprintln!("命令执行失败，退出码: {}", status);
                }
            }
            Err(e) => eprintln!("{}", e),
        }
    }
}

fn main() {
    if let Err(e) = run_shell() {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}