#include <stdint.h>
#include <stdbool.h>
typedef uint32_t Result;
typedef struct {uint64_t uid[2];} AccountUid;
#define R_FAILED(rc) ((rc)!=0)
#define R_SUCCEEDED(rc) ((rc)==0)
#define CUR_PROCESS_HANDLE 0xffff8001
#define InfoType_ProgramId 18
#define AccountServiceType_Application 0
Result svcGetInfo(uint64_t*,int,uint32_t,uint64_t);
Result accountInitialize(int);
Result accountGetPreselectedUser(AccountUid*);
static inline bool accountUidIsValid(const AccountUid*u){return u->uid[0]||u->uid[1];}
void accountExit(void);
