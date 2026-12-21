CFLAGS ?= -std=c11 -Wall -Wextra -Wpedantic

.PHONY: all run clean

all: pipe-demo.out

pipe-demo.out: pipe-demo.c
	$(CC) $(CPPFLAGS) $(CFLAGS) $(LDFLAGS) -o $@ $< $(LDLIBS)

run: pipe-demo.out
	./pipe-demo.out

clean:
	$(RM) pipe-demo.out
