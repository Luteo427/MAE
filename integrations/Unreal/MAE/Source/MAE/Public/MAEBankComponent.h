#pragma once
#include "CoreMinimal.h"
#include "Components/ActorComponent.h"
#include "MAEBankComponent.generated.h"
UCLASS(ClassGroup=(Audio), meta=(BlueprintSpawnableComponent))
class MAE_API UMAEBankComponent : public UActorComponent {
 GENERATED_BODY()
public:
 UMAEBankComponent();
 UPROPERTY(EditAnywhere,BlueprintReadWrite,Category="MAE") FString BankFile=TEXT("Main.maebank");
 UFUNCTION(BlueprintCallable,Category="MAE") bool LoadBank();
 UFUNCTION(BlueprintCallable,Category="MAE") bool EnableLiveUpdate(int32 Port=37103);
 UFUNCTION(BlueprintCallable,Category="MAE") int64 PlayEvent(const FString& EventPath,float Parameter=0);
 UFUNCTION(BlueprintCallable,Category="MAE") bool StopEvent(int64 Voice);
 UFUNCTION(BlueprintCallable,Category="MAE") bool SetNamedParameter(int64 Voice,const FString& Name,float Value);
 UFUNCTION(BlueprintCallable,Category="MAE") bool SetParameter(int64 Voice,float Value);
 UFUNCTION(BlueprintCallable,Category="MAE") bool SetGlobalParameter(const FString& Name,float Value);
 UFUNCTION(BlueprintCallable,Category="MAE") bool RecallSnapshot(int32 Index);
 UFUNCTION(BlueprintCallable,Category="MAE") bool SetRelativeLocationForVoice(int64 Voice,FVector ListenerSpaceCentimeters);
protected:
 void EndPlay(const EEndPlayReason::Type Reason) override;
 void TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction* Tick) override;
private:
 uint64 Context=0;
};
