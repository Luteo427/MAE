#include "Modules/ModuleManager.h"
#include "Interfaces/IPluginManager.h"
#include "HAL/PlatformProcess.h"
#include "Misc/Paths.h"
class FMAEModule final : public IModuleInterface {
 void* Library = nullptr;
public:
 void StartupModule() override {
    auto Plugin=IPluginManager::Get().FindPlugin(TEXT("MAE"));
    if(Plugin.IsValid()) Library=FPlatformProcess::GetDllHandle(*FPaths::Combine(Plugin->GetBaseDir(),TEXT("Binaries/ThirdParty/Win64/mae.dll")));
 }
 void ShutdownModule() override { if(Library) FPlatformProcess::FreeDllHandle(Library); }
};
IMPLEMENT_MODULE(FMAEModule,MAE)
