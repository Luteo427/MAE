# Examples — Vehicles

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Car Engine

Путь `event:/Vehicles/Car Engine` · GUID `{0c8363b4-23af-4f9c-af4b-0951bfd37d84}`

| Связь | Значение |
|---|---|
| Банк | Vehicles |
| Основной выход | Vehicles → SFX → Master Bus |
| Дорожки | 190E-16V |
| Прямые ссылки на пресеты параметров | GameParameter, GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Vehicles/Car Engine/veh_car_engine_190E_01104.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_01560.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_01999.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_02549.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_02900.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_03472.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_03845.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_04329.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_04812.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_05845.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_06262.ogg`, `Vehicles/Car Engine/veh_car_engine_190E_06723.ogg`.

Состав документа по классам объектов: AutomationCurve × 5, AutomationPoint × 52, AutomationTrack × 5, Automator × 5, AutopitchModulator × 12, DistortionEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, FadeCurve × 21, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, ParameterProxy × 2, ProxyEffect × 2, SingleSound × 12, ThreeEQEffect × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (137)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Car Engine · outputFormat = 2 | folder → Vehicles · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / autopitch-modulator, MasterTagFolder / fade, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / send, MasterTagFolder / single-instrument, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · parameters → №9 ParameterProxy, №10 ParameterProxy · banks → Vehicles |
> | 2 | EventMixer | — | masterBus → №11 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №11 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №12 MixerBusEffectChain · panner → №13 MixerBusPanner · output → Vehicles |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №14 AutomationTrack, №15 AutomationTrack, №16 AutomationTrack, №17 AutomationTrack, №18 AutomationTrack · modules → №19 SingleSound, №20 SingleSound, №21 SingleSound, №22 SingleSound, №23 SingleSound, №24 SingleSound, №25 SingleSound, №26 SingleSound, №27 SingleSound, №28 SingleSound, №29 SingleSound, №30 SingleSound · mixerGroup → №31 190E-16V |
> | 8 | Timeline | isProxyEnabled = false | — |
> | 9 | ParameterProxy | — | modules → №19 SingleSound, №20 SingleSound, №21 SingleSound, №22 SingleSound, №23 SingleSound, №24 SingleSound, №25 SingleSound, №26 SingleSound, №27 SingleSound, №28 SingleSound, №29 SingleSound, №30 SingleSound · preset → RPM / GameParameter |
> | 10 | ParameterProxy | — | preset → Load / GameParameter |
> | 11 | EventMixerMaster | — | effectChain → №32 MixerBusEffectChain · panner → №33 MixerBusPanner · mixer → №2 EventMixer |
> | 12 | MixerBusEffectChain | — | effects → №34 MixerBusFader |
> | 13 | MixerBusPanner | — | — |
> | 14 | AutomationTrack | — | automator → №122 Automator |
> | 15 | AutomationTrack | — | automator → №123 Automator |
> | 16 | AutomationTrack | — | automator → №124 Automator |
> | 17 | AutomationTrack | — | automator → №125 Automator |
> | 18 | AutomationTrack | — | automator → №68 Automator |
> | 19 | SingleSound | isCutoff = true · start = 5000 · length = 1600.00048828125 · voiceStealing = 3 · looping = true | modulators → №35 AutopitchModulator · fadeInCurve → №36 FadeCurve · fadeOutCurve → №37 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_05845.ogg |
> | 20 | SingleSound | isCutoff = true · start = 2000.0000000000002 · length = 1000.0002441406248 · voiceStealing = 3 · volume = -8 · looping = true | modulators → №38 AutopitchModulator · fadeInCurve → №39 FadeCurve · fadeOutCurve → №40 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_02549.ogg |
> | 21 | SingleSound | isCutoff = true · start = 6000 · length = 1000.00048828125 · voiceStealing = 3 · looping = true | modulators → №41 AutopitchModulator · fadeInCurve → №42 FadeCurve · fadeOutCurve → №43 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_06262.ogg |
> | 22 | SingleSound | isCutoff = true · start = 3600 · length = 1000.00048828125 · voiceStealing = 3 · volume = -12 · looping = true | modulators → №44 AutopitchModulator · fadeInCurve → №45 FadeCurve · fadeOutCurve → №46 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_03845.ogg |
> | 23 | SingleSound | isCutoff = true · length = 1400.0001220703125 · voiceStealing = 3 · volume = 8 · looping = true | modulators → №47 AutopitchModulator · fadeOutCurve → №48 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_01104.ogg |
> | 24 | SingleSound | isCutoff = true · start = 4600 · length = 1000.00048828125 · voiceStealing = 3 · looping = true | modulators → №49 AutopitchModulator · fadeInCurve → №50 FadeCurve · fadeOutCurve → №51 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_04812.ogg |
> | 25 | SingleSound | isCutoff = true · start = 2600 · length = 1000.000244140625 · voiceStealing = 3 · volume = -10 · looping = true | modulators → №52 AutopitchModulator · fadeInCurve → №53 FadeCurve · fadeOutCurve → №54 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_02900.ogg |
> | 26 | SingleSound | isCutoff = true · start = 1599.9999999999998 · length = 1000.0002441406252 · voiceStealing = 3 · volume = -6 · looping = true | modulators → №55 AutopitchModulator · fadeInCurve → №56 FadeCurve · fadeOutCurve → №57 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_01999.ogg |
> | 27 | SingleSound | isCutoff = true · start = 999.99999999999977 · length = 1000.0001220703127 · voiceStealing = 3 · volume = -4 · looping = true | modulators → №58 AutopitchModulator · fadeInCurve → №59 FadeCurve · fadeOutCurve → №60 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_01560.ogg |
> | 28 | SingleSound | isCutoff = true · start = 4000 · length = 1000.00048828125 · voiceStealing = 3 · volume = -12 · looping = true | modulators → №61 AutopitchModulator · fadeInCurve → №62 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_04329.ogg |
> | 29 | SingleSound | isCutoff = true · start = 6600 · length = 3400 · voiceStealing = 3 · looping = true | modulators → №63 AutopitchModulator · fadeInCurve → №64 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_06723.ogg |
> | 30 | SingleSound | isCutoff = true · start = 3000 · length = 1000.000244140625 · voiceStealing = 3 · volume = -10 · looping = true | modulators → №65 AutopitchModulator · fadeInCurve → №66 FadeCurve · fadeOutCurve → №67 FadeCurve · audioFile → Vehicles/Car Engine/veh_car_engine_190E_03472.ogg |
> | 31 | EventMixerGroup | name = 190E-16V | automators → №68 Automator · effectChain → №69 MixerBusEffectChain · panner → №70 MixerBusPanner · output → №11 EventMixerMaster |
> | 32 | MixerBusEffectChain | — | effects → №71 MixerBusFader, №72 ProxyEffect, №73 ProxyEffect |
> | 33 | MixerBusPanner | — | — |
> | 34 | MixerBusFader | — | — |
> | 35 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 5845 | — |
> | 36 | FadeCurve | — | startPoint → №74 AutomationPoint · endPoint → №75 AutomationPoint |
> | 37 | FadeCurve | — | startPoint → №76 AutomationPoint · endPoint → №77 AutomationPoint · relatedModule → №21 SingleSound |
> | 38 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 2549 | — |
> | 39 | FadeCurve | — | startPoint → №78 AutomationPoint · endPoint → №79 AutomationPoint · relatedModule → №26 SingleSound |
> | 40 | FadeCurve | — | startPoint → №80 AutomationPoint · endPoint → №81 AutomationPoint · relatedModule → №25 SingleSound |
> | 41 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 6262 | — |
> | 42 | FadeCurve | — | startPoint → №82 AutomationPoint · endPoint → №83 AutomationPoint · relatedModule → №19 SingleSound |
> | 43 | FadeCurve | — | startPoint → №84 AutomationPoint · endPoint → №85 AutomationPoint · relatedModule → №29 SingleSound |
> | 44 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 3845 | — |
> | 45 | FadeCurve | — | startPoint → №86 AutomationPoint · endPoint → №87 AutomationPoint · relatedModule → №30 SingleSound |
> | 46 | FadeCurve | — | startPoint → №88 AutomationPoint · endPoint → №89 AutomationPoint · relatedModule → №28 SingleSound |
> | 47 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1050 | — |
> | 48 | FadeCurve | — | startPoint → №90 AutomationPoint · endPoint → №91 AutomationPoint · relatedModule → №27 SingleSound |
> | 49 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 4812 | — |
> | 50 | FadeCurve | — | startPoint → №92 AutomationPoint · endPoint → №93 AutomationPoint |
> | 51 | FadeCurve | — | startPoint → №94 AutomationPoint · endPoint → №95 AutomationPoint |
> | 52 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 2900 | — |
> | 53 | FadeCurve | — | startPoint → №96 AutomationPoint · endPoint → №97 AutomationPoint · relatedModule → №20 SingleSound |
> | 54 | FadeCurve | — | startPoint → №98 AutomationPoint · endPoint → №99 AutomationPoint · relatedModule → №30 SingleSound |
> | 55 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1999 | — |
> | 56 | FadeCurve | — | startPoint → №100 AutomationPoint · endPoint → №101 AutomationPoint · relatedModule → №27 SingleSound |
> | 57 | FadeCurve | — | startPoint → №102 AutomationPoint · endPoint → №103 AutomationPoint · relatedModule → №20 SingleSound |
> | 58 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1560 | — |
> | 59 | FadeCurve | — | startPoint → №104 AutomationPoint · endPoint → №105 AutomationPoint · relatedModule → №23 SingleSound |
> | 60 | FadeCurve | — | startPoint → №106 AutomationPoint · endPoint → №107 AutomationPoint · relatedModule → №26 SingleSound |
> | 61 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 4329 | — |
> | 62 | FadeCurve | — | startPoint → №108 AutomationPoint · endPoint → №109 AutomationPoint · relatedModule → №22 SingleSound |
> | 63 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 6723 | — |
> | 64 | FadeCurve | — | startPoint → №110 AutomationPoint · endPoint → №111 AutomationPoint · relatedModule → №21 SingleSound |
> | 65 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 3472 | — |
> | 66 | FadeCurve | — | startPoint → №112 AutomationPoint · endPoint → №113 AutomationPoint · relatedModule → №25 SingleSound |
> | 67 | FadeCurve | — | startPoint → №114 AutomationPoint · endPoint → №115 AutomationPoint · relatedModule → №22 SingleSound |
> | 68 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №116 AutomationCurve |
> | 69 | MixerBusEffectChain | — | effects → №117 MixerBusFader, №118 ThreeEQEffect, №119 DistortionEffect |
> | 70 | MixerBusPanner | — | — |
> | 71 | MixerBusFader | — | — |
> | 72 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 73 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 74 | AutomationPoint | position = 5000 · value = 0 · curveShape = -0.2547189 | — |
> | 75 | AutomationPoint | position = 5700 · value = 1 | — |
> | 76 | AutomationPoint | position = 6000 · value = 1 · curveShape = 0.254718989 | — |
> | 77 | AutomationPoint | position = 6600 · value = 0 | — |
> | 78 | AutomationPoint | position = 2000.0000000000002 · value = 0 · curveShape = -0.2547189 | — |
> | 79 | AutomationPoint | position = 2600 · value = 1 | — |
> | 80 | AutomationPoint | position = 2600 · value = 1 · curveShape = 0.25471893 | — |
> | 81 | AutomationPoint | position = 3000 · value = 0 | — |
> | 82 | AutomationPoint | position = 6000 · value = 0 · curveShape = -0.254718989 | — |
> | 83 | AutomationPoint | position = 6600 · value = 1 | — |
> | 84 | AutomationPoint | position = 6600 · value = 1 · curveShape = 0.25471893 | — |
> | 85 | AutomationPoint | position = 7000 · value = 0 | — |
> | 86 | AutomationPoint | position = 3600 · value = 0 · curveShape = -0.2547189 | — |
> | 87 | AutomationPoint | position = 4000 · value = 1 | — |
> | 88 | AutomationPoint | position = 4000 · value = 1 · curveShape = 0.25471893 | — |
> | 89 | AutomationPoint | position = 4600 · value = 0 | — |
> | 90 | AutomationPoint | position = 999.99999999999977 · value = 1 · curveShape = 0.25471893 | — |
> | 91 | AutomationPoint | position = 1400 · value = 0 | — |
> | 92 | AutomationPoint | position = 4600 · value = 0 · curveShape = -0.2547189 | — |
> | 93 | AutomationPoint | position = 5100 · value = 1 | — |
> | 94 | AutomationPoint | position = 5000 · value = 1 · curveShape = 0.25471893 | — |
> | 95 | AutomationPoint | position = 5600 · value = 0 | — |
> | 96 | AutomationPoint | position = 2600 · value = 0 · curveShape = -0.2547189 | — |
> | 97 | AutomationPoint | position = 3000 · value = 1 | — |
> | 98 | AutomationPoint | position = 3000 · value = 1 · curveShape = 0.25471893 | — |
> | 99 | AutomationPoint | position = 3600 · value = 0 | — |
> | 100 | AutomationPoint | position = 1599.9999999999998 · value = 0 · curveShape = -0.2547189 | — |
> | 101 | AutomationPoint | position = 1999.9999999999998 · value = 1 | — |
> | 102 | AutomationPoint | position = 2000.0000000000002 · value = 1 · curveShape = 0.25471893 | — |
> | 103 | AutomationPoint | position = 2600 · value = 0 | — |
> | 104 | AutomationPoint | position = 999.99999999999977 · value = 0 · curveShape = -0.2547189 | — |
> | 105 | AutomationPoint | position = 1400 · value = 1 | — |
> | 106 | AutomationPoint | position = 1599.9999999999998 · value = 1 · curveShape = 0.25471893 | — |
> | 107 | AutomationPoint | position = 1999.9999999999998 · value = 0 | — |
> | 108 | AutomationPoint | position = 4000 · value = 0 · curveShape = -0.2547189 | — |
> | 109 | AutomationPoint | position = 4600 · value = 1 | — |
> | 110 | AutomationPoint | position = 6600 · value = 0 · curveShape = -0.2547189 | — |
> | 111 | AutomationPoint | position = 7000 · value = 1 | — |
> | 112 | AutomationPoint | position = 3000 · value = 0 · curveShape = -0.2547189 | — |
> | 113 | AutomationPoint | position = 3600 · value = 1 | — |
> | 114 | AutomationPoint | position = 3600 · value = 1 · curveShape = 0.25471893 | — |
> | 115 | AutomationPoint | position = 4000 · value = 0 | — |
> | 116 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №120 AutomationPoint, №121 AutomationPoint |
> | 117 | MixerBusFader | — | — |
> | 118 | ThreeEQEffect | lowCrossover = 850 · highCrossover = 2800 · crossoverSlope = 0 | automators → №122 Automator, №123 Automator, №124 Automator |
> | 119 | DistortionEffect | level = 0.219999999 | automators → №125 Automator |
> | 120 | AutomationPoint | position = 1 · value = -0.479999989 | — |
> | 121 | AutomationPoint | position = -1 · value = -1.39999998 | — |
> | 122 | Automator | nameOfPropertyBeingAutomated = lowGain | automationCurves → №126 AutomationCurve |
> | 123 | Automator | nameOfPropertyBeingAutomated = midGain | automationCurves → №127 AutomationCurve |
> | 124 | Automator | nameOfPropertyBeingAutomated = highGain | automationCurves → №128 AutomationCurve |
> | 125 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №129 AutomationCurve |
> | 126 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №130 AutomationPoint, №131 AutomationPoint |
> | 127 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №132 AutomationPoint, №133 AutomationPoint |
> | 128 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №134 AutomationPoint, №135 AutomationPoint |
> | 129 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №136 AutomationPoint, №137 AutomationPoint |
> | 130 | AutomationPoint | position = 1 · value = 2.55999994 | — |
> | 131 | AutomationPoint | position = -1 · value = -3.48000002 | — |
> | 132 | AutomationPoint | position = -1 · value = 0.519997001 | — |
> | 133 | AutomationPoint | position = 1 · value = -0.599997997 | — |
> | 134 | AutomationPoint | position = -1 · value = 2.03999996 | — |
> | 135 | AutomationPoint | position = 1 · value = -1.60000002 | — |
> | 136 | AutomationPoint | position = -1 · value = 0 | — |
> | 137 | AutomationPoint | position = 1 · value = 0.360000014 | — |

## Ride-on Mower

Путь `event:/Vehicles/Ride-on Mower` · GUID `{7aa5e8f1-8ec2-42c6-b465-1241a603a055}`

| Связь | Значение |
|---|---|
| Банк | Vehicles |
| Основной выход | Vehicles → SFX → Master Bus |
| Дорожки | Exhaust_Onload, Exhaust_Offload |
| Прямые ссылки на пресеты параметров | GameParameter, GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Vehicles/Basic Engine/veh_lawnmower_0879_on_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_0945_off_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_1121_on_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_1406_off_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_1604_on_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_1648_off_exh.ogg`, `Vehicles/Basic Engine/veh_lawnmower_idle_exh.ogg`.

Состав документа по классам объектов: AutomationCurve × 4, AutomationPoint × 28, AutomationTrack × 3, Automator × 3, AutopitchModulator × 7, DistortionEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FadeCurve × 10, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, ParameterProxy × 2, ProxyEffect × 2, SingleSound × 7, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (91)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Ride-on Mower · outputFormat = 2 | folder → Vehicles · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / autopitch-modulator, MasterTagFolder / fade, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / send, MasterTagFolder / single-instrument, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · parameters → №10 ParameterProxy, №11 ParameterProxy · banks → Vehicles |
> | 2 | EventMixer | — | masterBus → №12 EventMixerMaster |
> | 3 | MasterTrack | — | automationTracks → №13 AutomationTrack · mixerGroup → №12 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · output → Vehicles |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №16 AutomationTrack · modules → №17 SingleSound, №18 SingleSound, №19 SingleSound · mixerGroup → №20 Exhaust_Onload |
> | 8 | GroupTrack | — | automationTracks → №21 AutomationTrack · modules → №22 SingleSound, №23 SingleSound, №24 SingleSound, №25 SingleSound · mixerGroup → №26 Exhaust_Offload |
> | 9 | Timeline | isProxyEnabled = false | — |
> | 10 | ParameterProxy | — | modules → №22 SingleSound, №23 SingleSound, №18 SingleSound, №17 SingleSound, №19 SingleSound, №24 SingleSound, №25 SingleSound · preset → RPM / GameParameter |
> | 11 | ParameterProxy | — | preset → Load / GameParameter |
> | 12 | EventMixerMaster | — | effectChain → №27 MixerBusEffectChain · panner → №28 MixerBusPanner · mixer → №2 EventMixer |
> | 13 | AutomationTrack | — | automator → №82 Automator |
> | 14 | MixerBusEffectChain | — | effects → №29 MixerBusFader |
> | 15 | MixerBusPanner | — | — |
> | 16 | AutomationTrack | — | automator → №37 Automator |
> | 17 | SingleSound | isCutoff = true · start = 250 · length = 650.00006103515625 · voiceStealing = 3 · looping = true | modulators → №30 AutopitchModulator · fadeOutCurve → №31 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_0879_on_exh.ogg |
> | 18 | SingleSound | isCutoff = true · start = 1050 · length = 950 · voiceStealing = 3 · looping = true | modulators → №32 AutopitchModulator · fadeInCurve → №33 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_1604_on_exh.ogg |
> | 19 | SingleSound | isCutoff = true · start = 800 · length = 800.0001220703125 · voiceStealing = 3 · looping = true | modulators → №34 AutopitchModulator · fadeInCurve → №35 FadeCurve · fadeOutCurve → №36 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_1121_on_exh.ogg |
> | 20 | EventMixerGroup | name = Exhaust_Onload | automators → №37 Automator · effectChain → №38 MixerBusEffectChain · panner → №39 MixerBusPanner · output → №12 EventMixerMaster |
> | 21 | AutomationTrack | — | automator → №50 Automator |
> | 22 | SingleSound | isCutoff = true · start = 400 · length = 900.0001220703125 · voiceStealing = 3 · looping = true | modulators → №40 AutopitchModulator · fadeInCurve → №41 FadeCurve · fadeOutCurve → №42 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_0945_off_exh.ogg |
> | 23 | SingleSound | isCutoff = true · length = 550.00006103515625 · voiceStealing = 3 · looping = true | modulators → №43 AutopitchModulator · fadeOutCurve → №44 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_idle_exh.ogg |
> | 24 | SingleSound | isCutoff = true · start = 800 · length = 850.0001220703125 · voiceStealing = 3 · looping = true | modulators → №45 AutopitchModulator · fadeInCurve → №46 FadeCurve · fadeOutCurve → №47 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_1406_off_exh.ogg |
> | 25 | SingleSound | isCutoff = true · start = 1350 · length = 650 · voiceStealing = 3 · looping = true | modulators → №48 AutopitchModulator · fadeInCurve → №49 FadeCurve · audioFile → Vehicles/Basic Engine/veh_lawnmower_1648_off_exh.ogg |
> | 26 | EventMixerGroup | name = Exhaust_Offload | automators → №50 Automator · effectChain → №51 MixerBusEffectChain · panner → №52 MixerBusPanner · output → №12 EventMixerMaster |
> | 27 | MixerBusEffectChain | — | effects → №53 DistortionEffect, №54 MixerBusFader, №55 ProxyEffect, №56 ProxyEffect |
> | 28 | MixerBusPanner | — | — |
> | 29 | MixerBusFader | — | — |
> | 30 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 879 | — |
> | 31 | FadeCurve | — | startPoint → №57 AutomationPoint · endPoint → №58 AutomationPoint · relatedModule → №19 SingleSound |
> | 32 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1604 | — |
> | 33 | FadeCurve | — | startPoint → №59 AutomationPoint · endPoint → №60 AutomationPoint · relatedModule → №19 SingleSound |
> | 34 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1121 | — |
> | 35 | FadeCurve | — | startPoint → №61 AutomationPoint · endPoint → №62 AutomationPoint · relatedModule → №17 SingleSound |
> | 36 | FadeCurve | — | startPoint → №63 AutomationPoint · endPoint → №64 AutomationPoint · relatedModule → №18 SingleSound |
> | 37 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №65 AutomationCurve, №66 AutomationCurve |
> | 38 | MixerBusEffectChain | — | effects → №67 MixerBusFader |
> | 39 | MixerBusPanner | — | — |
> | 40 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 945 | — |
> | 41 | FadeCurve | — | startPoint → №68 AutomationPoint · endPoint → №69 AutomationPoint · relatedModule → №23 SingleSound |
> | 42 | FadeCurve | — | startPoint → №70 AutomationPoint · endPoint → №71 AutomationPoint · relatedModule → №24 SingleSound |
> | 43 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 400 | — |
> | 44 | FadeCurve | — | startPoint → №72 AutomationPoint · endPoint → №73 AutomationPoint · relatedModule → №22 SingleSound |
> | 45 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1406 | — |
> | 46 | FadeCurve | — | startPoint → №74 AutomationPoint · endPoint → №75 AutomationPoint · relatedModule → №22 SingleSound |
> | 47 | FadeCurve | — | startPoint → №76 AutomationPoint · endPoint → №77 AutomationPoint · relatedModule → №25 SingleSound |
> | 48 | AutopitchModulator | nameOfPropertyBeingModulated = pitch · root = 1641 | — |
> | 49 | FadeCurve | — | startPoint → №78 AutomationPoint · endPoint → №79 AutomationPoint · relatedModule → №24 SingleSound |
> | 50 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №80 AutomationCurve |
> | 51 | MixerBusEffectChain | — | effects → №81 MixerBusFader |
> | 52 | MixerBusPanner | — | — |
> | 53 | DistortionEffect | level = 0.395000011 | automators → №82 Automator |
> | 54 | MixerBusFader | — | — |
> | 55 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 56 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 57 | AutomationPoint | position = 800 · value = 1 · curveShape = 0.254718989 | — |
> | 58 | AutomationPoint | position = 900 · value = 0 | — |
> | 59 | AutomationPoint | position = 1050 · value = 0 · curveShape = -0.254718989 | — |
> | 60 | AutomationPoint | position = 1600 · value = 1 | — |
> | 61 | AutomationPoint | position = 800 · value = 0 · curveShape = -0.254718989 | — |
> | 62 | AutomationPoint | position = 900 · value = 1 | — |
> | 63 | AutomationPoint | position = 1050 · value = 1 · curveShape = 0.254718989 | — |
> | 64 | AutomationPoint | position = 1600 · value = 0 | — |
> | 65 | AutomationCurve | — | parameter → RPM / GameParameter · automationPoints → №83 AutomationPoint, №84 AutomationPoint |
> | 66 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №85 AutomationPoint, №86 AutomationPoint |
> | 67 | MixerBusFader | — | — |
> | 68 | AutomationPoint | position = 400 · value = 0 · curveShape = -0.254718989 | — |
> | 69 | AutomationPoint | position = 550 · value = 1 | — |
> | 70 | AutomationPoint | position = 800 · value = 1 · curveShape = 0.254718989 | — |
> | 71 | AutomationPoint | position = 1300 · value = 0 | — |
> | 72 | AutomationPoint | position = 400 · value = 1 · curveShape = 0.254718989 | — |
> | 73 | AutomationPoint | position = 550 · value = 0 | — |
> | 74 | AutomationPoint | position = 800 · value = 0 · curveShape = -0.254718989 | — |
> | 75 | AutomationPoint | position = 1300 · value = 1 | — |
> | 76 | AutomationPoint | position = 1350 · value = 1 · curveShape = 0.254718989 | — |
> | 77 | AutomationPoint | position = 1650 · value = 0 | — |
> | 78 | AutomationPoint | position = 1350 · value = 0 · curveShape = -0.254718989 | — |
> | 79 | AutomationPoint | position = 1650 · value = 1 | — |
> | 80 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №87 AutomationPoint, №88 AutomationPoint |
> | 81 | MixerBusFader | — | — |
> | 82 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №89 AutomationCurve |
> | 83 | AutomationPoint | position = 250 · value = -80 · curveShape = -0.131187007 | — |
> | 84 | AutomationPoint | position = 400 · value = -0.240002006 | — |
> | 85 | AutomationPoint | position = 1 · value = 0 | — |
> | 86 | AutomationPoint | position = -1 · value = -29.9713993 · curveShape = -0.81002897 | — |
> | 87 | AutomationPoint | position = -1 · value = 0 · curveShape = 0.323011011 | — |
> | 88 | AutomationPoint | position = 1 · value = -30 | — |
> | 89 | AutomationCurve | — | parameter → Load / GameParameter · automationPoints → №90 AutomationPoint, №91 AutomationPoint |
> | 90 | AutomationPoint | position = -1 · value = 0 · curveShape = 0.398808002 | — |
> | 91 | AutomationPoint | position = 1 · value = 0.200000003 | — |
