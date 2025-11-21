/*

Sync
Types for which it is safe to share references between threads.

The precise definition is: a type T is Sync if and only if &T is Send.
In other words, if there is no possibility of undefined behavior (including data races)
when passing &T references between threads.

Types which are not Sync

1. Rc -> &Rc is not send
2. Cell<T> -> &Cell<T> is not Send but Cell<T> is send
3. RefCell<T> -> &RefCell<T> is not send but RefCell<T> is send.

 */