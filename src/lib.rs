mod send;
mod sync;

/*

Send and Sync are both marker traits.
Marker traits: Primitive traits and types representing basic properties of types. Special traits with no method.

Send and Sync are also auto traits, means that compiler will automatically implement this trait for you,
if all the members of that types also implement the traits.
For auto trait you have to chose not to implement and if some members don't implement, but you know what
you are doing you can implement auto trait for the type.
 */

/*
Type that are send but not Sync
1. Cell<T>
2. RefCell<T>

Any type that provide interior mutability is not sync

Type that are sync but not send

Raw const and mut pointers are not Send and not Sync.
Basically if you are using raw pointers think carefully for thread safety.
Hence, not implemented by default.

MutexGuard<T> -> Ok to have a reference as you won't drop the Guard.


 */