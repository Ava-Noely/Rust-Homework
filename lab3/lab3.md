# 1.了解命令行解释器

- 班级：软件2314班  学号：20232241384  姓名：周诗涵

### **一、核心组件实现方案**

#### 1. **命令执行模块**
```rust
use std::process::{Command, Stdio};

// 示例：执行带参数的外部命令
let output = Command::new("ls")
    .arg("-l")  // 参数解析
    .arg("-a")
    .stdout(Stdio::piped())  // 捕获输出
    .spawn()?  // 启动子进程
    .wait_with_output()?;  // 等待完成

println!("{}", String::from_utf8(output.stdout)?);
```
#### 2. **I/O 交互模块**
```rust
use std::io::{self, Write};

// 读取用户输入
let mut input = String::new();
io::stdin().read_line(&mut input)?;  // 阻塞式读取

// 打印提示符
print!("> ");
io::stdout().flush()?;  // 立即刷新缓冲区
```
#### 3. **字符串处理**
```rust
let cmd = "ls -l /tmp";
let parts: Vec<&str> = cmd.split_whitespace().collect();
let (program, args) = (parts[0], &parts[1..]);
```
---

### **二、Shell 核心架构设计**

#### 1. **REPL 循环结构**
```rust
loop {
    print_prompt();
    let input = read_input();
    let (cmd, args) = parse_input(input);
    
    match cmd {
        "cd" => builtin_cd(args),
        "exit" => break,
        _ => execute_external(cmd, args),
    }
}
```

#### 2. **关键功能实现**

| 功能           | 实现方案                                                     |
| -------------- | ------------------------------------------------------------ |
| **管道(Pipe)** | `Command::new("cmd1").stdout(Stdio::piped()).spawn()` → `作为下一个命令的输入` |
| **重定向**     | `.stdout(File::create("out.txt")?)`                          |
| **后台运行**   | `spawn()` 不调用 `wait()`                                    |

#### 3. **错误处理实践**
```rust
#[derive(Debug)]
enum ShellError {
    Io(std::io::Error),
    Parse(String),
    Execution { cmd: String, status: ExitStatus },
}

// 为各错误类型实现 From trait
impl From<std::io::Error> for ShellError { ... }
```

# 2.代码实现

### （1）模块导入及自定义错误类型

- 运用标准库中的模块，提供shell所需的基本功能。

- 定义了三种可能的错误类型，覆盖了shell可能遇到的主要错误场景。

```rust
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
```

### （2）错误显示实现

实现了`Display` trait，使得错误可以友好地显示给用户。

```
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
```

### （3）Error trait实现

实现`Error` trait，使`ShellError`可以与其他Rust错误处理机制集成

```
//Error trait实现
impl Error for ShellError {}
```

### （4）From转换实现

允许将`io::Error`自动转换为`ShellError`，简化错误处理。

```
//from转换实现
impl From<io::Error> for ShellError {
    fn from(err: io::Error) -> Self {
        ShellError::Io(err)
    }
}
```

### （5）命令解析函数

- 去除输入字符串两端的空白
- 按空白字符分割输入
- 第一个部分作为命令，其余作为参数
- 如果没有命令则返回解析错误

```
//命令解析函数
fn parse_input(input: &str) -> Result<(&str, Vec<&str>), ShellError> {
    let mut parts = input.trim().split_whitespace();
    
    let command = parts.next().ok_or_else(|| {
        ShellError::Parse("请输入命令".to_string())
    })?;
    
    let args = parts.collect();
    
    Ok((command, args))
}
```

### （6）外部命令执行函数

- 使用`Command`创建新进程
- 设置命令参数
- 启动进程并处理可能的错误
- 等待进程结束并返回退出状态

```
//外部命令执行函数
fn execute_command(command: &str, args: &[&str]) -> Result<ExitStatus, ShellError> {
    Command::new(command)
        .args(args)
        .spawn()
        .map_err(|e| ShellError::Execution(format!("无法执行命令 '{}': {}", command, e)))?
        .wait()
        .map_err(|e| ShellError::Execution(format!("等待命令完成失败: {}", e)))
}
```

### （7）内置命令处理

处理三种内置命令：

- `exit`: 退出shell

- `cd`: 切换目录(无参数时切换到HOME目录)

- `help`: 显示帮助信息

  ```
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
  ```

  ### （8）主REPL循环

  - 显示包含当前目录的提示符

  - 读取用户输入

  - 解析命令和参数

  - 优先处理内置命令

  - 执行外部命令并处理结果

    ```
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
    ```

    ### （9）主函数

    启动shell并在出错时显示错误信息，以非零状态码退出。

    ```rust
    fn main() {
        if let Err(e) = run_shell() {
            eprintln!("错误: {}", e);
            std::process::exit(1);
        }
    }
    ```

    # 3.运行结果

![image-20250523215908816](C:\Users\ASUS\AppData\Roaming\Typora\typora-user-images\image-20250523215908816.png)