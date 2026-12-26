--------------------------------------
Cargo
--------------------------------------
    # 创建项目
        cargo new [app]
            * 在当前目录下创建 app 项目
    
    # 初始化已有项目
        cargo init
            * 进入项目目录，执行
    
    # 检查
        cargo check 
            * 不编译，只检查是否可编译
        
    # 编译
        cargo build
            * 编译构建，默认生成的可执行文件 target/debug/<app>

            --release
                * 以启用优化方式编译项目，发布编译（更耗时）。
                * 这会在 target/release 而不是 target/debug 下生成可执行文件。

    # 编译并运行
        cargo run
            * Debug 模式
    
    # 升级依赖
        cargo update
            * 忽略 Cargo.lock 文件，并重新计算、回写所有符合 Cargo.toml 中声明的最新版本。

    # 清理
        cargo clean
            * 删除 Target 目录


--------------------------------------
Cargo 配置文件 - Cargo.toml
--------------------------------------

--------------------------------------
Cargo 依赖 - crate
--------------------------------------
    # crate 是一组 rust 源码文件
        * Registry 官网 https://crates.io/
    

