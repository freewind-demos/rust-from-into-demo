fn main() {
    println!("=== Rust From/Into 演示 ===\n");

    // 1. From 和 Into 的基本用法
    println!("--- 基本转换 ---");
    let s = String::from("hello");
    let s2: String = "hello".into();
    println!("String: {} / {}", s, s2);

    // 2. 基本类型转换
    println!("\n--- 基本类型 ---");
    let i: i32 = 42.into();
    let f: f64 = i.into();
    let s: String = i.into();
    println!("i32 -> f64: {}", f);
    println!("i32 -> String: {}", s);

    // 3. 自定义类型实现 From
    println!("\n--- 自定义类型 ---");
    let p1 = Point::from((1, 2));
    let p2: Point = (3, 4).into();
    println!("Point: ({}, {})", p1.x, p2.x);

    // 4. String 转换
    println!("\n--- String 转换 ---");
    let num = 42;
    let s = num.to_string();
    let s2 = format!("数字: {}", num);
    println!("{}", s);
    println!("{}", s2);

    // 5. &str 和 String
    println!("\n--- &str <-> String ---");
    let s1: String = String::from("hello");
    let s2: &str = &s1;
    let s3: String = s2.to_string();
    println!("{}", s3);

    // 6. 数组和切片
    println!("\n--- 数组/切片 ---");
    let arr = [1, 2, 3, 4, 5];
    let slice: &[i32] = &arr;
    let vec: Vec<i32> = slice.into();
    println!("{:?}", vec);

    // 7. Option 和 Result
    println!("\n--- Option/Result ---");
    let opt: Option<i32> = Some(5);
    let res: Result<i32, &str> = Ok(42);

    let val = opt.unwrap_or(0);
    println!("Option: {}", val);

    // 8. TryFrom/TryInto
    println!("\n--- TryFrom/TryInto ---");
    use std::convert::TryFrom;
    use std::convert::TryInto;

    let large: i64 = 1000;
    let small: i32 = i32::try_from(large).unwrap();
    println!("i64 -> i32: {}", small);

    // 9. FromStr
    println!("\n--- FromStr ---");
    use std::str::FromStr;
    let num = i32::from_str("123").unwrap();
    let float = f64::from_str("3.14").unwrap();
    println!("解析: {} / {}", num, float);

    // 10. IntoIterator
    println!("\n--- IntoIterator ---");
    let v = vec![1, 2, 3];
    for i in v {
        print!("{} ", i);
    }
    println!();

    println!("\n=== 总结 ===");
    println!("From/Into 是类型转换的核心 trait");
    println!("实现了 From<T> 就自动有了 Into<U>");
    println!("TryFrom/TryInto 用于可能失败的转换");
    println!("FromStr 用于从字符串解析");
}

// 自定义类型实现 From
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl From<(i32, i32)> for Point {
    fn from(coords: (i32, i32)) -> Self {
        Point {
            x: coords.0,
            y: coords.1,
        }
    }
}
