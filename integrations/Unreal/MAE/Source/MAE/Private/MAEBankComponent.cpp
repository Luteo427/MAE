#include "MAEBankComponent.h"
#include "mae.h"
#include "Misc/Paths.h"
UMAEBankComponent::UMAEBankComponent(){PrimaryComponentTick.bCanEverTick=true;}
bool UMAEBankComponent::LoadBank(){
 if(Context) return true;
 const auto File=FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectContentDir(),BankFile));
 Context=mae_open(TCHAR_TO_UTF8(*File));
 if(!Context) UE_LOG(LogTemp,Error,TEXT("MAE: %s"),UTF8_TO_TCHAR(mae_error()));
 return Context!=0;
}
int64 UMAEBankComponent::PlayEvent(const FString& EventPath,float Parameter){return LoadBank()?mae_play(Context,TCHAR_TO_UTF8(*EventPath),Parameter):0;}
bool UMAEBankComponent::StopEvent(int64 Voice){return Context && mae_stop(Context,Voice);}
bool UMAEBankComponent::SetParameter(int64 Voice,float Value){return Context && mae_parameter(Context,Voice,Value);}
bool UMAEBankComponent::SetGlobalParameter(const FString& Name,float Value){return LoadBank() && mae_global(Context,TCHAR_TO_UTF8(*Name),Value);}
bool UMAEBankComponent::RecallSnapshot(int32 Index){return Index>=0 && LoadBank() && mae_snapshot(Context,Index);}
bool UMAEBankComponent::SetRelativeLocationForVoice(int64 Voice,FVector P){return Context && mae_position(Context,Voice,P.Y/100.,P.Z/100.,P.X/100.);}
void UMAEBankComponent::TickComponent(float Dt,ELevelTick T,FActorComponentTickFunction* F){Super::TickComponent(Dt,T,F);if(Context)mae_update(Context);}
void UMAEBankComponent::EndPlay(const EEndPlayReason::Type Why){if(Context){mae_close(Context);Context=0;}Super::EndPlay(Why);}

bool UMAEBankComponent::EnableLiveUpdate(int32 Port){return Port>=0 && Port<=65535 && LoadBank() && mae_live(Context,static_cast<uint16>(Port));}

bool UMAEBankComponent::SetNamedParameter(int64 Voice,const FString& Name,float Value){return Context && mae_named_parameter(Context,Voice,TCHAR_TO_UTF8(*Name),Value);}
