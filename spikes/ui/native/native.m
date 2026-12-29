// The few things Blood's ui package does not offer on a Mac.
#import <AppKit/AppKit.h>
#include <stdint.h>
#include <time.h>

uint64_t proof_thread_ns(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }

uint64_t proof_process_ns(void) { return clock_gettime_nsec_np(CLOCK_PROCESS_CPUTIME_ID); }
