//! ringlog 库：固定大小的单文件环形日志。
//!
//! 命令行（`main.rs`）与需要嵌入日志能力的程序都通过这里使用引擎与应用层：
//! - [`engine`]：文件格式、环形读写、首屏定位；
//! - [`app`]：写入、读取/跟随与元信息输出。

#![deny(unsafe_code)]

pub mod app;
pub mod engine;
