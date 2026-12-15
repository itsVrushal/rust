#![feature(closure_lifetime_binder)]
use std::thread::{self, Scope, ScopedJoinHandle};
fn main() {
    thread::scope(for<'a, 'b>|s: &'a Scope<'a, 'b>| ->(){
        let _spawned:ScopedJoinHandle<'a, ()> = s.spawn(|| { });
    });
}