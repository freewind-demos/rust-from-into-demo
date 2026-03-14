# Rust From Into Demo

## 简介

演示 Rust 类型转换 trait。

## 基本原理

From/Into 是类型转换的核心 trait。实现了 From<T> 就自动有了 Into<U>。

## 启动和使用

```bash
cargo run
```

## 教程

### 基本转换

```rust
let s = String::from("hello");
let s2: String = "hello".into();
```

### 自定义类型

```rust
impl From<(i32, i32)> for Point {
    fn from(coords: (i32, i32)) -> Self {
        Point { x: coords.0, y: coords.1 }
    }
}
```

### TryFrom/TryInto

```rust
let large: i64 = 1000;
let small: i32 = i32::try_from(large).unwrap();
```
