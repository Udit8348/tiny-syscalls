#include <sys/wait.h>
#include <unistd.h>

int main(void)
{
    int p[2];
    if (pipe(p) == -1)
        return 1;

    pid_t child = fork();
    if (child == -1)
        return 1;

    if (child == 0) {
        close(p[1]);  // Child reads.
        char buf[64];
        ssize_t n = read(p[0], buf, sizeof buf);
        if (n > 0)
            write(STDOUT_FILENO, buf, (size_t)n);
        close(p[0]);
    } else {
        close(p[0]);  // Parent writes.
        write(p[1], "hello\n", 6);
        close(p[1]);
        waitpid(child, NULL, 0);
    }
}
