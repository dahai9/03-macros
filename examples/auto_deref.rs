use macros::AutoDeref;

#[allow(unused)]
#[derive(Debug,AutoDeref)]
#[deref(field = "inner",mutable = true)]
pub struct RespBulkString<T> {
    inner: T,
    nothing: (),
}

fn main(){

}