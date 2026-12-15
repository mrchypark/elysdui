#import <dlfcn.h>
#import <mach-o/loader.h>
#import <stdio.h>
#import <stdlib.h>

static void SDUITestBundleIdentityAnchor(void) {}

__attribute__((constructor))
static void SDUITestBundleIdentityLoad(void) {
    Dl_info image = {0};
    if (!dladdr((const void *)SDUITestBundleIdentityAnchor, &image) || !image.dli_fbase) {
        fprintf(stderr, "SDUI_XCTEST_UUID actual=unavailable\n");
        fflush(stderr);
        return;
    }
    const struct mach_header_64 *header = image.dli_fbase;
    const struct load_command *command = (const void *)(header + 1);
    for (uint32_t index = 0; index < header->ncmds; index++) {
        if (command->cmd == LC_UUID && command->cmdsize >= sizeof(struct uuid_command)) {
            const struct uuid_command *uuid = (const void *)command;
            fprintf(stderr, "SDUI_XCTEST_UUID actual=%02X%02X%02X%02X-%02X%02X-%02X%02X-%02X%02X-%02X%02X%02X%02X%02X%02X expected=%s\n", uuid->uuid[0], uuid->uuid[1], uuid->uuid[2], uuid->uuid[3], uuid->uuid[4], uuid->uuid[5], uuid->uuid[6], uuid->uuid[7], uuid->uuid[8], uuid->uuid[9], uuid->uuid[10], uuid->uuid[11], uuid->uuid[12], uuid->uuid[13], uuid->uuid[14], uuid->uuid[15], getenv("SDUI_XCTEST_UUID") ?: "missing");
            fflush(stderr);
            return;
        }
        command = (const void *)command + command->cmdsize;
    }
    fprintf(stderr, "SDUI_XCTEST_UUID actual=unavailable\n");
    fflush(stderr);
}
