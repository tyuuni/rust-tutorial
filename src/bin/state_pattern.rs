use std::fmt;

trait State: fmt::Debug {
    fn request_review(self: Box<Self>) -> Box<dyn State>;

    fn approve(self: Box<Self>) -> Box<dyn State>;

    fn content<'a>(&self, post: &'a Post) -> &'a str {
        ""
    }
}

#[derive(Debug)]
struct Draft;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        println!("状态变更：Draft -> PendingReview");
        Box::new(PendingReview)
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        println!("Draft 无法直接批准，状态不变");
        self
    }
}

#[derive(Debug)]
struct PendingReview;

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        println!("已经在审核中，状态不变");
        self
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        println!("状态变更：PendingReview -> Published");
        Box::new(Published)
    }
}

#[derive(Debug)]
struct Published;

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        println!("已发布文章无需审核，状态不变");
        self
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        println!("已发布文章无需再批准，状态不变");
        self
    }

    fn content<'a>(&self, post: &'a Post) -> &'a str {
        &post.content
    }
}

pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Self {
        Post {
            state: Some(Box::new(Draft)),
            content: String::new(),
        }
    }

    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    pub fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }

    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }

    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }

    pub fn current_state(&self) -> &dyn State {
        self.state.as_ref().unwrap().as_ref()
    }
}

fn main() {
    let mut post = Post::new();
    post.add_text("Rust 动态多态详解");

    println!("\n=== 当前状态: {:?} ===", post.current_state());
    println!("内容: '{}'", post.content());

    post.approve();

    post.request_review();
    println!("\n=== 当前状态: {:?} ===", post.current_state());
    println!("内容: '{}'", post.content());

    post.request_review();
    println!("\n=== 当前状态: {:?} ===", post.current_state());

    post.approve();
    println!("\n=== 当前状态: {:?} ===", post.current_state());
    println!("内容: '{}'", post.content());

    post.approve();
    println!("\n=== 当前状态: {:?} ===", post.current_state());
}
