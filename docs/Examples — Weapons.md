# Examples — Weapons

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Explosion

Путь `event:/Weapons/Explosion` · GUID `{1f687138-e06c-40f5-9bac-57f84bbcedd3}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Explosions → SFX → Master Bus |
| Дорожки | Explosion, Debris, Explosion Submix, Distant Thud |
| Прямые ссылки на пресеты параметров | GameParameter, GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Weapons/Explosion/weapons_explosion_debris_large.ogg`, `Weapons/Explosion/weapons_explosion_debris_medium.ogg`, `Weapons/Explosion/weapons_explosion_debris_small.ogg`, `Weapons/Explosion/weapons_explosion_distant.ogg`, `Weapons/Explosion/weapons_explosion_large.ogg`, `Weapons/Explosion/weapons_explosion_medium.ogg`, `Weapons/Explosion/weapons_explosion_small.ogg`.

Состав документа по классам объектов: AutomationCurve × 5, AutomationPoint × 10, AutomationTrack × 5, Automator × 5, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 4, EventMixerMaster × 1, GroupTrack × 4, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 6, MixerBusFader × 6, MixerBusPanner × 6, MixerInput × 1, MultibandEqEffect × 1, ParameterProxy × 2, ProxyEffect × 1, RandomizerModulator × 13, SingleSound × 7, SpatialiserEffect × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (84)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Explosion · outputFormat = 2 | folder → Weapons · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / fade, MasterTagFolder / hold-value, MasterTagFolder / one-shot, MasterTagFolder / parameter, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / single-instrument, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack, №9 GroupTrack, №10 GroupTrack · timeline → №11 Timeline · parameters → №12 ParameterProxy, №13 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №14 EventMixerMaster |
> | 3 | MasterTrack | — | automationTracks → №15 AutomationTrack, №16 AutomationTrack · mixerGroup → №14 EventMixerMaster |
> | 4 | MixerInput | — | masters → Equipment · effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · output → Explosions |
> | 5 | EventAutomatableProperties | maximumDistance = 100 | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №19 AutomationTrack · modules → №20 SingleSound, №21 SingleSound, №22 SingleSound · mixerGroup → №23 Explosion |
> | 8 | GroupTrack | — | automationTracks → №24 AutomationTrack · modules → №25 SingleSound, №26 SingleSound, №27 SingleSound · mixerGroup → №28 Debris |
> | 9 | GroupTrack | — | automationTracks → №29 AutomationTrack · mixerGroup → №30 Explosion Submix |
> | 10 | GroupTrack | — | modules → №31 SingleSound · mixerGroup → №32 Distant Thud |
> | 11 | Timeline | isProxyEnabled = false | — |
> | 12 | ParameterProxy | — | modules → №20 SingleSound, №25 SingleSound, №26 SingleSound, №21 SingleSound, №27 SingleSound, №22 SingleSound · preset → Size / GameParameter |
> | 13 | ParameterProxy | — | modules → №31 SingleSound · preset → Distance / GameParameter |
> | 14 | EventMixerMaster | — | automators → №33 Automator · modulators → №34 RandomizerModulator · effectChain → №35 MixerBusEffectChain · panner → №36 MixerBusPanner · mixer → №2 EventMixer |
> | 15 | AutomationTrack | — | automator → №73 Automator |
> | 16 | AutomationTrack | — | automator → №33 Automator |
> | 17 | MixerBusEffectChain | — | effects → №37 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | AutomationTrack | — | automator → №44 Automator |
> | 20 | SingleSound | length = 0.80000007152557373 · voiceStealing = 3 | modulators → №38 RandomizerModulator, №39 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_small.ogg |
> | 21 | SingleSound | start = 1 · length = 0.80000007152557373 · voiceStealing = 3 | modulators → №40 RandomizerModulator, №41 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_medium.ogg |
> | 22 | SingleSound | start = 2 · voiceStealing = 3 | modulators → №42 RandomizerModulator, №43 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_large.ogg |
> | 23 | EventMixerGroup | color = Red · name = Explosion | automators → №44 Automator · effectChain → №45 MixerBusEffectChain · panner → №46 MixerBusPanner · output → №30 Explosion Submix |
> | 24 | AutomationTrack | — | automator → №53 Automator |
> | 25 | SingleSound | length = 0.80000007152557373 · delayType = 0 · minimumTimeDelay = 350 · maximumTimeDelay = 350 · volume = -10 | modulators → №47 RandomizerModulator, №48 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_debris_small.ogg |
> | 26 | SingleSound | start = 2 · delayType = 0 · minimumTimeDelay = 350 · maximumTimeDelay = 350 | modulators → №49 RandomizerModulator, №50 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_debris_large.ogg |
> | 27 | SingleSound | start = 1 · length = 0.80000007152557373 · delayType = 0 · minimumTimeDelay = 350 · maximumTimeDelay = 350 | modulators → №51 RandomizerModulator, №52 RandomizerModulator · audioFile → Weapons/Explosion/weapons_explosion_debris_medium.ogg |
> | 28 | EventMixerGroup | color = Red · volume = -8 · name = Debris | automators → №53 Automator · effectChain → №54 MixerBusEffectChain · panner → №55 MixerBusPanner · output → №30 Explosion Submix |
> | 29 | AutomationTrack | — | automator → №78 Automator |
> | 30 | EventMixerGroup | color = Red · name = Explosion Submix | effectChain → №56 MixerBusEffectChain · panner → №57 MixerBusPanner · output → №14 EventMixerMaster |
> | 31 | SingleSound | start = 50 · length = 50 · delayType = 0 | audioFile → Weapons/Explosion/weapons_explosion_distant.ogg |
> | 32 | EventMixerGroup | color = Yellow · name = Distant Thud | effectChain → №58 MixerBusEffectChain · panner → №59 MixerBusPanner · output → №14 EventMixerMaster |
> | 33 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №60 AutomationCurve |
> | 34 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 3.125 | — |
> | 35 | MixerBusEffectChain | — | effects → №61 MixerBusFader, №62 SpatialiserEffect, №63 ProxyEffect |
> | 36 | MixerBusPanner | — | — |
> | 37 | MixerBusFader | — | — |
> | 38 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 39 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 40 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 41 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 42 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 43 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 44 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №64 AutomationCurve |
> | 45 | MixerBusEffectChain | — | effects → №65 MixerBusFader |
> | 46 | MixerBusPanner | — | — |
> | 47 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 2.08333349 | — |
> | 48 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 49 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 2.08333349 | — |
> | 50 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 51 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 52 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 2.08333349 | — |
> | 53 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №66 AutomationCurve |
> | 54 | MixerBusEffectChain | — | effects → №67 MixerBusFader |
> | 55 | MixerBusPanner | — | — |
> | 56 | MixerBusEffectChain | — | effects → №68 MixerBusFader, №69 MultibandEqEffect |
> | 57 | MixerBusPanner | — | — |
> | 58 | MixerBusEffectChain | — | effects → №70 MixerBusFader |
> | 59 | MixerBusPanner | — | — |
> | 60 | AutomationCurve | — | parameter → Distance / GameParameter · automationPoints → №71 AutomationPoint, №72 AutomationPoint |
> | 61 | MixerBusFader | — | — |
> | 62 | SpatialiserEffect | distanceRolloffType = 4 · maximumDistance = 100 · extentMode = 1 · LFEUpmixEnabled = true | automators → №73 Automator |
> | 63 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 64 | AutomationCurve | — | parameter → Distance / GameParameter · automationPoints → №74 AutomationPoint, №75 AutomationPoint |
> | 65 | MixerBusFader | — | — |
> | 66 | AutomationCurve | — | parameter → Distance / GameParameter · automationPoints → №76 AutomationPoint, №77 AutomationPoint |
> | 67 | MixerBusFader | — | — |
> | 68 | MixerBusFader | — | — |
> | 69 | MultibandEqEffect | frequencyA = 22000 | automators → №78 Automator |
> | 70 | MixerBusFader | — | — |
> | 71 | AutomationPoint | position = 60 · value = 0 · curveShape = 1 | — |
> | 72 | AutomationPoint | position = 100 · value = -80 | — |
> | 73 | Automator | nameOfPropertyBeingAutomated = soundSize | automationCurves → №79 AutomationCurve |
> | 74 | AutomationPoint | position = 50 · value = 3.81469727e-06 · curveShape = 0.208863854 | — |
> | 75 | AutomationPoint | position = 100 · value = -80 | — |
> | 76 | AutomationPoint | position = 100 · value = -80 | — |
> | 77 | AutomationPoint | position = 0 · value = 0 · curveShape = -1 | — |
> | 78 | Automator | nameOfPropertyBeingAutomated = frequencyA | automationCurves → №80 AutomationCurve |
> | 79 | AutomationCurve | — | parameter → Size / GameParameter · automationPoints → №81 AutomationPoint, №82 AutomationPoint |
> | 80 | AutomationCurve | — | parameter → Distance / GameParameter · automationPoints → №83 AutomationPoint, №84 AutomationPoint |
> | 81 | AutomationPoint | position = 0 · value = 2.4000001 · curveShape = 0.695007026 | — |
> | 82 | AutomationPoint | position = 3 · value = 30.6667004 | — |
> | 83 | AutomationPoint | position = 70 · value = 320 | — |
> | 84 | AutomationPoint | position = 0.08203445447087776 · value = 22000 · curveShape = 0.47888419 | — |

## Machine Gun

Путь `event:/Weapons/Machine Gun` · GUID `{e9b7aafa-2df0-4193-b32e-a74e5753cfa0}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Weapons → SFX → Master Bus |
| Дорожки | Full Auto, Casings |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Weapons/Bullet Casings/weapons_bullet_casing_01.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_02.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_03.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_04.ogg`, `Weapons/M4/weapons_m4_auto_01.ogg`, `Weapons/M4/weapons_m4_auto_02.ogg`, `Weapons/M4/weapons_m4_auto_03.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, GroupTrack × 2, LoopRegion × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, MultiSound × 2, ParameterCondition × 1, ProxyEffect × 2, RandomizerModulator × 4, SingleSound × 7, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (41)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Machine Gun · outputFormat = 2 | folder → Weapons · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / loop-region, MasterTagFolder / multi-instrument, MasterTagFolder / parameter, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | masters → Equipment · effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Weapons |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 MultiSound · mixerGroup → №14 Full Auto |
> | 8 | GroupTrack | — | modules → №15 MultiSound · mixerGroup → №16 Casings |
> | 9 | Timeline | — | modules → №13 MultiSound, №15 MultiSound · markers → №17 LoopRegion |
> | 10 | EventMixerMaster | — | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | MultiSound | isAsync = true · length = 0.073777599999999999 · voiceStealing = 3 | modulators → №21 RandomizerModulator, №22 RandomizerModulator · sounds → №23 SingleSound, №24 SingleSound, №25 SingleSound |
> | 14 | EventMixerGroup | name = Full Auto | effectChain → №26 MixerBusEffectChain · panner → №27 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | MultiSound | isAsync = true · start = 0.058048349056603762 · length = 0.019985650943396244 | modulators → №28 RandomizerModulator, №29 RandomizerModulator · sounds → №30 SingleSound, №31 SingleSound, №32 SingleSound, №33 SingleSound |
> | 16 | EventMixerGroup | name = Casings | effectChain → №34 MixerBusEffectChain · panner → №35 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | LoopRegion | position = 0 · length = 0.078034000000000006 | timeline → №9 Timeline · markerTrack → №6 MarkerTrack · triggerConditions → №36 ParameterCondition |
> | 18 | MixerBusEffectChain | — | effects → №37 MixerBusFader, №38 ProxyEffect, №39 ProxyEffect |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666985 | — |
> | 22 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 23 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_auto_01.ogg |
> | 24 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_auto_02.ogg |
> | 25 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_auto_03.ogg |
> | 26 | MixerBusEffectChain | — | effects → №40 MixerBusFader |
> | 27 | MixerBusPanner | — | — |
> | 28 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 6.25 | — |
> | 29 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 4 | — |
> | 30 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_01.ogg |
> | 31 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_02.ogg |
> | 32 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_03.ogg |
> | 33 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_04.ogg |
> | 34 | MixerBusEffectChain | — | effects → №41 MixerBusFader |
> | 35 | MixerBusPanner | — | — |
> | 36 | ParameterCondition | minimum = 0.99000000953674316 · maximum = 1 | parameter → Auto-Stop / GameParameter |
> | 37 | MixerBusFader | — | — |
> | 38 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 39 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 40 | MixerBusFader | — | — |
> | 41 | MixerBusFader | — | — |

## Pistol

Путь `event:/Weapons/Pistol` · GUID `{03c85dcf-c4eb-4094-83c7-7839b5d058e8}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Weapons → SFX → Master Bus |
| Дорожки | Single-Shot, Casings |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Weapons/Bullet Casings/weapons_bullet_casing_01.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_02.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_03.ogg`, `Weapons/Bullet Casings/weapons_bullet_casing_04.ogg`, `Weapons/M4/weapons_m4_head_01.ogg`, `Weapons/M4/weapons_m4_head_02.ogg`, `Weapons/M4/weapons_m4_tail_01.ogg`, `Weapons/M4/weapons_m4_tail_02.ogg`.

Состав документа по классам объектов: AutomationPoint × 4, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FadeCurve × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, MultiSound × 3, ProxyEffect × 2, RandomizerModulator × 6, SingleSound × 8, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (49)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Pistol · outputFormat = 2 | folder → Weapons · tags → MasterTagFolder / async, MasterTagFolder / fade, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | masters → Equipment · effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Weapons |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 MultiSound, №14 MultiSound · mixerGroup → №15 Single-Shot |
> | 8 | GroupTrack | — | modules → №16 MultiSound · mixerGroup → №17 Casings |
> | 9 | Timeline | — | modules → №13 MultiSound, №14 MultiSound, №16 MultiSound |
> | 10 | EventMixerMaster | — | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | MultiSound | isAsync = true · start = 0.031295200000000002 · length = 0.31412499999999999 · voiceStealing = 3 | modulators → №21 RandomizerModulator, №22 RandomizerModulator · fadeInCurve → №23 FadeCurve · sounds → №24 SingleSound, №25 SingleSound |
> | 14 | MultiSound | isAsync = true · length = 0.034000000000000002 · voiceStealing = 3 | modulators → №26 RandomizerModulator, №27 RandomizerModulator · fadeOutCurve → №28 FadeCurve · sounds → №29 SingleSound, №30 SingleSound |
> | 15 | EventMixerGroup | name = Single-Shot | effectChain → №31 MixerBusEffectChain · panner → №32 MixerBusPanner · output → №10 EventMixerMaster |
> | 16 | MultiSound | isAsync = true · start = 0.26721185283018867 · length = 0.078208347169811315 | modulators → №33 RandomizerModulator, №34 RandomizerModulator · sounds → №35 SingleSound, №36 SingleSound, №37 SingleSound, №38 SingleSound |
> | 17 | EventMixerGroup | name = Casings | effectChain → №39 MixerBusEffectChain · panner → №40 MixerBusPanner · output → №10 EventMixerMaster |
> | 18 | MixerBusEffectChain | — | effects → №41 MixerBusFader, №42 ProxyEffect, №43 ProxyEffect |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 22 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 23 | FadeCurve | — | startPoint → №44 AutomationPoint · endPoint → №45 AutomationPoint · relatedModule → №14 MultiSound |
> | 24 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_tail_01.ogg |
> | 25 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_tail_02.ogg |
> | 26 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 27 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 28 | FadeCurve | — | startPoint → №46 AutomationPoint · endPoint → №47 AutomationPoint · relatedModule → №13 MultiSound |
> | 29 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_head_01.ogg |
> | 30 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Weapons/M4/weapons_m4_head_02.ogg |
> | 31 | MixerBusEffectChain | — | effects → №48 MixerBusFader |
> | 32 | MixerBusPanner | — | — |
> | 33 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 4 | — |
> | 34 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 6.25 | — |
> | 35 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_01.ogg |
> | 36 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_02.ogg |
> | 37 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_03.ogg |
> | 38 | SingleSound | — | audioFile → Weapons/Bullet Casings/weapons_bullet_casing_04.ogg |
> | 39 | MixerBusEffectChain | — | effects → №49 MixerBusFader |
> | 40 | MixerBusPanner | — | — |
> | 41 | MixerBusFader | — | — |
> | 42 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 43 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 44 | AutomationPoint | position = 0.031295200000000002 · value = 0 · curveShape = -0.254718989 | — |
> | 45 | AutomationPoint | position = 0.034000000000000002 · value = 1 | — |
> | 46 | AutomationPoint | position = 0.031295200000000002 · value = 1 · curveShape = 0.254718989 | — |
> | 47 | AutomationPoint | position = 0.034000000000000002 · value = 0 | — |
> | 48 | MixerBusFader | — | — |
> | 49 | MixerBusFader | — | — |
