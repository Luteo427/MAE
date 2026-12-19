#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* UTF-8 input; use a context only on the thread that opened it.
 * Zero indicates failure or an inactive instance. Error text is thread-local
 * and remains valid until the next runtime operation on the calling thread. */
uint32_t mae_version(void);
const char *mae_error(void);
uint64_t mae_open(const char *bank_path);
int32_t mae_close(uint64_t context);
uint64_t mae_play(uint64_t context,const char *event,float parameter);
int32_t mae_stop(uint64_t context,uint64_t instance);
int32_t mae_live(uint64_t context,uint16_t port); /* 0 disconnects */
int32_t mae_update(uint64_t context);
int32_t mae_named_parameter(uint64_t context,uint64_t instance,const char *name,float value);
int32_t mae_parameter(uint64_t context,uint64_t instance,float value);
int32_t mae_global(uint64_t context,const char *name,float value);
int32_t mae_position(uint64_t context,uint64_t instance,float right,float up,float forward);
int32_t mae_snapshot(uint64_t context,uint32_t index);
#ifdef __cplusplus
}
#endif
