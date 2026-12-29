// A CLAP file must export `clap_entry`, which is data. Blood exports functions only.
#include <stdbool.h>
#include <stdint.h>

extern bool clap_tone_init(const char *path);
extern void clap_tone_deinit(void);
extern uint64_t clap_tone_factory(const char *id);

struct entry {
    uint32_t version[3];
    bool (*init)(const char *);
    void (*deinit)(void);
    uint64_t (*get_factory)(const char *);
};

__attribute__((visibility("default"))) const struct entry clap_entry = {
    {1, 2, 2}, clap_tone_init, clap_tone_deinit, clap_tone_factory};
