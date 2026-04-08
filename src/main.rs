/*
各种集合：vector、String、HashMap
*/

/*
Vector
Vec<T>
由标准库提供
可以存储多个相同类型的数据
在内存上连续存放
创建vector：使用Vec::new()函数
           使用初始值创建Vec<T>，使用vec!宏
使用push方法向vector添加元素
读取vector中的元素：索引法或get法
                 这两种方法在vector越界时，索引法会panic，get法会返回none
遍历vector：for循环
在vector中存储enum来使得vector可以存储不同类型的数据
*/
#[derive(Debug)]
enum SpreadsheetCell
{
    Int(i32),
    Float(f64),
    Text(String)
}

fn main() 
{
    let mut v1: Vec<i32> =Vec::new();
    let mut v2=vec![1,2,3];
    let mut v3=vec!
    [
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Float(10.12),
        SpreadsheetCell::Text(String::from("blue"))
    ];
    v1.push(1);
    let thrid=&v2[2];
    println!("The thrid element is {}",thrid);
    match v2.get(2)
    {
        Some(thrid)=>println!("The thrid element is {}",thrid),
        None=>println!("There is no thrid element")
    }
    for i in & mut v2
    {
        *i+=50;
    }
    for i in & mut v2
    {
        println!("{:?}",i);
    }
    for i in & mut v3
    {
        println!("{:?}",i);
    }
    // let second=&v2[1];
    // v2.push(5);
    // println!("The second element is {}",second);
}
