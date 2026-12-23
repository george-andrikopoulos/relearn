#include <stdio.h>
#include <linux/types.h>
#include "clean.h"
int main(void) { struct exec_event e = {0}; printf("%llu\n", e.start_ns); return 0; }
