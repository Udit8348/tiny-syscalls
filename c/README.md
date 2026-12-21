# Unix System Calls

## `read(2)` — read bytes from a file descriptor

```c
#include <unistd.h>
ssize_t read(int fd, void *buf, size_t count);
```

The kernel looks up `fd` in the caller’s descriptor table and copies up to `count` bytes into the userspace buffer `buf`.

Returns the number of bytes read, `0` at EOF for a nonzero request, or `-1` on error.

## `write(2)` — write bytes to a file descriptor

```c
#include <unistd.h>
ssize_t write(int fd, const void *buf, size_t count);
```

The kernel looks up `fd` in the caller’s descriptor table and copies up to `count` bytes from the userspace buffer `buf` to the destination.

Returns the number of bytes written or `-1` on error.

## `pipe(2)` — create a one-way byte stream

```c
#include <unistd.h>
int pipe(int p[2]);
```

`pipe(p)` creates a kernel pipe object and puts two file descriptor numbers in the caller’s userspace array: `p[0]` for reading and `p[1]` for writing. They index the calling process’s descriptor table; `p` holds no message bytes.

The pipe object manages a bounded buffer and tracks where to read and write next, which ends are open, and which readers or writers are waiting. A blocking read waits for data, and a blocking write waits for space, so either process can run first. An empty pipe with no writers returns `0` (EOF) on read; writing with no readers raises `SIGPIPE` (and fails with `EPIPE` if the signal is ignored).

Returns `0` on success or `-1` on error.

## `fork(2)` — create a child process

```c
#include <unistd.h>
pid_t fork(void);
```

Both processes continue from the `fork()` call. It returns `0` in the child and the child's PID in the parent. On error, it returns `-1` and creates no child.

The child gets its own file descriptor table, but inherited entries refer to the same open file descriptions as the parent's. A pipe created before `fork()` can therefore be used by both processes. Each process should close any pipe ends it doesn't use.

**Errors:** All four calls set `errno` on failure.
