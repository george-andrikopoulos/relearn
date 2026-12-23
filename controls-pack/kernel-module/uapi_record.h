/* uapi_record.h: put the structs that cross to user space between BEGIN and END: padding is a compile error.
 * [R:a-struct-for-user-space-is-zeroed-first] what has no padding cannot send any. */
#ifndef UAPI_RECORD_H
#define UAPI_RECORD_H
#define UAPI_RECORDS_BEGIN _Pragma("GCC diagnostic push") _Pragma("GCC diagnostic error \"-Wpadded\"")
#define UAPI_RECORDS_END _Pragma("GCC diagnostic pop")
#endif
