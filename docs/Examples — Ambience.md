# Examples — Ambience

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## City

Путь `event:/Ambience/City` · GUID `{bb98917e-d65b-41f0-a0ca-c50756da3f0e}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Ambience → SFX → Master Bus |
| Дорожки | Traffic Pad, Traffic Pass-By, Traffic Horns, Trains, Walla, Chatter |
| Прямые ссылки на пресеты параметров | GameParameter, GameParameter, GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Ambience/City/ambience_city_traffic_horn_1.ogg`, `Ambience/City/ambience_city_traffic_horn_2.ogg`, `Ambience/City/ambience_city_traffic_horn_3.ogg`, `Ambience/City/ambience_city_traffic_horn_4.ogg`, `Ambience/City/ambience_city_traffic_horn_5.ogg`, `Ambience/City/ambience_city_traffic_pad.ogg`, `Ambience/City/ambience_city_traffic_passing_1.ogg`, `Ambience/City/ambience_city_traffic_passing_2.ogg`, `Ambience/City/ambience_city_traffic_passing_3.ogg`, `Ambience/City/ambience_city_traffic_passing_4.ogg`, `Ambience/City/ambience_city_traffic_passing_5.ogg`, `Ambience/City/ambience_city_traffic_passing_6.ogg`, `Ambience/City/ambience_city_traffic_passing_7.ogg`, `Ambience/City/ambience_city_traffic_siren.ogg`, `Ambience/City/ambience_city_traffic_train_1.ogg`, `Ambience/City/ambience_city_traffic_train_2.ogg`, `Ambience/City/ambience_city_walla_chatter_1.ogg`, `Ambience/City/ambience_city_walla_chatter_10.ogg`, `Ambience/City/ambience_city_walla_chatter_11.ogg`, `Ambience/City/ambience_city_walla_chatter_12.ogg`, `Ambience/City/ambience_city_walla_chatter_13.ogg`, `Ambience/City/ambience_city_walla_chatter_14.ogg`, `Ambience/City/ambience_city_walla_chatter_15.ogg`, `Ambience/City/ambience_city_walla_chatter_16.ogg`, `Ambience/City/ambience_city_walla_chatter_17.ogg`, `Ambience/City/ambience_city_walla_chatter_2.ogg`, `Ambience/City/ambience_city_walla_chatter_3.ogg`, `Ambience/City/ambience_city_walla_chatter_4.ogg`, `Ambience/City/ambience_city_walla_chatter_5.ogg`, `Ambience/City/ambience_city_walla_chatter_6.ogg`, `Ambience/City/ambience_city_walla_chatter_7.ogg`, `Ambience/City/ambience_city_walla_chatter_8.ogg`, `Ambience/City/ambience_city_walla_chatter_9.ogg`, `Ambience/City/ambience_city_walla_pad.ogg`.

Состав документа по классам объектов: ADSRModulator × 4, AutomationCurve × 7, AutomationPoint × 17, AutomationTrack × 7, Automator × 7, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 6, EventMixerMaster × 1, GroupTrack × 6, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 8, MixerBusFader × 8, MixerBusPanner × 8, MixerInput × 1, MultiSound × 4, MultibandEqEffect × 1, ParameterProxy × 3, PlayPercentage × 1, SingleSound × 34, SoundScatterer × 4, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (133)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = City · outputFormat = 5 | folder → Ambience · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / built-in-parameter, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / scatterer-instrument, MasterTagFolder / seek-speed, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack, №9 GroupTrack, №10 GroupTrack, №11 GroupTrack, №12 GroupTrack · timeline → №13 Timeline · parameters → №14 ParameterProxy, №15 ParameterProxy, №16 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №17 EventMixerMaster |
> | 3 | MasterTrack | — | automationTracks → №18 AutomationTrack · mixerGroup → №17 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №19 MixerBusEffectChain · panner → №20 MixerBusPanner · output → Ambience |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №21 AutomationTrack · modules → №22 SingleSound · mixerGroup → №23 Traffic Pad |
> | 8 | GroupTrack | — | automationTracks → №24 AutomationTrack, №25 AutomationTrack · modules → №26 SoundScatterer · mixerGroup → №27 Traffic Pass-By |
> | 9 | GroupTrack | — | automationTracks → №28 AutomationTrack · modules → №29 SoundScatterer · mixerGroup → №30 Traffic Horns |
> | 10 | GroupTrack | — | modules → №31 SoundScatterer · mixerGroup → №32 Trains |
> | 11 | GroupTrack | — | automationTracks → №33 AutomationTrack · modules → №34 SingleSound · mixerGroup → №35 Walla |
> | 12 | GroupTrack | — | automationTracks → №36 AutomationTrack · modules → №37 SoundScatterer · mixerGroup → №38 Chatter |
> | 13 | Timeline | isProxyEnabled = false | — |
> | 14 | ParameterProxy | — | modules → №26 SoundScatterer, №22 SingleSound, №31 SoundScatterer, №29 SoundScatterer · preset → Traffic / GameParameter |
> | 15 | ParameterProxy | — | modules → №34 SingleSound, №37 SoundScatterer · preset → Walla / GameParameter |
> | 16 | ParameterProxy | — | preset → Event Orientation / GameParameter |
> | 17 | EventMixerMaster | — | modulators → №39 ADSRModulator · effectChain → №40 MixerBusEffectChain · panner → №41 MixerBusPanner · mixer → №2 EventMixer |
> | 18 | AutomationTrack | — | automator → №115 Automator |
> | 19 | MixerBusEffectChain | — | effects → №42 MixerBusFader |
> | 20 | MixerBusPanner | — | — |
> | 21 | AutomationTrack | — | automator → №43 Automator |
> | 22 | SingleSound | looping = true | audioFile → Ambience/City/ambience_city_traffic_pad.ogg |
> | 23 | EventMixerGroup | name = Traffic Pad | automators → №43 Automator · effectChain → №44 MixerBusEffectChain · panner → №45 MixerBusPanner · output → №17 EventMixerMaster |
> | 24 | AutomationTrack | — | automator → №46 Automator |
> | 25 | AutomationTrack | — | automator → №49 Automator |
> | 26 | SoundScatterer | start = 0.20000000000000001 · length = 0.80000000000000004 · soundStealing = 3 · minimumTimeBetweenSounds = 360 · maximumTimeBetweenSounds = 2500 · maximumScatterDistance = 10 · pitchRandomization = 2 | automators → №46 Automator · modulators → №47 ADSRModulator · sound → №48 MultiSound |
> | 27 | EventMixerGroup | name = Traffic Pass-By | automators → №49 Automator · effectChain → №50 MixerBusEffectChain · panner → №51 MixerBusPanner · output → №17 EventMixerMaster |
> | 28 | AutomationTrack | — | automator → №54 Automator |
> | 29 | SoundScatterer | start = 0.5 · length = 0.5 · polyphony = 32 · soundStealing = 3 · minimumTimeBetweenSounds = 255 · maximumTimeBetweenSounds = 9500 · spawnRate = 60 · maximumScatterDistance = 5 · pitchRandomization = 0.699999928 | modulators → №52 ADSRModulator · sound → №53 MultiSound |
> | 30 | EventMixerGroup | name = Traffic Horns | automators → №54 Automator · effectChain → №55 MixerBusEffectChain · panner → №56 MixerBusPanner · output → №17 EventMixerMaster |
> | 31 | SoundScatterer | polyphony = 1 · soundStealing = 3 · minimumTimeBetweenSounds = 23000 · maximumTimeBetweenSounds = 85000 · minimumScatterDistance = 0 · maximumScatterDistance = 0 · volumeRandomization = -3.5 | sound → №57 MultiSound |
> | 32 | EventMixerGroup | name = Trains | effectChain → №58 MixerBusEffectChain · panner → №59 MixerBusPanner · output → №17 EventMixerMaster |
> | 33 | AutomationTrack | — | automator → №60 Automator |
> | 34 | SingleSound | looping = true | audioFile → Ambience/City/ambience_city_walla_pad.ogg |
> | 35 | EventMixerGroup | name = Walla | automators → №60 Automator · effectChain → №61 MixerBusEffectChain · panner → №62 MixerBusPanner · output → №17 EventMixerMaster |
> | 36 | AutomationTrack | — | automator → №65 Automator |
> | 37 | SoundScatterer | start = 0.50000000000000022 · length = 0.49999999999999978 · polyphony = 5 · soundStealing = 3 · minimumTimeBetweenSounds = 50 · maximumTimeBetweenSounds = 100 · minimumScatterDistance = 1.5 · maximumScatterDistance = 5 · volumeRandomization = -1 · pitchRandomization = 0.75 | modulators → №63 ADSRModulator · sound → №64 MultiSound |
> | 38 | EventMixerGroup | name = Chatter | automators → №65 Automator · effectChain → №66 MixerBusEffectChain · panner → №67 MixerBusPanner · output → №17 EventMixerMaster |
> | 39 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · finalValue = -80 | — |
> | 40 | MixerBusEffectChain | — | effects → №68 MultibandEqEffect, №69 MixerBusFader |
> | 41 | MixerBusPanner | — | — |
> | 42 | MixerBusFader | — | — |
> | 43 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №70 AutomationCurve |
> | 44 | MixerBusEffectChain | — | effects → №71 MixerBusFader |
> | 45 | MixerBusPanner | — | — |
> | 46 | Automator | nameOfPropertyBeingAutomated = spawnRate | automationCurves → №72 AutomationCurve |
> | 47 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 0 | — |
> | 48 | MultiSound | — | sounds → №73 SingleSound, №74 SingleSound, №75 SingleSound, №76 SingleSound, №77 SingleSound, №78 SingleSound, №79 SingleSound |
> | 49 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №80 AutomationCurve |
> | 50 | MixerBusEffectChain | — | effects → №81 MixerBusFader |
> | 51 | MixerBusPanner | — | — |
> | 52 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 0 | — |
> | 53 | MultiSound | — | sounds → №82 SingleSound, №83 SingleSound, №84 SingleSound, №85 SingleSound, №86 SingleSound, №87 SingleSound · playPercentages → №88 PlayPercentage |
> | 54 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №89 AutomationCurve |
> | 55 | MixerBusEffectChain | — | effects → №90 MixerBusFader |
> | 56 | MixerBusPanner | — | — |
> | 57 | MultiSound | — | sounds → №91 SingleSound, №92 SingleSound |
> | 58 | MixerBusEffectChain | — | effects → №93 MixerBusFader |
> | 59 | MixerBusPanner | — | — |
> | 60 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №94 AutomationCurve |
> | 61 | MixerBusEffectChain | — | effects → №95 MixerBusFader |
> | 62 | MixerBusPanner | — | — |
> | 63 | ADSRModulator | nameOfPropertyBeingModulated = volume · attackTime = 0 | — |
> | 64 | MultiSound | — | sounds → №96 SingleSound, №97 SingleSound, №98 SingleSound, №99 SingleSound, №100 SingleSound, №101 SingleSound, №102 SingleSound, №103 SingleSound, №104 SingleSound, №105 SingleSound, №106 SingleSound, №107 SingleSound, №108 SingleSound, №109 SingleSound, №110 SingleSound, №111 SingleSound, №112 SingleSound |
> | 65 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №113 AutomationCurve |
> | 66 | MixerBusEffectChain | — | effects → №114 MixerBusFader |
> | 67 | MixerBusPanner | — | — |
> | 68 | MultibandEqEffect | frequencyA = 4200 | automators → №115 Automator |
> | 69 | MixerBusFader | — | — |
> | 70 | AutomationCurve | — | parameter → Traffic / GameParameter · automationPoints → №116 AutomationPoint, №117 AutomationPoint |
> | 71 | MixerBusFader | — | — |
> | 72 | AutomationCurve | — | parameter → Traffic / GameParameter · automationPoints → №118 AutomationPoint, №119 AutomationPoint |
> | 73 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_1.ogg |
> | 74 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_2.ogg |
> | 75 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_3.ogg |
> | 76 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_4.ogg |
> | 77 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_5.ogg |
> | 78 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_6.ogg |
> | 79 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_passing_7.ogg |
> | 80 | AutomationCurve | — | parameter → Traffic / GameParameter · automationPoints → №120 AutomationPoint, №121 AutomationPoint |
> | 81 | MixerBusFader | — | — |
> | 82 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_siren.ogg |
> | 83 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_horn_1.ogg |
> | 84 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_horn_2.ogg |
> | 85 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_horn_3.ogg |
> | 86 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_horn_4.ogg |
> | 87 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_horn_5.ogg |
> | 88 | PlayPercentage | percentage = 5 | sound → №82 SingleSound |
> | 89 | AutomationCurve | — | parameter → Traffic / GameParameter · automationPoints → №122 AutomationPoint, №123 AutomationPoint |
> | 90 | MixerBusFader | — | — |
> | 91 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_train_2.ogg |
> | 92 | SingleSound | — | audioFile → Ambience/City/ambience_city_traffic_train_1.ogg |
> | 93 | MixerBusFader | — | — |
> | 94 | AutomationCurve | — | parameter → Walla / GameParameter · automationPoints → №124 AutomationPoint, №125 AutomationPoint |
> | 95 | MixerBusFader | — | — |
> | 96 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_1.ogg |
> | 97 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_2.ogg |
> | 98 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_3.ogg |
> | 99 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_4.ogg |
> | 100 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_5.ogg |
> | 101 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_6.ogg |
> | 102 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_7.ogg |
> | 103 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_8.ogg |
> | 104 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_9.ogg |
> | 105 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_10.ogg |
> | 106 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_11.ogg |
> | 107 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_12.ogg |
> | 108 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_13.ogg |
> | 109 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_14.ogg |
> | 110 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_15.ogg |
> | 111 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_16.ogg |
> | 112 | SingleSound | — | audioFile → Ambience/City/ambience_city_walla_chatter_17.ogg |
> | 113 | AutomationCurve | — | parameter → Walla / GameParameter · automationPoints → №126 AutomationPoint, №127 AutomationPoint |
> | 114 | MixerBusFader | — | — |
> | 115 | Automator | nameOfPropertyBeingAutomated = frequencyA | automationCurves → №128 AutomationCurve |
> | 116 | AutomationPoint | position = 1 · value = 0 | — |
> | 117 | AutomationPoint | position = 0 · value = -30 · curveShape = 0.5 · isSCurve = true | — |
> | 118 | AutomationPoint | position = 0.20000000000000001 · value = 100 | — |
> | 119 | AutomationPoint | position = 1 · value = 200 | — |
> | 120 | AutomationPoint | position = 0.20000000000000001 · value = -80 · curveShape = -1 | — |
> | 121 | AutomationPoint | position = 1 · value = 0 | — |
> | 122 | AutomationPoint | position = 0.5 · value = -80 · curveShape = -1 | — |
> | 123 | AutomationPoint | position = 1 · value = 0 | — |
> | 124 | AutomationPoint | position = 0.5 · value = 0 | — |
> | 125 | AutomationPoint | position = 0 · value = -80 · curveShape = 0.5 · isSCurve = true | — |
> | 126 | AutomationPoint | position = 1 · value = 0 | — |
> | 127 | AutomationPoint | position = 0.45000000000000001 · value = -80 · curveShape = -1 | — |
> | 128 | AutomationCurve | — | parameter → Event Orientation / GameParameter · automationPoints → №129 AutomationPoint, №130 AutomationPoint, №131 AutomationPoint, №132 AutomationPoint, №133 AutomationPoint |
> | 129 | AutomationPoint | position = -90 · value = 9500.00293 · curveShape = 0.5 · isSCurve = true | — |
> | 130 | AutomationPoint | position = 0 · value = 22000 · curveShape = 0.5 · isSCurve = true | — |
> | 131 | AutomationPoint | position = -180 · value = 22000 · curveShape = 0.5 · isSCurve = true | — |
> | 132 | AutomationPoint | position = 180 · value = 22000 | — |
> | 133 | AutomationPoint | position = 90 · value = 9499.99805 · curveShape = 0.5 · isSCurve = true | — |

## Country

Путь `event:/Ambience/Country` · GUID `{249ac74e-6ea4-4648-81da-206c4e22b801}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Ambience → SFX → Master Bus |
| Дорожки | Ambience |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Ambience/amb_evening_loop.ogg`, `Ambience/amb_morning_loop.ogg`, `Ambience/amb_night_loop.ogg`, `Ambience/amb_noon_loop.ogg`.

Состав документа по классам объектов: ADSRModulator × 4, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, ParameterProxy × 1, SingleSound × 4, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (28)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Country · outputFormat = 5 | folder → Ambience · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / loop-instrument, MasterTagFolder / labeled-parameter, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / seek-speed · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · parameters → №9 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Ambience |
> | 5 | EventAutomatableProperties | isPersistent = true · priority = 1 | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | streaming = true | modules → №13 SingleSound, №14 SingleSound, №15 SingleSound, №16 SingleSound · mixerGroup → №17 Ambience |
> | 8 | Timeline | isProxyEnabled = false | — |
> | 9 | ParameterProxy | — | modules → №13 SingleSound, №14 SingleSound, №16 SingleSound, №15 SingleSound · preset → Hour / GameParameter |
> | 10 | EventMixerMaster | — | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | isAsync = true · start = 3 · voiceStealing = 3 · looping = true | modulators → №21 ADSRModulator · audioFile → Ambience/amb_evening_loop.ogg |
> | 14 | SingleSound | isAsync = true · start = 1 · voiceStealing = 3 · looping = true | modulators → №22 ADSRModulator · audioFile → Ambience/amb_morning_loop.ogg |
> | 15 | SingleSound | isAsync = true · start = 2 · voiceStealing = 3 · looping = true | modulators → №23 ADSRModulator · audioFile → Ambience/amb_noon_loop.ogg |
> | 16 | SingleSound | isAsync = true · voiceStealing = 3 · looping = true | modulators → №24 ADSRModulator · audioFile → Ambience/amb_night_loop.ogg |
> | 17 | EventMixerGroup | name = Ambience | effectChain → №25 MixerBusEffectChain · panner → №26 MixerBusPanner · output → №10 EventMixerMaster |
> | 18 | MixerBusEffectChain | — | effects → №27 MixerBusFader |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 1750 · releaseTime = 5000 · releaseShape = 0.197350994 · finalValue = -80 | — |
> | 22 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 1750 · releaseTime = 5000 · releaseShape = 0.215306997 · finalValue = -80 | — |
> | 23 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 1750 · releaseTime = 5000 · releaseShape = 0.197350994 · finalValue = -80 | — |
> | 24 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 1750 · releaseTime = 5000 · releaseShape = 0.179758996 · finalValue = -80 | — |
> | 25 | MixerBusEffectChain | — | effects → №28 MixerBusFader |
> | 26 | MixerBusPanner | — | — |
> | 27 | MixerBusFader | — | — |
> | 28 | MixerBusFader | — | — |

## Forest

Путь `event:/Ambience/Forest` · GUID `{477410e5-4a6d-462e-bd1e-4d558ce488ec}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Ambience → SFX → Master Bus |
| Дорожки | Rain Small, Rain Medium, Rain Large, Rain Drops, Wind Weak, Wind Strong, Weather Submix, Thunder, Birds |
| Прямые ссылки на пресеты параметров | GameParameter, GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Ambience/Forest/amb_forest_rain_drop_1.ogg`, `Ambience/Forest/amb_forest_rain_drop_2.ogg`, `Ambience/Forest/amb_forest_rain_drop_3.ogg`, `Ambience/Forest/amb_forest_rain_drop_4.ogg`, `Ambience/Forest/amb_forest_rain_drop_5.ogg`, `Ambience/Forest/amb_forest_rain_drop_6.ogg`, `Ambience/Forest/amb_forest_rain_drop_7.ogg`, `Ambience/Forest/amb_forest_rain_drop_8.ogg`, `Ambience/Forest/amb_forest_rain_drop_9.ogg`, `Ambience/Forest/amb_forest_rain_outside_big.ogg`, `Ambience/Forest/amb_forest_rain_outside_medium.ogg`, `Ambience/Forest/amb_forest_rain_outside_small.ogg`, `Ambience/Forest/amb_forest_thunderstorm_01.ogg`, `Ambience/Forest/amb_forest_thunderstorm_02.ogg`, `Ambience/Forest/amb_forest_thunderstorm_03.ogg`, `Ambience/Forest/amb_forest_wind.ogg`, `Ambience/Forest/amb_forest_wind_strong.ogg`, `Ambience/birds/amb_bird_call_01.ogg`, `Ambience/birds/amb_bird_call_02.ogg`, `Ambience/birds/amb_bird_call_03.ogg`, `Ambience/birds/amb_bird_call_04.ogg`, `Ambience/birds/amb_bird_call_05.ogg`.

Состав документа по классам объектов: ADSRModulator × 1, AutomationCurve × 9, AutomationPoint × 25, AutomationTrack × 9, Automator × 9, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 9, EventMixerMaster × 1, GroupTrack × 9, LFOModulator × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 11, MixerBusFader × 11, MixerBusPanner × 11, MixerInput × 1, MultiSound × 3, MultibandEqEffect × 2, ParameterCondition × 1, ParameterProxy × 2, Sidechain × 1, SidechainModulator × 1, SingleSound × 22, SoundScatterer × 3, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (148)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Forest · outputFormat = 5 | folder → Ambience · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / parameter-condition, MasterTagFolder / random-modulator, MasterTagFolder / scatterer-instrument, MasterTagFolder / seek-speed, MasterTagFolder / sidechain-effect, MasterTagFolder / sidechain-modulator, MasterTagFolder / single-instrument, MasterTagFolder / track-colors, MasterTagFolder / track-routing · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack, №9 GroupTrack, №10 GroupTrack, №11 GroupTrack, №12 GroupTrack, №13 GroupTrack, №14 GroupTrack, №15 GroupTrack · timeline → №16 Timeline · parameters → №17 ParameterProxy, №18 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №19 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №19 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → Ambience |
> | 5 | EventAutomatableProperties | isPersistent = true · priority = 3 | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №22 AutomationTrack · modules → №23 SingleSound · mixerGroup → №24 Rain Small |
> | 8 | GroupTrack | — | automationTracks → №25 AutomationTrack · modules → №26 SingleSound · mixerGroup → №27 Rain Medium |
> | 9 | GroupTrack | — | automationTracks → №28 AutomationTrack · modules → №29 SingleSound · mixerGroup → №30 Rain Large |
> | 10 | GroupTrack | — | automationTracks → №31 AutomationTrack · modules → №32 SoundScatterer · mixerGroup → №33 Rain Drops |
> | 11 | GroupTrack | — | automationTracks → №34 AutomationTrack, №35 AutomationTrack · modules → №36 SingleSound · mixerGroup → №37 Wind Weak |
> | 12 | GroupTrack | — | automationTracks → №38 AutomationTrack · modules → №39 SingleSound · mixerGroup → №40 Wind Strong |
> | 13 | GroupTrack | — | automationTracks → №41 AutomationTrack · mixerGroup → №42 Weather Submix |
> | 14 | GroupTrack | — | automationTracks → №43 AutomationTrack · modules → №44 SoundScatterer · mixerGroup → №45 Thunder |
> | 15 | GroupTrack | — | modules → №46 SoundScatterer · mixerGroup → №47 Birds |
> | 16 | Timeline | isProxyEnabled = false | — |
> | 17 | ParameterProxy | — | modules → №29 SingleSound, №44 SoundScatterer, №23 SingleSound, №46 SoundScatterer, №26 SingleSound, №32 SoundScatterer · preset → Rain / GameParameter |
> | 18 | ParameterProxy | — | modules → №39 SingleSound, №36 SingleSound · preset → Wind / GameParameter |
> | 19 | EventMixerMaster | — | modulators → №48 ADSRModulator · effectChain → №49 MixerBusEffectChain · panner → №50 MixerBusPanner · mixer → №2 EventMixer |
> | 20 | MixerBusEffectChain | — | effects → №51 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | AutomationTrack | — | automator → №52 Automator |
> | 23 | SingleSound | isCutoff = true · start = 0.01 · length = 0.98999999999999999 · looping = true | audioFile → Ambience/Forest/amb_forest_rain_outside_small.ogg |
> | 24 | EventMixerGroup | color = Blue · name = Rain Small | automators → №52 Automator · effectChain → №53 MixerBusEffectChain · panner → №54 MixerBusPanner · output → №42 Weather Submix |
> | 25 | AutomationTrack | — | automator → №55 Automator |
> | 26 | SingleSound | isCutoff = true · start = 0.29999999999999999 · length = 0.69999999999999996 · looping = true | audioFile → Ambience/Forest/amb_forest_rain_outside_medium.ogg |
> | 27 | EventMixerGroup | color = Blue · name = Rain Medium | automators → №55 Automator · effectChain → №56 MixerBusEffectChain · panner → №57 MixerBusPanner · output → №42 Weather Submix |
> | 28 | AutomationTrack | — | automator → №58 Automator |
> | 29 | SingleSound | isCutoff = true · start = 0.57999999999999996 · length = 0.42000000000000004 · looping = true | audioFile → Ambience/Forest/amb_forest_rain_outside_big.ogg |
> | 30 | EventMixerGroup | color = Blue · name = Rain Large | automators → №58 Automator · effectChain → №59 MixerBusEffectChain · panner → №60 MixerBusPanner · output → №42 Weather Submix |
> | 31 | AutomationTrack | — | automator → №61 Automator |
> | 32 | SoundScatterer | start = 0.20000000000000001 · length = 0.80000000000000004 · polyphony = 32 · soundStealing = 3 · minimumTimeBetweenSounds = 80 · maximumTimeBetweenSounds = 240 · minimumScatterDistance = 0 · maximumScatterDistance = 0 · volumeRandomization = -20 · pitchRandomization = 2.20000005 | automators → №61 Automator · sound → №62 MultiSound |
> | 33 | EventMixerGroup | color = Blue · name = Rain Drops | effectChain → №63 MixerBusEffectChain · panner → №64 MixerBusPanner · output → №19 EventMixerMaster |
> | 34 | AutomationTrack | — | automator → №137 Automator |
> | 35 | AutomationTrack | — | automator → №65 Automator |
> | 36 | SingleSound | isCutoff = true · start = 0.01 · length = 0.98999999999999999 · looping = true | audioFile → Ambience/Forest/amb_forest_wind.ogg |
> | 37 | EventMixerGroup | color = Green · name = Wind Weak | automators → №65 Automator · effectChain → №66 MixerBusEffectChain · panner → №67 MixerBusPanner · output → №42 Weather Submix |
> | 38 | AutomationTrack | — | automator → №68 Automator |
> | 39 | SingleSound | isCutoff = true · start = 0.45000000000000001 · length = 0.55000000000000004 · looping = true | audioFile → Ambience/Forest/amb_forest_wind_strong.ogg |
> | 40 | EventMixerGroup | color = Green · name = Wind Strong | automators → №68 Automator · effectChain → №69 MixerBusEffectChain · panner → №70 MixerBusPanner · output → №42 Weather Submix |
> | 41 | AutomationTrack | — | automator → №140 Automator |
> | 42 | EventMixerGroup | color = Red · name = Weather Submix | modulators → №71 SidechainModulator, №72 LFOModulator · effectChain → №73 MixerBusEffectChain · panner → №74 MixerBusPanner · output → №19 EventMixerMaster |
> | 43 | AutomationTrack | — | automator → №76 Automator |
> | 44 | SoundScatterer | start = 0.80000000000000004 · length = 0.19999999999999996 · polyphony = 1 · soundStealing = 3 · minimumTimeBetweenSounds = 10000 · maximumTimeBetweenSounds = 38000 · minimumScatterDistance = 0 · maximumScatterDistance = 0 · volumeRandomization = -3 · pitchRandomization = 3 | sound → №75 MultiSound |
> | 45 | EventMixerGroup | color = Yellow · name = Thunder | automators → №76 Automator · effectChain → №77 MixerBusEffectChain · panner → №78 MixerBusPanner · output → №19 EventMixerMaster |
> | 46 | SoundScatterer | length = 0.19900001585483551 · voiceStealing = 3 · soundStealing = 3 · maximumTimeBetweenSounds = 4000 · minimumScatterDistance = 0 · maximumScatterDistance = 0 · volumeRandomization = -40 · pitchRandomization = 1.20000005 | triggerConditions → №79 ParameterCondition · sound → №80 MultiSound |
> | 47 | EventMixerGroup | color = Magenta · name = Birds | effectChain → №81 MixerBusEffectChain · panner → №82 MixerBusPanner · output → №19 EventMixerMaster |
> | 48 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · releaseTime = 3000 · finalValue = -80 | — |
> | 49 | MixerBusEffectChain | — | effects → №83 MixerBusFader |
> | 50 | MixerBusPanner | — | — |
> | 51 | MixerBusFader | — | — |
> | 52 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №84 AutomationCurve |
> | 53 | MixerBusEffectChain | — | effects → №85 MixerBusFader |
> | 54 | MixerBusPanner | — | — |
> | 55 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №86 AutomationCurve |
> | 56 | MixerBusEffectChain | — | effects → №87 MixerBusFader |
> | 57 | MixerBusPanner | — | — |
> | 58 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №88 AutomationCurve |
> | 59 | MixerBusEffectChain | — | effects → №89 MixerBusFader |
> | 60 | MixerBusPanner | — | — |
> | 61 | Automator | nameOfPropertyBeingAutomated = spawnRate | automationCurves → №90 AutomationCurve |
> | 62 | MultiSound | — | sounds → №91 SingleSound, №92 SingleSound, №93 SingleSound, №94 SingleSound, №95 SingleSound, №96 SingleSound, №97 SingleSound, №98 SingleSound, №99 SingleSound |
> | 63 | MixerBusEffectChain | — | effects → №100 MixerBusFader |
> | 64 | MixerBusPanner | — | — |
> | 65 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №101 AutomationCurve |
> | 66 | MixerBusEffectChain | — | effects → №102 MixerBusFader, №103 MultibandEqEffect |
> | 67 | MixerBusPanner | — | — |
> | 68 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №104 AutomationCurve |
> | 69 | MixerBusEffectChain | — | effects → №105 MixerBusFader |
> | 70 | MixerBusPanner | — | — |
> | 71 | SidechainModulator | nameOfPropertyBeingModulated = volume · amount = 3 · attackTime = 250 · releaseTime = 540 · minimumThreshold = -64 · maximumThreshold = -16 | sidechains → №113 Sidechain |
> | 72 | LFOModulator | nameOfPropertyBeingModulated = volume · shape = 6 · depth = 3 · direction = -100 | — |
> | 73 | MixerBusEffectChain | — | effects → №106 MixerBusFader, №107 MultibandEqEffect |
> | 74 | MixerBusPanner | — | — |
> | 75 | MultiSound | — | sounds → №108 SingleSound, №109 SingleSound, №110 SingleSound |
> | 76 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №111 AutomationCurve |
> | 77 | MixerBusEffectChain | — | effects → №112 MixerBusFader, №113 Sidechain |
> | 78 | MixerBusPanner | — | — |
> | 79 | ParameterCondition | minimum = 0 · maximum = 0.20000000298023224 | parameter → Wind / GameParameter |
> | 80 | MultiSound | color = Blue · isAsync = true · length = 0 · voiceStealing = 3 | sounds → №114 SingleSound, №115 SingleSound, №116 SingleSound, №117 SingleSound, №118 SingleSound |
> | 81 | MixerBusEffectChain | — | effects → №119 MixerBusFader |
> | 82 | MixerBusPanner | — | — |
> | 83 | MixerBusFader | — | — |
> | 84 | AutomationCurve | — | parameter → Rain / GameParameter · automationPoints → №120 AutomationPoint, №121 AutomationPoint, №122 AutomationPoint, №123 AutomationPoint, №124 AutomationPoint |
> | 85 | MixerBusFader | — | — |
> | 86 | AutomationCurve | — | parameter → Rain / GameParameter · automationPoints → №125 AutomationPoint, №126 AutomationPoint, №127 AutomationPoint, №128 AutomationPoint, №129 AutomationPoint |
> | 87 | MixerBusFader | — | — |
> | 88 | AutomationCurve | — | parameter → Rain / GameParameter · automationPoints → №130 AutomationPoint, №131 AutomationPoint |
> | 89 | MixerBusFader | — | — |
> | 90 | AutomationCurve | — | parameter → Rain / GameParameter · automationPoints → №132 AutomationPoint, №133 AutomationPoint |
> | 91 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_1.ogg |
> | 92 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_2.ogg |
> | 93 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_3.ogg |
> | 94 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_4.ogg |
> | 95 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_5.ogg |
> | 96 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_6.ogg |
> | 97 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_7.ogg |
> | 98 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_8.ogg |
> | 99 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_rain_drop_9.ogg |
> | 100 | MixerBusFader | — | — |
> | 101 | AutomationCurve | — | parameter → Wind / GameParameter · automationPoints → №134 AutomationPoint, №135 AutomationPoint, №136 AutomationPoint |
> | 102 | MixerBusFader | — | — |
> | 103 | MultibandEqEffect | filterTypeA = 9 · frequencyA = 155.543579 · frequencyE = 7336.98682 · qualityA = 0.246517241 · qualityE = 0.581413805 | automators → №137 Automator |
> | 104 | AutomationCurve | — | parameter → Wind / GameParameter · automationPoints → №138 AutomationPoint, №139 AutomationPoint |
> | 105 | MixerBusFader | — | — |
> | 106 | MixerBusFader | — | — |
> | 107 | MultibandEqEffect | frequencyA = 22000 · qualityA = 0.25999999 | automators → №140 Automator |
> | 108 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_thunderstorm_01.ogg |
> | 109 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_thunderstorm_02.ogg |
> | 110 | SingleSound | — | audioFile → Ambience/Forest/amb_forest_thunderstorm_03.ogg |
> | 111 | AutomationCurve | — | parameter → Rain / GameParameter · automationPoints → №141 AutomationPoint, №142 AutomationPoint |
> | 112 | MixerBusFader | — | — |
> | 113 | Sidechain | — | — |
> | 114 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Ambience/birds/amb_bird_call_01.ogg |
> | 115 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Ambience/birds/amb_bird_call_02.ogg |
> | 116 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Ambience/birds/amb_bird_call_03.ogg |
> | 117 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Ambience/birds/amb_bird_call_04.ogg |
> | 118 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Ambience/birds/amb_bird_call_05.ogg |
> | 119 | MixerBusFader | — | — |
> | 120 | AutomationPoint | position = 0 · value = -80 · curveShape = -0.32327196 | — |
> | 121 | AutomationPoint | position = 1 · value = 0 | — |
> | 122 | AutomationPoint | position = 0.1509433946513257 · value = 3.81469727e-06 | — |
> | 123 | AutomationPoint | position = 0.3297785031578031 · value = 0 · curveShape = 1 | — |
> | 124 | AutomationPoint | position = 0.42986054142739943 · value = -18.0999985 · curveShape = 1 | — |
> | 125 | AutomationPoint | position = 0.88597210828548001 · value = -17.9999981 | — |
> | 126 | AutomationPoint | position = 0.42821985233798188 · value = 0 · curveShape = 1 | — |
> | 127 | AutomationPoint | position = 0.69938922360636502 · value = -18 | — |
> | 128 | AutomationPoint | position = 1 · value = 0 | — |
> | 129 | AutomationPoint | position = 0.26415094339622647 · value = -80 · curveShape = 0.5 · isSCurve = true | — |
> | 130 | AutomationPoint | position = 0.51927809680065629 · value = -80 · curveShape = 0.5 · isSCurve = true | — |
> | 131 | AutomationPoint | position = 0.70268554183485543 · value = 0 | — |
> | 132 | AutomationPoint | position = 1 · value = 500 | — |
> | 133 | AutomationPoint | position = 0.20180475799835931 · value = 100 · curveShape = -0.2874026 | — |
> | 134 | AutomationPoint | position = 0.45281456796539993 · value = 0 · curveShape = 1 | — |
> | 135 | AutomationPoint | position = 0 · value = -80 · curveShape = -1 | — |
> | 136 | AutomationPoint | position = 0.60264900662251653 · value = -18 | — |
> | 137 | Automator | nameOfPropertyBeingAutomated = gainA | automationCurves → №143 AutomationCurve |
> | 138 | AutomationPoint | position = 0.3725165562913908 · value = -80 · curveShape = 1 · isSCurve = true | — |
> | 139 | AutomationPoint | position = 0.59933774834437092 · value = 0 | — |
> | 140 | Automator | nameOfPropertyBeingAutomated = frequencyA | automationCurves → №144 AutomationCurve |
> | 141 | AutomationPoint | position = 0.80049668874172186 · value = -14 · curveShape = -1 | — |
> | 142 | AutomationPoint | position = 1 · value = 0 | — |
> | 143 | AutomationCurve | — | parameter → Wind / GameParameter · automationPoints → №145 AutomationPoint, №146 AutomationPoint |
> | 144 | AutomationCurve | — | parameter → Cover / GameParameter · automationPoints → №147 AutomationPoint, №148 AutomationPoint |
> | 145 | AutomationPoint | position = 0.5943708609271523 · value = -6.10344696 | — |
> | 146 | AutomationPoint | position = 1 · value = 12.0000029 | — |
> | 147 | AutomationPoint | position = 0 · value = 22000 | — |
> | 148 | AutomationPoint | position = 1 · value = 2200 | — |
