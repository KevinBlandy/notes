# Rust 
    * 参考
        https://rust-lang.org/zh-CN/
        https://kaisery.github.io/trpl-zh-cn/

-------------------------------
Rust 安装 - rustup
-------------------------------
    # rustup
        * rustup 是安装和管理 rust 的工具。
    
    # rustup 安装和维护
        * 下载页面  https://rust-lang.org/tools/install
        
        * Mac/Linux
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

        * windows
            * 可能需要安装 Visual Studio，它提供了链接器以及编译程序所需的本地库

    
    # 维护
        * 查看版本
            rustc --version
        
        * 查看文档
            rustup doc

        * 更新 rust
            rustup update
        
        * 卸载 Rust 和 rustup
            rustup self uninstall
    
    # Path
        * 在 Rust 开发环境中，所有工具都安装在 ~/.cargo/bin 目录中。
        * 可以把此目录添加到 PATH
        * rustup 本身会尝试配置，但是可能失败
