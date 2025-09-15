use std::marker::PhantomPinned;
use std::pin::Pin;

fn will_panic() {
    struct SelfReferential {
        data: String,
        ptr: *const String,
    }

    impl SelfReferential {
        fn new(s: &str) -> Self {
            let data = s.to_string();
            let ptr = &data as *const String;
            Self { data, ptr }
        }

        fn print_data(&self) {
            unsafe { println!("{}", &*self.ptr as &str) };
        }
    }

    let obj = SelfReferential::new("hello");
    obj.print_data();

    let obj2 = obj;
    obj2.print_data();
}

fn main() {
    struct SelfReferential {
        data: String,
        ptr: *const String,
        _pin: PhantomPinned, // 标记为!Unpin类型
    }

    impl SelfReferential {
        fn new(s: &str) -> Pin<Box<Self>> {
            let mut boxed = Box::new(Self {
                data: s.to_string(),
                ptr: std::ptr::null(),
                _pin: PhantomPinned,
            });

            let pinned = unsafe { Pin::new_unchecked(&mut *boxed) };
            unsafe {
                let data_ptr = &pinned.data as *const String;
                (*pinned.get_unchecked_mut()).ptr = data_ptr;
            }

            unsafe { Pin::new_unchecked(boxed) }
        }

        fn print_data(self: Pin<&Self>) {
            unsafe {
                println!("数据内容: {}", &*self.ptr);
                println!("指针地址: {:p}", self.ptr);
                println!("实际地址: {:p}", &self.data);
            }
        }
    }

    let pinned_obj = SelfReferential::new("准确展示Pin错误的示例");
    pinned_obj.as_ref().print_data();

    // 1. 移动Pin<Box<Self>>是允许的（移动的是Box指针，非堆上数据）
    let mut moved_obj = pinned_obj;
    moved_obj.as_ref().print_data(); // 正常运行，地址不变

    // 2. 使用get_mut()获取内部可变引用（在最新Rust中允许）
    // 注意：这里返回的是&mut Pin<Box<Self>>，而非直接的&mut Self
    let mut_ref = moved_obj.as_mut();
    // 实际上相当于 &mut Pin<Box<Self>>，仍受Pin约束

    // 3. 通过Pin的安全方法修改数据（允许且安全）
    // mut_ref.data.push_str(" - 已修改");
    // 报错cannot borrow data in dereference of `Pin<&main::SelfReferential>` as mutable，需要unsafe

    unsafe {
        mut_ref.get_unchecked_mut().data.push_str(" - 已修改");
    }
    moved_obj.as_ref().print_data();

    // 4. 尝试直接移动内部数据（编译错误）
    // let inner = *moved_obj; // 错误：无法移动!Unpin类型

    // 5. 尝试绕过Pin直接修改指针（需要unsafe，不推荐）
    // unsafe {
    //     let raw = Pin::as_mut(&mut moved_obj).get_unchecked_mut();
    //     raw.ptr = std::ptr::null(); // 危险：破坏自引用
    // }
}
