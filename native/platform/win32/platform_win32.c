#include "platform_win32.h"

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(PlatformError) == 8, "PlatformError ABI size mismatch");
_Static_assert(sizeof(PlatformWindowDesc) == 32, "PlatformWindowDesc ABI size mismatch");
_Static_assert(sizeof(PlatformEvent) == 40, "PlatformEvent ABI size mismatch");
#endif

uint32_t PLATFORM_CALL platform_abi_version(void)
{
    return PLATFORM_ABI_VERSION;
}
