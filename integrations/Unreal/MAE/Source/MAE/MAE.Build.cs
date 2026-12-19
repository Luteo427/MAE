using UnrealBuildTool;
using System.IO;
public class MAE : ModuleRules {
 public MAE(ReadOnlyTargetRules Target) : base(Target) {
    PCHUsage=PCHUsageMode.UseExplicitOrSharedPCHs;
    PublicDependencyModuleNames.AddRange(new[]{"Core","CoreUObject","Engine"});
    PrivateDependencyModuleNames.Add("Projects");
    var native=Path.Combine(PluginDirectory,"Binaries","ThirdParty","Win64");
    PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory,"ThirdParty","mae.dll.lib"));
    PublicDelayLoadDLLs.Add("mae.dll");
    RuntimeDependencies.Add(Path.Combine(native,"mae.dll"));
 }
}
