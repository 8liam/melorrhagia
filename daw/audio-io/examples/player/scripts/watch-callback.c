// Test tool, not part of the program. Loaded with DYLD_INSERT_LIBRARIES, it wraps the render
// callback the program gives CoreAudio and counts the allocator, lock and blocking calls made
// while that callback runs, on whatever thread it runs.
#include <AudioToolbox/AudioToolbox.h>
#include <execinfo.h>
#include <os/lock.h>
#include <os/os_sync_wait_on_address.h>
#include <pthread.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>

// The thread inside the callback. A plain word: thread-local storage allocates on first use.
static _Atomic(pthread_t) inside;
static atomic_ulong calls;
static AURenderCallbackStruct real;
// The number of the first callback that wrote a sample other than 0.
static atomic_ulong first_sound;

#define KINDS(X) X(malloc) X(calloc) X(realloc) X(free) X(posix_memalign) X(mutex_lock) X(mutex_trylock) \
    X(unfair_lock) X(wait_on_address) X(wait_timeout) X(nanosleep) X(sched_yield) X(write) X(mmap) X(munmap) X(madvise) X(thread_create)
#define DECLARE(k) static atomic_ulong n_##k;
KINDS(DECLARE)
#define COUNT(k) do { if (pthread_self() == atomic_load_explicit(&inside, memory_order_relaxed)) atomic_fetch_add_explicit(&n_##k, 1, memory_order_relaxed); } while (0)
#define INTERPOSE(mine, theirs) \
    __attribute__((used, section("__DATA,__interpose"))) static struct { const void *a, *b; } i_##mine = { (const void *)mine, (const void *)theirs };

static OSStatus wrapper(void *ctx, AudioUnitRenderActionFlags *f, const AudioTimeStamp *t, UInt32 bus, UInt32 n, AudioBufferList *io) {
    atomic_store(&inside, pthread_self());
    OSStatus s = real.inputProc(real.inputProcRefCon, f, t, bus, n, io);
    atomic_store(&inside, NULL);
    unsigned long number = atomic_fetch_add(&calls, 1) + 1;
    if (!atomic_load(&first_sound)) {
        const float *x = io->mBuffers[0].mData;
        for (UInt32 i = 0; i < io->mBuffers[0].mDataByteSize / sizeof(float); i++) if (x[i] != 0) { atomic_store(&first_sound, number); break; }
    }
    return s;
}
static OSStatus w_set(AudioUnit u, AudioUnitPropertyID id, AudioUnitScope sc, AudioUnitElement el, const void *d, UInt32 size) {
    if (id == kAudioUnitProperty_SetRenderCallback) {
        real = *(const AURenderCallbackStruct *)d;
        AURenderCallbackStruct mine = { wrapper, NULL };
        return AudioUnitSetProperty(u, id, sc, el, &mine, size);
    }
    return AudioUnitSetProperty(u, id, sc, el, d, size);
}
// Where each malloc inside a callback came from, printed at exit with WATCH_TRACE=1.
static void *trace[16][12];
static int traced[16];
static unsigned long traced_in[16];
static atomic_int traces;
static void *w_malloc(size_t n) {
    COUNT(malloc);
    if (pthread_self() == atomic_load_explicit(&inside, memory_order_relaxed)) {
        int i = atomic_fetch_add(&traces, 1);
        if (i < 16) { traced_in[i] = atomic_load(&calls) + 1; traced[i] = backtrace(trace[i], 12); }
    }
    return malloc(n);
}
static void *w_calloc(size_t a, size_t b) { COUNT(calloc); return calloc(a, b); }
static void *w_realloc(void *p, size_t n) { COUNT(realloc); return realloc(p, n); }
static void w_free(void *p) { COUNT(free); free(p); }
static int w_memalign(void **p, size_t a, size_t n) { COUNT(posix_memalign); return posix_memalign(p, a, n); }
static int w_lock(pthread_mutex_t *m) { COUNT(mutex_lock); return pthread_mutex_lock(m); }
static int w_trylock(pthread_mutex_t *m) { COUNT(mutex_trylock); return pthread_mutex_trylock(m); }
static void w_unfair(os_unfair_lock_t l) { COUNT(unfair_lock); os_unfair_lock_lock(l); }
static int w_wait(void *a, uint64_t v, size_t s, os_sync_wait_on_address_flags_t f) { COUNT(wait_on_address); return os_sync_wait_on_address(a, v, s, f); }
static int w_waitt(void *a, uint64_t v, size_t s, os_sync_wait_on_address_flags_t f, os_clockid_t c, uint64_t t) { COUNT(wait_timeout); return os_sync_wait_on_address_with_timeout(a, v, s, f, c, t); }
static int w_nanosleep(const struct timespec *a, struct timespec *b) { COUNT(nanosleep); return nanosleep(a, b); }
static int w_yield(void) { COUNT(sched_yield); return sched_yield(); }
static ssize_t w_write(int fd, const void *p, size_t n) { COUNT(write); return write(fd, p, n); }
static void *w_mmap(void *a, size_t n, int p, int f, int fd, off_t o) { COUNT(mmap); return mmap(a, n, p, f, fd, o); }
static int w_munmap(void *a, size_t n) { COUNT(munmap); return munmap(a, n); }
static int w_madvise(void *a, size_t n, int h) { COUNT(madvise); return madvise(a, n, h); }
static int w_create(pthread_t *t, const pthread_attr_t *a, void *(*f)(void *), void *c) { COUNT(thread_create); return pthread_create(t, a, f, c); }
INTERPOSE(w_set, AudioUnitSetProperty) INTERPOSE(w_malloc, malloc) INTERPOSE(w_calloc, calloc) INTERPOSE(w_realloc, realloc)
INTERPOSE(w_free, free) INTERPOSE(w_memalign, posix_memalign) INTERPOSE(w_lock, pthread_mutex_lock) INTERPOSE(w_trylock, pthread_mutex_trylock)
INTERPOSE(w_unfair, os_unfair_lock_lock) INTERPOSE(w_wait, os_sync_wait_on_address) INTERPOSE(w_waitt, os_sync_wait_on_address_with_timeout)
INTERPOSE(w_nanosleep, nanosleep) INTERPOSE(w_yield, sched_yield) INTERPOSE(w_write, write) INTERPOSE(w_mmap, mmap) INTERPOSE(w_munmap, munmap)
INTERPOSE(w_madvise, madvise) INTERPOSE(w_create, pthread_create)

__attribute__((destructor)) static void report(void) {
    unsigned long total = 0;
    dprintf(2, "watched callbacks: %lu, first sound in callback %lu\n", atomic_load(&calls), atomic_load(&first_sound));
#define PRINT(k) { unsigned long v = atomic_load(&n_##k); total += v; if (v) dprintf(2, "  %s: %lu\n", #k, v); }
    KINDS(PRINT)
    if (getenv("WATCH_TRACE")) for (int i = 0; i < 16 && traced[i]; i++) { dprintf(2, "malloc in callback %lu:\n", traced_in[i]); backtrace_symbols_fd(trace[i], traced[i], 2); }
    dprintf(2, "allocator, lock and blocking calls inside them: %lu\n", total);
}
