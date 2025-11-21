

/*

Send: Types that can be transferred across thread boundaries.
if a type implements send, it means it's ok to pass that value to another thread.
Basically give away ownership of this to another thread.

Types that don't implement Send

MutexGuard -> Lot of OS expects the thread which held the lock should release the lock hence not send.
RC -> Rc uses non-atomic reference counting. Incrementing or decrementing the count is not thread-safe.
      If two threads changed the count at the same time, a data race could occur. Basically on clone of
      a Rc you get a Rc pointing to same memory and two different threads drops or try update reference
      count can cause issue.
 */