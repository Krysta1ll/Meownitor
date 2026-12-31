#include "smc.h"
#include <IOKit/IOKitLib.h>
#include <math.h>
#include <string.h>

// The layout the driver of the controller takes. Apple has not described it; it has been the same since the first Intel Macs.
typedef struct {
    uint32_t key;
    struct { uint8_t major, minor, build, reserved; uint16_t release; } version;
    struct { uint16_t version, length; uint32_t cpu, gpu, memory; } limits;
    struct { uint32_t size, type; uint8_t attributes; } info;
    uint8_t result, status, command;
    uint32_t index;
    uint8_t bytes[32];
} Asked;
_Static_assert(sizeof(Asked) == 80, "the driver refuses any other size");

enum { CALL = 2, READ = 5, DESCRIBE = 9, NUMBER = 'flt ' };

static bool ask(io_connect_t to, Asked *a, uint8_t command) {
    Asked said = {0};
    size_t size = sizeof said;
    a->command = command;
    if (IOConnectCallStructMethod(to, CALL, a, sizeof *a, &said, &size) != KERN_SUCCESS || said.result != 0) return false;
    if (command == DESCRIBE) a->info = said.info; else memcpy(a->bytes, said.bytes, sizeof said.bytes);
    return true;
}

float smc_number(const char *key) {
    static io_connect_t to;
    if (strlen(key) != 4) return NAN;
    if (!to) {
        io_service_t s = IOServiceGetMatchingService(kIOMainPortDefault, IOServiceMatching("AppleSMC"));
        if (!s) return NAN;
        kern_return_t opened = IOServiceOpen(s, mach_task_self(), 0, &to);
        IOObjectRelease(s);
        if (opened != KERN_SUCCESS) { to = 0; return NAN; }
    }
    Asked a = { .key = (uint32_t)key[0] << 24 | (uint32_t)key[1] << 16 | (uint32_t)key[2] << 8 | (uint32_t)key[3] };
    if (!ask(to, &a, DESCRIBE) || a.info.type != NUMBER || a.info.size != 4 || !ask(to, &a, READ)) return NAN;
    float v;
    memcpy(&v, a.bytes, 4);
    return v;
}
