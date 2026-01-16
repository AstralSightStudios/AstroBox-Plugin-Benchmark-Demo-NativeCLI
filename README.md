# AstroBox-Plugin-Benchmark-Demo-NativeCLI

这是用于给AstroBox V2和AstroBox V1插件系统性能测试插件设计的对照组CLI应用，使用Rust编写，尽可能等效于v2侧的[实现](https://github.com/AstralSightStudios/AstroBox-NG-Plugin-Official-Benchmark-Demo)。

测分算法、v2/v1对照组详见[这里](https://github.com/AstralSightStudios/AstroBox-NG-Plugin-Official-Benchmark-Demo/blob/main/README.md)

## 测分规则
使用参数 `--n1 300000000 --n2 200000000 --warmup 3 --repeats 9 --seed 12345`
