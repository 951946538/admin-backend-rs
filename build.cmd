@echo off
REM ============================================================
REM admin-backend-rs 构建脚本
REM 用法:  build.cmd <cargo 参数...>
REM 示例:  build.cmd build            (debug 构建)
REM        build.cmd build --release  (release 构建)
REM        build.cmd run
REM
REM 作用: 临时为本进程配置工具链 PATH，不改系统环境变量
REM  - cargo/rustc      : %USERPROFILE%\.cargo\bin
REM  - MinGW-w64(as/gcc): %USERPROFILE%\dev-tools\mingw64\bin
REM    （dlltool 生成导入库时需要 GNU 汇编器 as.exe，rustup 精简工具链未附带）
REM ============================================================
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\dev-tools\mingw64\bin;%PATH%"
where cargo >nul 2>nul || (echo [build.cmd] 未找到 cargo，请确认 %USERPROFILE%\.cargo\bin 存在 & exit /b 1)
cargo %*
endlocal
