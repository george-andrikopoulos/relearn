/* init_step.h: makes every step of module init fail on demand, so that init-steps.sh can test the unwind.
 *     ret = INIT_STEP(alloc_chrdev_region(&devt, 0, 1, "demo"));      a step that returns an errno
 *     cls = INIT_STEP_PTR(class_create("demo"));                      a step that returns ERR_PTR
 *     tab = INIT_STEP_NULL(kzalloc(64, GFP_KERNEL));                  a step that returns NULL
 * With -DINIT_STEP_TEST the module takes fail_at=N: step N is not run and reports a failure. Without it, nothing is added.
 * [R:init-unwinds-in-reverse-what-it-did] */
#ifndef INIT_STEP_H
#define INIT_STEP_H
#ifdef INIT_STEP_TEST
#include <linux/err.h>
#include <linux/moduleparam.h>
static int fail_at; module_param(fail_at, int, 0);
static int init_step_no_;
#define init_step_fails_() (++init_step_no_ == fail_at)
#define INIT_STEP(call) (init_step_fails_() ? -EL3HLT : (call))
#define INIT_STEP_PTR(call) (init_step_fails_() ? ERR_PTR(-EL3HLT) : (call))
#define INIT_STEP_NULL(call) (init_step_fails_() ? NULL : (call))
#else
#define INIT_STEP(call) (call)
#define INIT_STEP_PTR(call) (call)
#define INIT_STEP_NULL(call) (call)
#endif
#endif
